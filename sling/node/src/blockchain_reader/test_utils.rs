use super::AddressBook;
use alloy::{
    hex::FromHex,
    network::EthereumWallet,
    node_bindings::{Anvil, AnvilInstance},
    primitives::Address,
    primitives::FixedBytes,
    primitives::U256,
    providers::{DynProvider, Provider, ProviderBuilder},
    rpc::client::RpcClient,
    signers::{Signer, local::PrivateKeySigner},
    transports::http::Http,
};
use cartesi_machine::{Machine, config::runtime::RuntimeConfig};
use cartesi_rollups_contracts::i_dave_app_factory::IDaveAppFactory::{self, WithdrawalConfig};
use cartesi_rollups_contracts::i_input_box::IInputBox;
use std::{fs, path::PathBuf};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const PROGRAM: &str = "../../machine/test-programs/echo/";
/// The devnet state of the rollups-contracts release with PRT's three-level
/// test table, where `just sling setup` unpacks it for every test in the
/// repository that needs a chain. The version equals
/// ROLLUPS_CONTRACTS_VERSION in toolchain-pins.env (checked by
/// scripts/verify-toolchain-pins.sh).
const DEVNET: &str =
    "../../sequencer/tests/.deps/cartesi-rollups-contracts-3.0.0-beta.2-anvil-1.10.1-three-level";
/// The release's other devnet state, unpacked beside it: the same
/// contracts over PRT's production table.
const DEVNET_PRODUCTION: &str =
    "../../sequencer/tests/.deps/cartesi-rollups-contracts-3.0.0-beta.2-anvil-1.10.1";

pub fn program_path() -> PathBuf {
    PathBuf::from(PROGRAM).canonicalize().unwrap()
}

/// The devnet state a chain starts from, by its tournament table.
#[derive(Debug, Clone, Copy)]
pub enum Devnet {
    /// PRT's test table: three levels with short clocks. Every test of
    /// this library but one runs on it.
    ThreeLevel,
    /// The table PRT deploys to a live network: two levels, with the
    /// clocks PRT gives a devnet.
    Production,
}

impl Devnet {
    /// A file or directory of the state.
    fn path(self, relative: &str) -> PathBuf {
        let root = match self {
            Self::ThreeLevel => DEVNET,
            Self::Production => DEVNET_PRODUCTION,
        };
        let path = PathBuf::from(root).join(relative);
        path.canonicalize().unwrap_or_else(|error| {
            panic!("{}: {error}; run `just sling setup` first", path.display())
        })
    }

    /// Where the state's deployment put `contract_id`.
    pub fn address(self, contract_id: &str) -> Address {
        let file = self
            .path("deployments/31337")
            .join(format!("{contract_id}.txt"));
        Address::from_hex(fs::read_to_string(file).unwrap()).unwrap()
    }
}

/// A per-request timeout on every test provider: a wedged anvil must
/// fail a test loudly, not hang it forever (observed once under a
/// full disk, 2026-07-11; the production provider carries its own
/// timeout in provider.rs).
pub fn rpc_client_with_timeout(url: alloy::transports::http::reqwest::Url) -> RpcClient {
    let http = alloy::transports::http::reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .expect("failed to build reqwest client");
    RpcClient::builder().transport(Http::with_client(http, url), true)
}

/// Mines `count` blocks on demand. The tests run anvil in automine
/// (a block per transaction, instantly); finality only advances with
/// new blocks, so waits for the finalized tag mine explicitly instead
/// of burning wall-clock seconds on interval mining.
pub async fn mine_blocks(provider: &impl Provider, count: u64) -> Result<()> {
    provider
        .raw_request::<_, serde_json::Value>("anvil_mine".into(), (count,))
        .await?;
    Ok(())
}

/// Anvil over a devnet bundle's state, with finality two blocks behind
/// latest. Pinned reads are served from the ~500 most recent states, which
/// anvil keeps in memory. By default it moves older ones to a dir under
/// ~/.foundry/anvil/tmp and never removes that dir on exit (anvil 1.5).
///
/// `--enable-tx-gas-limit` makes Anvil refuse a transaction whose gas limit
/// is above 2^24, as a chain does since Osaka (EIP-7825). Anvil 1.10.1 knows
/// the rule and leaves it off unless asked, and without it a transaction no
/// live chain would take passes here.
pub fn spawn_anvil(devnet: Devnet) -> AnvilInstance {
    Anvil::default()
        .args([
            "--max-persisted-states",
            "0",
            "--slots-in-an-epoch",
            "1",
            "--load-state",
            devnet.path("state.json").to_str().unwrap(),
            "--block-base-fee-per-gas",
            "0",
            "--enable-tx-gas-limit",
        ])
        .spawn()
}

/// A provider that signs with anvil key `index`.
pub fn wallet_provider(anvil: &AnvilInstance, index: usize) -> DynProvider {
    let mut signer: PrivateKeySigner = anvil.keys()[index].clone().into();
    signer.set_chain_id(Some(anvil.chain_id()));
    let provider = ProviderBuilder::new()
        .wallet(EthereumWallet::from(signer))
        .connect_client(rpc_client_with_timeout(anvil.endpoint_url()))
        .erased();
    // Automine confirms instantly; the default 250ms receipt poll
    // would dominate every `.watch()`.
    provider
        .client()
        .set_poll_interval(std::time::Duration::from_millis(10));
    provider
}

/// One Dave app over the echo template.
pub struct Deploy {
    pub sentries: Vec<Address>,
    pub claim_staging_period: u64,
    pub guardian: Address,
}

/// Deploys the app through the three-level bundle's DaveAppFactory, sending
/// from `provider`'s signer with automine on. Epoch 0 is sealed, empty, by
/// the consensus constructor.
pub async fn deploy_app(provider: &DynProvider, deploy: &Deploy) -> Result<AddressBook> {
    // Load the stored machine through the emulator and ask it for the root
    // hash, rather than reading the internal `hash_tree.sht` file directly.
    // The file layout is an emulator implementation detail; going through
    // `cm_load_new` + `cm_get_root_hash` is the only stable API.
    let initial_hash: [u8; 32] = {
        let mut machine = Machine::load(
            &program_path().join("machine-image"),
            &RuntimeConfig::quiet_console(),
        )
        .expect("failed to load stored machine");
        machine
            .root_hash()
            .expect("failed to read machine root hash")
    };
    deploy_app_from(Devnet::ThreeLevel, provider, deploy, initial_hash).await
}

/// [`deploy_app`] on the chain started from `devnet`, over the template
/// with hash `initial_hash`.
pub async fn deploy_app_from(
    devnet: Devnet,
    provider: &DynProvider,
    deploy: &Deploy,
    initial_hash: [u8; 32],
) -> Result<AddressBook> {
    let input_box = devnet.address("InputBox");
    let dave_app_factory = devnet.address("DaveAppFactory");
    let tournament_factory = devnet.address("MultiLevelTournamentFactory");

    let claim_staging_period = U256::from(deploy.claim_staging_period);
    let sentry_manager = Address::ZERO;
    let withdrawal_config = WithdrawalConfig {
        guardian: deploy.guardian,
        log2LeavesPerAccount: Default::default(),
        log2MaxNumOfAccounts: Default::default(),
        accountsDriveStartIndex: Default::default(),
        withdrawalOutputBuilder: Default::default(),
    };
    let salt = FixedBytes::default();

    let dave_app_factory_contract = IDaveAppFactory::new(dave_app_factory, provider);
    let (app, _) = dave_app_factory_contract
        .calculateDaveAppAddress(
            initial_hash.into(),
            claim_staging_period,
            sentry_manager,
            deploy.sentries.clone(),
            withdrawal_config.clone(),
            salt,
        )
        .call()
        .await
        .expect("failed to calculate Dave app addresses")
        .into();

    dave_app_factory_contract
        .newDaveApp(
            initial_hash.into(),
            claim_staging_period,
            sentry_manager,
            deploy.sentries.clone(),
            withdrawal_config,
            salt,
        )
        .send()
        .await?
        .watch()
        .await?;

    // The production discovery, genesis included.
    let book = AddressBook::new(app, provider).await?;
    assert_eq!(
        (book.input_box, book.tournament_factory, book.initial_hash),
        (input_box, tournament_factory, initial_hash),
        "the deployed app disagrees with the devnet bundle"
    );
    Ok(book)
}

/// The reader tests' fixture: key 0 deploys and is the only sentry, and
/// one input lands in epoch 1.
pub async fn spawn_anvil_and_provider() -> Result<(AnvilInstance, DynProvider, AddressBook)> {
    let anvil = spawn_anvil(Devnet::ThreeLevel);
    let provider = wallet_provider(&anvil, 0);
    let signer_address = anvil.addresses()[0];
    let address_book = deploy_app(
        &provider,
        &Deploy {
            sentries: vec![signer_address],
            claim_staging_period: 1000,
            guardian: Address::ZERO,
        },
    )
    .await?;

    IInputBox::new(address_book.input_box, &provider)
        .addInput(address_book.app, "Hello, world!".into())
        .send()
        .await?
        .watch()
        .await?;

    Ok((anvil, provider, address_book))
}
