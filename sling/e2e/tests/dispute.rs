// (c) Cartesi and individual authors (see AUTHORS)
// SPDX-License-Identifier: Apache-2.0 (see LICENSE)

//! The node's end-to-end test: the built binary, started as an operator
//! starts it, settles an epoch nobody disputes and then wins a dispute,
//! while it is stopped once, killed once, and inputs keep arriving. It then
//! settles the epoch those inputs made.
//!
//! Everything is judged from outside: the chain, the exit status, the log,
//! and the emulator's command line. The test reads neither the node's
//! database nor its code.
//!
//! It judges less than it seems to. The chain checks one step of the
//! node's computation, the first of the disputed epoch, which delivers a
//! maximum-size input. The emulator's command line checks two hashes per
//! epoch: the state the node claimed at its end, and the commitment it
//! posted to the root, which is built from the states sampled at the
//! root's stride. What the machine does between two samples is in neither;
//! the engine's own tests hold that (sling/docs/test-harness.md).
//!
//! A second test, at the end of this file, starts the node on PRT's
//! production table and settles two epochs there with no dispute.

use alloy::{
    primitives::{Address, U256},
    providers::Provider,
    sol_types::SolCall,
};
use anyhow::{Context, Result, ensure};
use cartesi_rollups_contracts::{dave_consensus::DaveConsensus, i_tournament::ITournament};
use cartesi_sling_e2e::{
    chain::{Chain, MAX_PAYLOAD, NODE, OPPONENT, Table},
    node::{Node, NodeConfig, loud, node_binary, tail},
    opponent::ConstantTree,
};
use std::time::{Duration, Instant};

/// The time between blocks. Tournament clocks count blocks and the test
/// mines them, so this is the pace of the node's clock: a response is free
/// for 25 blocks on the devnet's table, and at four blocks a second the
/// node answers within a few.
const PACE: Duration = Duration::from_millis(250);
/// The node's polling interval, in seconds: the smallest it takes.
const POLLING: u64 = 1;
/// Inputs per snapshot, small so that the runner commits batches of the
/// open epoch while the dispute runs.
const SNAPSHOT_GAP: u64 = 2;
/// The application's claim staging period, in blocks. The node is the only
/// sentry, so its own claim makes the sentries unanimous and no epoch
/// waits it out.
const STAGING: u64 = 1000;

/// The node is stopped with SIGTERM after this many advances of the
/// opponent,
const TERM_AFTER: usize = 3;
/// and killed with SIGKILL after this many, at the first moment a
/// transaction of its own waits in the pool.
const KILL_AFTER: usize = 12;
/// After the kill no block is mined for this long, so the restarted node
/// finds its transaction still pending.
const HOLD: Duration = Duration::from_millis(2500);
/// Small inputs are added to the open epoch after these many advances.
const INPUTS_AFTER: [usize; 5] = [6, 9, 10, 20, 30];

/// `ITournament.MatchDeletionReason`.
const BY_STEP: u8 = 0;
const BY_CHILD_TOURNAMENT: u8 = 2;
/// `ITournament.WinnerCommitment`.
const ONE: u8 = 1;
/// `ITournament.TournamentKind`.
const LEAF: u8 = 0;

/// The root's row of PRT's production table as PRT deploys it to a devnet:
/// the stride's logarithm, the height, and the blocks a root stays open.
const PRODUCTION_ROOT: (u64, u64, u64) = (38, 54, 8400);

#[tokio::test(flavor = "multi_thread")]
#[ignore = "starts the node's binary against Anvil over the devnet state; run by `just sling test-e2e`"]
async fn the_node_settles_an_epoch_and_wins_a_dispute() -> Result<()> {
    let started = Instant::now();
    let mut chain = Chain::spawn(Table::ThreeLevel, STAGING).await?;
    // Epoch 0 was sealed at deployment and is empty: this is the first
    // input of epoch 1, the one the dispute's proof will carry.
    chain.add_input(vec![0xab; MAX_PAYLOAD]).await?;

    let dir = tempfile::tempdir()?;
    let mut node = start_node(&chain, dir.path())?;
    let node_address = chain.address(NODE);

    // Epoch 0: nobody disputes it. The node joins alone, the test mines to
    // the root's close, and the node settles, which seals epoch 1.
    let root0 = chain.sealed_epochs().await?[0].tournament;
    settle_undisputed(&mut chain, &mut node, root0, 2).await?;
    let joined = chain.commitments_joined(root0).await?;
    assert_eq!(joined.len(), 1, "epoch 0 has one claim");
    assert_eq!(joined[0].submitter, node_address, "and it is the node's");
    assert_eq!(
        joined[0].finalStateHash, chain.template_hash,
        "epoch 0 holds no input, so the state claimed for it is the template's"
    );
    let sealed = chain.sealed_epochs().await?;
    assert_eq!(
        sealed[1].initialMachineStateHash, joined[0].finalStateHash,
        "epoch 1 starts at the state the node claimed for epoch 0"
    );
    let settled_zero = started.elapsed();
    eprintln!("epoch 0 settled and epoch 1 sealed after {settled_zero:?}");

    // Epoch 1: the opponent claims a constant tree, and the dispute runs
    // to a step proof at the leaf level.
    let root = sealed[1].tournament;
    let mut opponent = ConstantTree::new(&chain, OPPONENT, 0xee);
    let mut stopped = false;
    let mut killed = false;
    let mut inputs_added = 0;
    while chain.sealed_epochs().await?.len() < 3 {
        node.check()?;
        ensure!(
            started.elapsed() < Duration::from_secs(900),
            "epoch 2 was not sealed within fifteen minutes; the opponent sent {} transactions\n{}\n{}",
            opponent.sent.len(),
            chain.trace(),
            tail(&node.log(), 20)
        );
        let advances = opponent.count("advance");
        if !stopped && advances >= TERM_AFTER {
            stopped = true;
            let asked = Instant::now();
            let status = node.stop(libc::SIGTERM, Duration::from_secs(10))?;
            eprintln!(
                "SIGTERM in the dispute, after {advances} advances of the opponent: {status} in {:?}",
                asked.elapsed()
            );
            ensure!(status.code() == Some(0), "SIGTERM in the dispute: {status}");
            node.restart()?;
        } else if !killed && advances >= KILL_AFTER && pooled(&chain).await? > 0 {
            killed = true;
            let status = node.stop(libc::SIGKILL, Duration::from_secs(5))?;
            eprintln!(
                "SIGKILL after {advances} advances of the opponent, with a transaction of the node pooled: {status}"
            );
            node.restart()?;
            tokio::time::sleep(HOLD).await;
        }
        if inputs_added < INPUTS_AFTER.len() && advances >= INPUTS_AFTER[inputs_added] {
            chain.add_input(vec![inputs_added as u8 + 1; 32]).await?;
            inputs_added += 1;
        }
        if let Err(error) = opponent.turn(&chain, root).await {
            anyhow::bail!("the opponent: {error:#}\n{}", chain.trace());
        }
        chain.mine(1).await?;
        tokio::time::sleep(PACE).await;
    }
    assert!(
        stopped && killed,
        "the node was stopped and killed once each"
    );
    assert_eq!(inputs_added, INPUTS_AFTER.len());
    eprintln!(
        "epoch 2 sealed after {:?}; the opponent sent {} joins and {} advances",
        started.elapsed(),
        opponent.count("join"),
        opponent.count("advance")
    );

    // The node takes its bond back in every tournament it joined.
    let tournaments = chain.tournaments_under(root).await?;
    let waiting = Instant::now();
    loop {
        node.check()?;
        let mut recovered = 0;
        for &address in &tournaments {
            let events = chain.bonds_recovered(address).await?;
            recovered += events
                .iter()
                .filter(|event| event.claimer == node_address)
                .count();
        }
        if recovered == tournaments.len() {
            break;
        }
        ensure!(
            waiting.elapsed() < Duration::from_secs(120),
            "the node recovered {recovered} bonds of {}\n{}",
            tournaments.len(),
            chain.trace()
        );
        chain.mine(1).await?;
        tokio::time::sleep(PACE).await;
    }

    // Epoch 2: its five inputs arrived around the stop and the kill, and
    // nobody disputes it. The node joins alone and settles it, as it did
    // epoch 0.
    let root2 = chain.sealed_epochs().await?[2].tournament;
    settle_undisputed(&mut chain, &mut node, root2, 4).await?;
    eprintln!(
        "epoch 2 settled and epoch 3 sealed after {:?}",
        started.elapsed()
    );

    // What the chain shows. No transaction reverted, of any key.
    let reverted: Vec<_> = chain.mined.iter().filter(|mined| !mined.success).collect();
    assert!(reverted.is_empty(), "reverted: {reverted:?}");

    // One tournament per level, down to a leaf tournament.
    let mut leaf_level = None;
    for (level, &address) in tournaments.iter().enumerate() {
        let descriptor = chain
            .tournament(address)
            .tournamentDescriptor()
            .call()
            .await?;
        assert_eq!(descriptor.level, level as u64, "one tournament per level");
        if descriptor.kind == LEAF {
            leaf_level = Some(level);
        }
    }
    assert_eq!(
        leaf_level,
        Some(tournaments.len() - 1),
        "the dispute reached a leaf tournament"
    );

    // The node sealed at every level: the opponent joined each tournament
    // in the order that leaves the seal to the other side.
    use ITournament as T;
    let node_sent = |selector: [u8; 4]| chain.calls(NODE, selector).len();
    assert_eq!(
        node_sent(T::sealInnerMatchAndCreateInnerTournamentCall::SELECTOR),
        tournaments.len() - 1,
        "the node sealed every level above the leaf"
    );
    assert_eq!(node_sent(T::sealLeafMatchCall::SELECTOR), 1, "and the leaf");
    assert_eq!(
        opponent.count("seal inner") + opponent.count("seal leaf"),
        0
    );

    // Each match ended as the protocol says an honest win does: the leaf
    // match by a step proof, each match above it by its child tournament.
    for (level, &address) in tournaments.iter().enumerate() {
        let deleted = chain.matches_deleted(address).await?;
        assert_eq!(deleted.len(), 1, "one match at level {level}");
        let expected = if level + 1 == tournaments.len() {
            BY_STEP
        } else {
            BY_CHILD_TOURNAMENT
        };
        assert_eq!(
            deleted[0].reason, expected,
            "how the match at level {level} ended"
        );
    }
    assert_eq!(node_sent(T::winLeafMatchCall::SELECTOR), 1);
    assert_eq!(node_sent(T::winMatchByTimeoutCall::SELECTOR), 0);

    // The step proved is the first of the epoch, which delivers the
    // maximum-size input: the proof carries the whole input.
    let leaf = tournaments[tournaments.len() - 1];
    let sealed_leaf = chain.leaf_matches_sealed(leaf).await?;
    assert_eq!(sealed_leaf.len(), 1);
    assert!(sealed_leaf[0].divergencePosition.is_zero());
    let proof = chain.calls(NODE, T::winLeafMatchCall::SELECTOR)[0];
    assert!(
        proof.calldata_bytes > MAX_PAYLOAD,
        "the leaf proof carries the input: {} bytes of calldata",
        proof.calldata_bytes
    );
    eprintln!(
        "winLeafMatch: {} bytes of calldata, {} gas",
        proof.calldata_bytes, proof.gas_used
    );

    // The root's winner is the node's commitment, and epoch 2 starts at
    // the state the node claimed, not the opponent's.
    let joined = chain.commitments_joined(root).await?;
    assert_ne!(
        joined[0].submitter, node_address,
        "the opponent joined the root first"
    );
    let ours = joined
        .iter()
        .find(|event| event.submitter == node_address)
        .context("the node did not join the root")?;
    let created = &chain.matches_created(root).await?[0];
    let deleted = &chain.matches_deleted(root).await?[0];
    let winner = if deleted.winnerCommitment == ONE {
        created.one
    } else {
        created.two
    };
    assert_eq!(
        winner, ours.commitment,
        "the root's winner is the node's commitment"
    );
    let sealed = chain.sealed_epochs().await?;
    assert_eq!(
        sealed[2].initialMachineStateHash, ours.finalStateHash,
        "epoch 2 starts at the state the node claimed for epoch 1"
    );
    // The five inputs added during the dispute are epoch 2's.
    assert_eq!(
        sealed[2].inputIndexUpperBound - sealed[2].inputIndexLowerBound,
        U256::from(INPUTS_AFTER.len())
    );

    // Epoch 2 has one claim, the node's, and epoch 3 starts at it.
    let joined2 = chain.commitments_joined(root2).await?;
    assert_eq!(joined2.len(), 1, "epoch 2 has one claim");
    assert_eq!(joined2[0].submitter, node_address, "and it is the node's");
    assert_eq!(
        sealed[3].initialMachineStateHash, joined2[0].finalStateHash,
        "epoch 3 starts at the state the node claimed for epoch 2"
    );

    // What the node posted to each root, against a computation that is not
    // the node's: the emulator's command line, run epoch by epoch from the
    // template over the inputs as the InputBox emitted them. Two hashes
    // per epoch: the state at its end, and the commitment, which is the
    // epoch's computation hash sampled at the root's stride. Epoch 2's
    // inputs are the ones the node took in around its stop and its kill.
    let mut start = chain.template.clone();
    for (epoch, seal) in sealed.iter().take(3).enumerate() {
        let posted = chain.commitments_joined(seal.tournament).await?;
        let posted = posted
            .iter()
            .find(|event| event.submitter == node_address)
            .with_context(|| format!("the node did not join the root of epoch {epoch}"))?;
        let computed = chain.emulator_epoch(dir.path(), &start, seal).await?;
        assert_eq!(
            posted.finalStateHash, computed.state,
            "the state the node claimed for epoch {epoch}, against the emulator's"
        );
        assert_eq!(
            posted.commitment, computed.commitment,
            "the commitment the node posted to the root of epoch {epoch}, against the emulator's"
        );
        start = computed.machine;
    }

    // The consensus steps, by their events: the node, the only sentry,
    // claimed each epoch's state, and that state was staged.
    let claims = chain.sentry_claims().await?;
    let staged = chain.staged_epochs().await?;
    for (epoch, state) in [
        (0u64, sealed[1].initialMachineStateHash),
        (1, ours.finalStateHash),
        (2, joined2[0].finalStateHash),
    ] {
        let epoch = U256::from(epoch);
        let claim = claims
            .iter()
            .find(|claim| claim.epochNumber == epoch)
            .with_context(|| format!("no sentry claim for epoch {epoch}"))?;
        assert_eq!(claim.sentry, node_address);
        assert_eq!(claim.postEpochMachineStateHash, state);
        let stage = staged
            .iter()
            .find(|stage| stage.epochNumber == epoch)
            .with_context(|| format!("epoch {epoch} was not staged"))?;
        assert_eq!(stage.stagedPostEpochMachineStateHash, state);
    }
    assert_eq!(
        node_sent(DaveConsensus::acceptStagedTournamentResultCall::SELECTOR),
        3,
        "the node accepted the three epochs"
    );

    // The exit status and the log. A SIGTERM ends an idle node with status
    // 0, and the log holds no line an operator would have to read.
    let asked = Instant::now();
    let status = node.stop(libc::SIGTERM, Duration::from_secs(10))?;
    eprintln!("SIGTERM at the end: {status} in {:?}", asked.elapsed());
    assert_eq!(status.code(), Some(0));
    let log = node.log();
    let unexpected: Vec<_> = loud(&log).collect();
    assert!(unexpected.is_empty(), "{}", unexpected.join("\n"));
    eprintln!(
        "{} log lines, none an operator must read; {} transactions mined; {:?} in all",
        log.lines().count(),
        chain.mined.len(),
        started.elapsed()
    );
    Ok(())
}

/// The node on PRT's production table, the one a live deployment runs: the
/// built binary starts on the release's devnet state that carries it and
/// settles two epochs nobody disputes, the second with a maximum-size
/// input and a small one. A table the node's validator refused would fail
/// the start; a commitment the deployed tournament refused would fail the
/// join.
///
/// No dispute runs here: the table's clocks, even a devnet's, are sized
/// for commitments that take hours, and its second level is never built.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "starts the node's binary against Anvil over the devnet state; run by `just sling test-e2e`"]
async fn the_node_settles_two_epochs_on_the_production_table() -> Result<()> {
    let started = Instant::now();
    let mut chain = Chain::spawn(Table::Production, STAGING).await?;
    chain.add_input(vec![0xab; MAX_PAYLOAD]).await?;
    chain.add_input(vec![0xcd]).await?;
    let root0 = chain.sealed_epochs().await?[0].tournament;
    let row = chain
        .tournament(root0)
        .tournamentDescriptor()
        .call()
        .await?;
    assert_eq!(
        (row.log2Stride, row.height, row.allowance),
        PRODUCTION_ROOT,
        "the root's stride, height and allowance are not PRT's production table on a devnet"
    );

    let dir = tempfile::tempdir()?;
    let mut node = start_node(&chain, dir.path())?;
    let node_address = chain.address(NODE);
    settle_undisputed(&mut chain, &mut node, root0, 2).await?;
    let settled_zero = started.elapsed();
    let root1 = chain.sealed_epochs().await?[1].tournament;
    settle_undisputed(&mut chain, &mut node, root1, 3).await?;

    let sealed = chain.sealed_epochs().await?;
    assert_eq!(chain.inputs().await?.len(), 2);
    assert_eq!(
        sealed[1].inputIndexUpperBound - sealed[1].inputIndexLowerBound,
        U256::from(2),
        "both inputs are epoch 1's"
    );
    // The state and the commitment the node posted to each root, against
    // the emulator's command line, as in the test above. At this table's
    // root stride the command line samples every 2^18 cycles, so each
    // input's window holds states from inside its run: the commitment of
    // epoch 1 is built from distinct runs in its first window and in its
    // second.
    let mut start = chain.template.clone();
    for (epoch, root) in [root0, root1].into_iter().enumerate() {
        let joined = chain.commitments_joined(root).await?;
        assert_eq!(joined.len(), 1, "epoch {epoch} has one claim");
        assert_eq!(joined[0].submitter, node_address, "and it is the node's");
        let computed = chain
            .emulator_epoch(dir.path(), &start, &sealed[epoch])
            .await?;
        assert_eq!(
            joined[0].finalStateHash, computed.state,
            "the state the node claimed for epoch {epoch}, against the emulator's"
        );
        assert_eq!(
            joined[0].commitment, computed.commitment,
            "the commitment the node posted to the root of epoch {epoch}, against the emulator's"
        );
        assert_eq!(
            sealed[epoch + 1].initialMachineStateHash,
            computed.state,
            "epoch {} starts at the state the node claimed for epoch {epoch}",
            epoch + 1
        );
        start = computed.machine;
    }
    assert_eq!(
        sealed[1].initialMachineStateHash, chain.template_hash,
        "epoch 0 holds no input, so epoch 1 starts at the template"
    );

    let status = node.stop(libc::SIGTERM, Duration::from_secs(10))?;
    assert_eq!(status.code(), Some(0));
    let log = node.log();
    let unexpected: Vec<_> = loud(&log).collect();
    assert!(unexpected.is_empty(), "{}", unexpected.join("\n"));
    eprintln!(
        "production table: epoch 0 settled after {settled_zero:?}, epoch 1 after {:?}; \
         {} log lines, none an operator must read; {} blocks mined",
        started.elapsed(),
        log.lines().count(),
        chain.latest().await?
    );
    Ok(())
}

/// Starts the node on `chain`'s application, with its data and its log
/// under `dir`.
fn start_node(chain: &Chain, dir: &std::path::Path) -> Result<Node> {
    Node::start(NodeConfig {
        binary: node_binary()?,
        template: chain.template.clone(),
        app: chain.app.to_string(),
        endpoint: chain.anvil.endpoint(),
        chain_id: chain.anvil.chain_id(),
        private_key: chain.private_key(NODE),
        data_dir: dir.join("data"),
        log: dir.join("node.log"),
        polling_interval_seconds: POLLING,
        snapshot_gap_inputs: SNAPSHOT_GAP,
    })
}

/// Mines until the consensus has sealed `epochs` epochs, for an epoch
/// nobody disputes: once the node has joined `root` the test mines to the
/// root's close, and the node settles, which seals the next epoch.
async fn settle_undisputed(
    chain: &mut Chain,
    node: &mut Node,
    root: Address,
    epochs: usize,
) -> Result<()> {
    let waiting = Instant::now();
    let mut closed = false;
    while chain.sealed_epochs().await?.len() < epochs {
        node.check()?;
        ensure!(
            waiting.elapsed() < Duration::from_secs(300),
            "epoch {} was not sealed within five minutes\n{}\n{}",
            epochs - 1,
            chain.trace(),
            tail(&node.log(), 20)
        );
        if !closed && !chain.commitments_joined(root).await?.is_empty() {
            let close = chain.closes_at(root).await?;
            chain.mine_to(close).await?;
            closed = true;
        }
        chain.mine(1).await?;
        tokio::time::sleep(PACE).await;
    }
    Ok(())
}

/// How many transactions of the node wait in the pool.
async fn pooled(chain: &Chain) -> Result<u64> {
    let address = chain.address(NODE);
    let mined = chain.provider.get_transaction_count(address).await?;
    let pending = chain
        .provider
        .get_transaction_count(address)
        .pending()
        .await?;
    Ok(pending - mined)
}
