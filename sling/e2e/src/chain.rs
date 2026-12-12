// (c) Cartesi and individual authors (see AUTHORS)
// SPDX-License-Identifier: Apache-2.0 (see LICENSE)

//! The chain the scenario runs on: Anvil over the devnet state of the
//! pinned rollups-contracts release, with one application made through its
//! `DaveAppFactory`. The test owns the clock: Anvil mines only when asked,
//! and every mined receipt is checked.

use alloy::{
    eips::BlockId,
    network::EthereumWallet,
    node_bindings::{Anvil, AnvilInstance},
    primitives::{Address, Bytes, FixedBytes, U256, hex},
    providers::{DynProvider, Provider, ProviderBuilder, ext::AnvilApi},
    rpc::client::RpcClient,
    signers::{Signer, local::PrivateKeySigner},
    sol_types::SolCall,
    transports::http::{Http, reqwest},
};
use anyhow::{Context, Result, ensure};
use cartesi_rollups_contracts::{
    dave_consensus::DaveConsensus,
    i_dave_app_factory::IDaveAppFactory::{self, WithdrawalConfig},
    i_input_box::IInputBox,
    i_tournament::ITournament,
};
use std::{
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

use crate::node::workspace_root;

/// The devnet state of the rollups-contracts release with PRT's three-level
/// test table, where `just sling setup` unpacks it for every test in the
/// repository that needs a chain. The version equals
/// ROLLUPS_CONTRACTS_VERSION in toolchain-pins.env (checked by
/// scripts/verify-toolchain-pins.sh).
const DEVNET: &str =
    "sequencer/tests/.deps/cartesi-rollups-contracts-3.0.0-beta.2-anvil-1.10.1-three-level";
/// The release's other devnet state, unpacked beside it: the same
/// contracts over PRT's production table.
const DEVNET_PRODUCTION: &str =
    "sequencer/tests/.deps/cartesi-rollups-contracts-3.0.0-beta.2-anvil-1.10.1";

/// The stock echo program (`just programs build-programs`).
const TEMPLATE: &str = "machine/test-programs/echo/machine-image";

/// The largest payload the InputBox takes. It refuses an encoded input
/// over 2^16 bytes; the encoding is a 4-byte selector, nine words and the
/// payload padded to a word.
pub const MAX_PAYLOAD: usize = ((1 << 16) - 4 - 9 * 32) / 32 * 32;

/// A tournament's stride counts steps of the machine a dispute runs on:
/// 2^20 of them make one cycle of the Cartesi Machine (the emulator's
/// `CM_ROLLUP_LOG2_MAX_UARCH_CYCLES_PER_MCYCLE`). The emulator's command
/// line samples in cycles, so its period is the stride less this.
const LOG2_UARCH_SPAN: u64 = 20;

/// The node's Anvil key.
pub const NODE: usize = 0;
/// The opponent's.
pub const OPPONENT: usize = 1;
/// The key the test itself sends with: the deployment and the inputs.
const OPERATOR: usize = 9;

/// The tournament table of the devnet state a chain starts from.
#[derive(Debug, Clone, Copy)]
pub enum Table {
    /// PRT's three-level test table: clocks short enough for a dispute in
    /// a test (a root stays open 450 blocks).
    ThreeLevel,
    /// PRT's production table, two levels, with the clocks PRT gives a
    /// devnet (a root stays open 8,400 blocks), not a live network's.
    Production,
}

/// One mined transaction, as the chain recorded it.
#[derive(Debug, Clone)]
pub struct Mined {
    pub block: u64,
    pub from: Address,
    pub selector: Option<FixedBytes<4>>,
    pub calldata_bytes: usize,
    pub gas_used: u64,
    pub success: bool,
}

/// One epoch as the emulator's command line computes it.
#[derive(Debug, Clone)]
pub struct EmulatorEpoch {
    /// The epoch's computation hash sampled at its root tournament's
    /// stride: the commitment an honest validator joins the root with.
    pub commitment: FixedBytes<32>,
    /// The machine state at the epoch's end.
    pub state: FixedBytes<32>,
    /// That machine, stored: the next epoch starts on it.
    pub machine: PathBuf,
}

pub struct Chain {
    pub anvil: AnvilInstance,
    pub provider: DynProvider,
    operator: DynProvider,
    pub app: Address,
    pub consensus: Address,
    input_box: Address,
    pub template: PathBuf,
    /// The template's root hash, as the emulator's command line gives it.
    pub template_hash: FixedBytes<32>,
    /// Receipts are checked through this block.
    checked: u64,
    pub mined: Vec<Mined>,
}

impl Chain {
    /// Anvil over the devnet state with `table`, and one application on
    /// the echo template with the node's key as its only sentry.
    pub async fn spawn(table: Table, claim_staging_period: u64) -> Result<Self> {
        let devnet = workspace_root().join(match table {
            Table::ThreeLevel => DEVNET,
            Table::Production => DEVNET_PRODUCTION,
        });
        let state = devnet.join("state.json");
        ensure!(
            state.is_file(),
            "{} is not there; run `just sling setup` first",
            state.display()
        );
        let template = workspace_root().join(TEMPLATE);
        let template_hash = stored_machine_hash(&template)?;

        // Finality two blocks behind latest; no state history on disk; no
        // base fee, so a transaction's cost is its gas alone; and the limit
        // of 2^24 gas on a transaction that a chain holds since Osaka
        // (EIP-7825), which Anvil 1.10.1 enforces only when asked.
        let anvil = Anvil::default()
            .args([
                "--max-persisted-states",
                "0",
                "--slots-in-an-epoch",
                "1",
                "--load-state",
                state.to_str().context("the state path is not UTF-8")?,
                "--block-base-fee-per-gas",
                "0",
                "--enable-tx-gas-limit",
            ])
            .spawn();
        let provider = ProviderBuilder::new()
            .connect_client(rpc_client(&anvil))
            .erased();
        // Blocks one second apart from the state's last timestamp, so the
        // inputs (the InputBox stamps them) repeat across runs.
        let head = provider
            .get_block(BlockId::latest())
            .await?
            .context("anvil has no head")?;
        provider.anvil_set_time(head.header.timestamp).await?;
        provider.anvil_set_block_timestamp_interval(1).await?;
        // Room for a maximum-size leaf proof beside the block's other
        // transactions.
        provider.anvil_set_block_gas_limit(1_000_000_000).await?;

        // The application, deployed while Anvil still mines by itself.
        let operator = wallet(&anvil, OPERATOR);
        let factory = IDaveAppFactory::new(address_of(&devnet, "DaveAppFactory")?, &operator);
        let staging = U256::from(claim_staging_period);
        let sentries = vec![anvil.addresses()[NODE]];
        let withdrawal = WithdrawalConfig {
            guardian: anvil.addresses()[OPERATOR],
            log2LeavesPerAccount: Default::default(),
            log2MaxNumOfAccounts: Default::default(),
            accountsDriveStartIndex: Default::default(),
            withdrawalOutputBuilder: Default::default(),
        };
        let salt = FixedBytes::<32>::default();
        let predicted = factory
            .calculateDaveAppAddress(
                template_hash,
                staging,
                Address::ZERO,
                sentries.clone(),
                withdrawal.clone(),
                salt,
            )
            .call()
            .await
            .context("DaveAppFactory.calculateDaveAppAddress")?;
        let receipt = factory
            .newDaveApp(
                template_hash,
                staging,
                Address::ZERO,
                sentries,
                withdrawal,
                salt,
            )
            .send()
            .await
            .context("DaveAppFactory.newDaveApp")?
            .get_receipt()
            .await?;
        ensure!(receipt.status(), "DaveAppFactory.newDaveApp reverted");
        provider.anvil_set_auto_mine(false).await?;

        let mut chain = Self {
            checked: provider.get_block_number().await?,
            provider,
            operator,
            app: predicted.appContractAddress,
            consensus: predicted.daveConsensusAddress,
            input_box: address_of(&devnet, "InputBox")?,
            template,
            template_hash,
            mined: vec![],
            anvil,
        };
        // Every wait of the scenario counts on finality two blocks behind.
        chain.mine(3).await?;
        let latest = chain.latest().await?;
        let finalized = chain
            .provider
            .get_block(BlockId::finalized())
            .await?
            .context("anvil has no finalized block")?;
        ensure!(
            finalized.header.number == latest - 2,
            "anvil's finalized head is not latest - 2"
        );
        // The consensus constructor sealed epoch 0, empty.
        ensure!(
            chain.sealed_epochs().await?.len() == 1,
            "the consensus did not seal epoch 0 at deployment"
        );
        Ok(chain)
    }

    pub fn address(&self, key: usize) -> Address {
        self.anvil.addresses()[key]
    }

    /// Anvil key `key` as the 0x-prefixed hex an operator would hold.
    pub fn private_key(&self, key: usize) -> String {
        format!("0x{}", hex::encode(self.anvil.keys()[key].to_bytes()))
    }

    /// A provider that signs with Anvil key `key`.
    pub fn wallet(&self, key: usize) -> DynProvider {
        wallet(&self.anvil, key)
    }

    pub async fn latest(&self) -> Result<u64> {
        Ok(self.provider.get_block_number().await?)
    }

    /// Mines `blocks` blocks and records every new receipt. A transaction
    /// of the node's key that reverted fails the test.
    pub async fn mine(&mut self, blocks: u64) -> Result<()> {
        self.provider.anvil_mine(Some(blocks), None).await?;
        let latest = self.latest().await?;
        for block in self.checked + 1..=latest {
            let receipts = self
                .provider
                .get_block_receipts(BlockId::number(block))
                .await?
                .unwrap_or_default();
            for receipt in receipts {
                let input = self
                    .provider
                    .get_transaction_by_hash(receipt.transaction_hash)
                    .await?
                    .map(|tx| Bytes::copy_from_slice(alloy::consensus::Transaction::input(&tx)))
                    .unwrap_or_default();
                let mined = Mined {
                    block,
                    from: receipt.from,
                    selector: (input.len() >= 4).then(|| FixedBytes::from_slice(&input[..4])),
                    calldata_bytes: input.len(),
                    gas_used: receipt.gas_used,
                    success: receipt.status(),
                };
                self.mined.push(mined.clone());
                ensure!(
                    mined.success || mined.from != self.address(NODE),
                    "a transaction of the node reverted: {mined:?}\n{}",
                    self.trace()
                );
            }
        }
        self.checked = latest;
        Ok(())
    }

    /// Mines up to and including `block`.
    pub async fn mine_to(&mut self, block: u64) -> Result<()> {
        let latest = self.latest().await?;
        if block > latest {
            self.mine(block - latest).await?;
        }
        Ok(())
    }

    /// Adds an input from the test's own key and mines it.
    pub async fn add_input(&mut self, payload: Vec<u8>) -> Result<()> {
        let pending = IInputBox::new(self.input_box, &self.operator)
            .addInput(self.app, payload.into())
            .send()
            .await
            .context("InputBox.addInput")?;
        let hash = *pending.tx_hash();
        self.mine(1).await?;
        let receipt = self
            .provider
            .get_transaction_receipt(hash)
            .await?
            .context("the input did not mine")?;
        ensure!(receipt.status(), "InputBox.addInput reverted");
        Ok(())
    }

    /// The application's inputs so far, as the InputBox emitted them, in
    /// the order of their indexes.
    pub async fn inputs(&self) -> Result<Vec<Bytes>> {
        let input_box = IInputBox::new(self.input_box, self.provider.clone());
        let events = input_box.InputAdded_filter().topic1(self.app).from_block(0);
        let mut inputs = vec![];
        for (event, _) in events.query().await? {
            ensure!(
                event.index == U256::from(inputs.len()),
                "input {} came where input {} was expected",
                event.index,
                inputs.len()
            );
            inputs.push(event.input);
        }
        Ok(inputs)
    }

    /// One sealed epoch as the emulator's command line computes it, in a
    /// scratch directory of its own under `scratch`: from the machine
    /// stored at `start`, which is the template for epoch 0 and the
    /// machine the epoch before ended on for every other, over the epoch's
    /// inputs as the InputBox emitted them, sampled at the stride its root
    /// tournament declares. It reverts a rejected input, as the node must.
    /// The bounds, the inputs and the stride are read from the chain.
    pub async fn emulator_epoch(
        &self,
        scratch: &Path,
        start: &Path,
        sealed: &DaveConsensus::EpochSealed,
    ) -> Result<EmulatorEpoch> {
        let lower = sealed.inputIndexLowerBound.to::<usize>();
        let upper = sealed.inputIndexUpperBound.to::<usize>();
        let all = self.inputs().await?;
        let inputs = all
            .get(lower..upper)
            .with_context(|| format!("inputs {lower}..{upper} of {}", all.len()))?;
        let row = self
            .tournament(sealed.tournament)
            .tournamentDescriptor()
            .call()
            .await?;
        let period = row
            .log2Stride
            .checked_sub(LOG2_UARCH_SPAN)
            .with_context(|| format!("a root stride of 2^{}", row.log2Stride))?;

        let scratch = scratch.join(format!("emulator-{}", sealed.epochNumber));
        std::fs::create_dir_all(&scratch)?;
        for (index, input) in inputs.iter().enumerate() {
            std::fs::write(scratch.join(format!("input-{index}.bin")), input)?;
        }
        // Outputs, reports and proofs are off: only the state and the
        // computation hash are asked for.
        let advance = format!(
            "input:{},input_file_index_begin:0,input_file_index_end:{},output:,rejected_output:,\
             output_proof:,report:,outputs_merkle_root:,outputs_merkle_root_proof:,\
             check_outputs_merkle_root:false",
            scratch.join("input-%i.bin").display(),
            inputs.len(),
        );
        // A clone in stored revert mode: the default mode needs a machine
        // server.
        let load = format!(
            "--load={},clone:{},sharing:all",
            scratch.join("machine").display(),
            start.display()
        );
        let commitment = scratch.join("commitment.bin");
        let machine = scratch.join("end");
        let arguments = [
            "--final-hash",
            "--revert-mode=stored",
            &load,
            &format!(
                "--mcycle-computation-hash=filename:{},log2_mcycle_period:{period}",
                commitment.display()
            ),
            &format!("--cmio-advance-state={advance}"),
            &format!("--store={}", machine.display()),
        ];
        let state = last_hash_printed(
            Command::new(emulator_cli())
                .current_dir(&scratch)
                .args(arguments),
        )?;
        let commitment = std::fs::read(&commitment)
            .with_context(|| format!("{} was not written", commitment.display()))?;
        Ok(EmulatorEpoch {
            commitment: FixedBytes::try_from(commitment.as_slice())
                .context("the computation hash is not 32 bytes")?,
            state,
            machine,
        })
    }

    /// Transactions of `key` that mined with this selector.
    pub fn calls(&self, key: usize, selector: [u8; 4]) -> Vec<&Mined> {
        let from = self.address(key);
        self.mined
            .iter()
            .filter(|mined| mined.from == from && mined.selector == Some(FixedBytes(selector)))
            .collect()
    }

    /// Every mined transaction, one line each: block, key, call and
    /// whether it reverted. A run that fails prints it.
    pub fn trace(&self) -> String {
        use ITournament as T;
        let names = [
            (T::joinTournamentCall::SELECTOR, "joinTournament"),
            (T::advanceMatchCall::SELECTOR, "advanceMatch"),
            (
                T::sealInnerMatchAndCreateInnerTournamentCall::SELECTOR,
                "sealInnerMatchAndCreateInnerTournament",
            ),
            (T::sealLeafMatchCall::SELECTOR, "sealLeafMatch"),
            (T::winLeafMatchCall::SELECTOR, "winLeafMatch"),
            (T::winMatchByTimeoutCall::SELECTOR, "winMatchByTimeout"),
            (T::winInnerTournamentCall::SELECTOR, "winInnerTournament"),
            (
                T::eliminateMatchByTimeoutCall::SELECTOR,
                "eliminateMatchByTimeout",
            ),
            (
                T::eliminateInnerTournamentCall::SELECTOR,
                "eliminateInnerTournament",
            ),
            (T::tryRecoveringBondCall::SELECTOR, "tryRecoveringBond"),
            (
                DaveConsensus::submitSentryClaimCall::SELECTOR,
                "submitSentryClaim",
            ),
            (
                DaveConsensus::stageTournamentResultCall::SELECTOR,
                "stageTournamentResult",
            ),
            (
                DaveConsensus::acceptStagedTournamentResultCall::SELECTOR,
                "acceptStagedTournamentResult",
            ),
            (IInputBox::addInputCall::SELECTOR, "addInput"),
        ];
        self.mined
            .iter()
            .map(|mined| {
                let who = match (0..10).find(|&key| self.address(key) == mined.from) {
                    Some(NODE) => "node".to_string(),
                    Some(OPPONENT) => "opponent".to_string(),
                    Some(OPERATOR) => "test".to_string(),
                    other => format!("{other:?}"),
                };
                let name = names
                    .iter()
                    .find(|(selector, _)| mined.selector == Some(FixedBytes(*selector)))
                    .map_or("other", |(_, name)| name);
                let reverted = if mined.success { "" } else { " (reverted)" };
                format!("block {} {who} {name}{reverted}\n", mined.block)
            })
            .collect()
    }

    pub fn consensus(&self) -> DaveConsensus::DaveConsensusInstance<DynProvider> {
        DaveConsensus::new(self.consensus, self.provider.clone())
    }

    pub fn tournament(&self, address: Address) -> ITournament::ITournamentInstance<DynProvider> {
        ITournament::new(address, self.provider.clone())
    }

    /// The `EpochSealed` events so far, oldest first.
    pub async fn sealed_epochs(&self) -> Result<Vec<DaveConsensus::EpochSealed>> {
        let consensus = self.consensus();
        let events = consensus.EpochSealed_filter().from_block(0);
        Ok(events.query().await?.into_iter().map(first).collect())
    }

    pub async fn sentry_claims(&self) -> Result<Vec<DaveConsensus::SentryClaim>> {
        let consensus = self.consensus();
        let events = consensus.SentryClaim_filter().from_block(0);
        Ok(events.query().await?.into_iter().map(first).collect())
    }

    pub async fn staged_epochs(&self) -> Result<Vec<DaveConsensus::EpochStaged>> {
        let consensus = self.consensus();
        let events = consensus.EpochStaged_filter().from_block(0);
        Ok(events.query().await?.into_iter().map(first).collect())
    }

    pub async fn commitments_joined(
        &self,
        tournament: Address,
    ) -> Result<Vec<ITournament::CommitmentJoined>> {
        let instance = self.tournament(tournament);
        let events = instance.CommitmentJoined_filter().from_block(0);
        Ok(events.query().await?.into_iter().map(first).collect())
    }

    pub async fn matches_created(
        &self,
        tournament: Address,
    ) -> Result<Vec<ITournament::MatchCreated>> {
        let instance = self.tournament(tournament);
        let events = instance.MatchCreated_filter().from_block(0);
        Ok(events.query().await?.into_iter().map(first).collect())
    }

    pub async fn matches_deleted(
        &self,
        tournament: Address,
    ) -> Result<Vec<ITournament::MatchDeleted>> {
        let instance = self.tournament(tournament);
        let events = instance.MatchDeleted_filter().from_block(0);
        Ok(events.query().await?.into_iter().map(first).collect())
    }

    pub async fn leaf_matches_sealed(
        &self,
        tournament: Address,
    ) -> Result<Vec<ITournament::LeafMatchSealed>> {
        let instance = self.tournament(tournament);
        let events = instance.LeafMatchSealed_filter().from_block(0);
        Ok(events.query().await?.into_iter().map(first).collect())
    }

    pub async fn inner_tournaments(
        &self,
        tournament: Address,
    ) -> Result<Vec<ITournament::NewInnerTournament>> {
        let instance = self.tournament(tournament);
        let events = instance.NewInnerTournament_filter().from_block(0);
        Ok(events.query().await?.into_iter().map(first).collect())
    }

    pub async fn bonds_recovered(
        &self,
        tournament: Address,
    ) -> Result<Vec<ITournament::BondRecovered>> {
        let instance = self.tournament(tournament);
        let events = instance.BondRecovered_filter().from_block(0);
        Ok(events.query().await?.into_iter().map(first).collect())
    }

    /// `root` and every tournament below it, each parent before its
    /// children.
    pub async fn tournaments_under(&self, root: Address) -> Result<Vec<Address>> {
        let mut tournaments = vec![root];
        let mut at = 0;
        while at < tournaments.len() {
            for child in self.inner_tournaments(tournaments[at]).await? {
                tournaments.push(child.childTournament);
            }
            at += 1;
        }
        Ok(tournaments)
    }

    /// The block from which `tournament` takes no more joins and, with one
    /// commitment in it, can be decided.
    pub async fn closes_at(&self, tournament: Address) -> Result<u64> {
        let descriptor = self
            .tournament(tournament)
            .tournamentDescriptor()
            .call()
            .await?;
        Ok(descriptor.startInstant + descriptor.allowance)
    }
}

fn first<E, L>((event, _): (E, L)) -> E {
    event
}

/// A per-request timeout: a wedged Anvil fails the test instead of hanging
/// it.
fn rpc_client(anvil: &AnvilInstance) -> RpcClient {
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .expect("failed to build the HTTP client");
    RpcClient::builder().transport(Http::with_client(http, anvil.endpoint_url()), true)
}

fn wallet(anvil: &AnvilInstance, key: usize) -> DynProvider {
    let mut signer: PrivateKeySigner = anvil.keys()[key].clone().into();
    signer.set_chain_id(Some(anvil.chain_id()));
    let provider = ProviderBuilder::new()
        .wallet(EthereumWallet::from(signer))
        .connect_client(rpc_client(anvil))
        .erased();
    provider
        .client()
        .set_poll_interval(Duration::from_millis(10));
    provider
}

/// An address from the release's deployment files.
fn address_of(devnet: &Path, contract: &str) -> Result<Address> {
    let file = devnet
        .join("deployments/31337")
        .join(format!("{contract}.txt"));
    let text = std::fs::read_to_string(&file).with_context(|| file.display().to_string())?;
    text.trim()
        .parse()
        .with_context(|| format!("{} holds no address", file.display()))
}

/// The root hash of a stored machine, asked of the emulator's command line
/// as an operator would: this crate does not link the emulator.
fn stored_machine_hash(image: &Path) -> Result<FixedBytes<32>> {
    ensure!(
        image.is_dir(),
        "{} is not there; run `just sling setup` first",
        image.display()
    );
    let load = format!("--load={}", image.display());
    last_hash_printed(Command::new(emulator_cli()).args([&load, "--initial-hash"]))
}

fn emulator_cli() -> String {
    std::env::var("CARTESI_MACHINE_CLI").unwrap_or_else(|_| "cartesi-machine".into())
}

/// Runs the emulator's command line and returns the last root hash it
/// printed, on a line `<mcycle>: 0x<hash>`.
fn last_hash_printed(command: &mut Command) -> Result<FixedBytes<32>> {
    let output = command
        .output()
        .with_context(|| format!("running {command:?}"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    ensure!(output.status.success(), "{command:?}: {text}");
    let hash = text
        .lines()
        .filter_map(|line| line.split_once(": "))
        .filter(|(mcycle, hash)| mcycle.parse::<u64>().is_ok() && hash.len() == 66)
        .map(|(_, hash)| hash)
        .next_back()
        .with_context(|| format!("{command:?} printed no hash: {text}"))?;
    hash.parse()
        .with_context(|| format!("{command:?} printed {hash}"))
}
