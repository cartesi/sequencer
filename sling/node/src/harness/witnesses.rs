// (c) Cartesi and individual authors (see AUTHORS)
// SPDX-License-Identifier: Apache-2.0 (see LICENSE)

//! The node's transition witnesses, replayed through the deployed step.
//!
//! A dispute ends in one call: the tournament hands the agreed state, the
//! position and the node's witness bytes to `CartesiStateTransition`, which
//! asks the application's `DaveConsensus` for the root of an input and
//! returns the state after. A dispute in the other harness tests reaches
//! that call at one position, wherever the adversary's tail diverges. The
//! tests here reach the shapes a dispute does not choose. Each takes the
//! two states from a ruler on the template and the witness from the
//! dispute facade over the node's own store, as the Hero does, and asks
//! the deployed step for the state after, with the consensus as provider.
//!
//! The consensus roots only the inputs of its sealed epoch, and checks
//! each against the InputBox. So the application gets its inputs while
//! epoch 0 is open, and settling epoch 0 seals epoch 1 over them.

use super::tests::settle;
use super::*;
use crate::engine::machine_stf::tests::seam_witnesses;
use crate::engine::{DisputeSource, Hashing, MachineStf, Ruler, Stf, Structure};
use crate::merkle::Digest;
use alloy::primitives::{B256, U256};
use cartesi_rollups_contracts::{
    i_cartesi_state_transition::ICartesiStateTransition,
    i_multi_level_tournament_factory::IMultiLevelTournamentFactory,
};

/// The epoch that holds the inputs.
const EPOCH: u64 = 1;

/// An application whose sealed epoch holds inputs, and a node that rolled
/// that epoch.
struct Sealed {
    world: World,
    node: Node,
    /// The inputs as the node read them from the InputBox.
    inputs: Vec<Vec<u8>>,
    /// The state transition the tournament factory deploys with.
    step: Address,
}

impl Sealed {
    async fn over(template: PathBuf, payloads: &[&[u8]]) -> Result<Self> {
        let mut world = World::spawn_on_template(&[], 0, template).await?;
        for payload in payloads {
            world.add_input(payload.to_vec()).await?;
        }
        let mut node = world.honest_node().await?;
        settle(&mut node, &mut world, 0).await?;
        node.roll(&mut world, EPOCH).await?;

        // Epoch 0 took no input, so the sealed epoch starts on the
        // template, and a ruler on the template walks it.
        let sealed = world.sealed_epochs().await?;
        ensure!(sealed.len() == 2, "settling epoch 0 seals epoch 1");
        ensure!(
            sealed[1].initialMachineStateHash == B256::from(world.book.initial_hash),
            "the sealed epoch does not start on the template"
        );
        let inputs = Storage::new(node.state_dir.path())?.inputs(EPOCH)?;
        ensure!(
            inputs.len() == payloads.len(),
            "the sealed epoch holds the inputs"
        );

        let step = IMultiLevelTournamentFactory::new(
            world.book.tournament_factory,
            world.chain.provider().clone(),
        )
        .stateTransition()
        .call()
        .await?;
        Ok(Self {
            world,
            node,
            inputs,
            step,
        })
    }

    fn template_stf(&self) -> Result<(TempDir, MachineStf)> {
        let work = tempfile::tempdir()?;
        let stf = MachineStf::load(&self.world.template, Hashing::Sampled)?
            .with_inputs(self.inputs.clone(), work.path().to_path_buf());
        Ok((work, stf))
    }

    /// The states before and after the transition at `position`.
    fn states(&self, position: U256) -> Result<(Digest, Digest)> {
        let (_work, stf) = self.template_stf()?;
        let mut ruler = Ruler::new(stf, Structure::PRODUCTION, self.inputs.len() as u64);
        ruler.advance(position)?;
        let before = ruler.state_hash()?;
        let (_, after) = ruler.prove_transition()?;
        Ok((before, after))
    }

    /// The state the deployed step returns.
    async fn deployed_step(
        &self,
        before: Digest,
        position: U256,
        proof: Vec<u8>,
    ) -> Result<Digest> {
        let after = ICartesiStateTransition::new(self.step, self.world.chain.provider().clone())
            .transitionState(
                before.into(),
                position,
                proof.into(),
                self.world.book.consensus,
            )
            .call()
            .await?;
        Ok(after.into())
    }

    /// The deployed step, given the node's witness at `position`, returns
    /// the state the node expects.
    async fn replay(&self, shape: &str, position: U256) -> Result<Digest> {
        let (before, after) = self.states(position)?;
        let proof = DisputeSource::on_store(Storage::new(self.node.state_dir.path())?, EPOCH)?
            .prove_transition(position, before, after)?;
        let stepped = self
            .deployed_step(before, position, proof)
            .await
            .with_context(|| format!("{shape}: the deployed step refused the witness"))?;
        ensure!(
            stepped == after,
            "{shape}: the deployed step returned {stepped}, the node expected {after}"
        );
        Ok(after)
    }
}

/// The largest payload the InputBox takes (tests.rs pins the boundary).
const MAX_PAYLOAD: usize = ((1 << 16) - 4 - 9 * 32) / 32 * 32;

/// The echo program over three inputs: the openings of the first input,
/// of the second (a nonzero index at the provider), of a maximum-size one
/// and of a window with no input (the provider answers zero), a plain
/// uarch step and a closing slot. Then the input budget's seams and the
/// openings on a terminal machine, on machines no input reaches by
/// execution: the step does not ask where a state came from, so they
/// replay over this application's first input.
#[tokio::test]
#[ignore = "needs the devnet bundle and the echo image; run `just sling test-harness`"]
async fn the_deployed_step_accepts_the_node_witnesses() -> Result<()> {
    let structure = Structure::PRODUCTION;
    let big = [0xab; MAX_PAYLOAD];
    let sealed = Sealed::over(
        program_path().join("machine-image"),
        &[&b"hello dave"[..], &b"hello again, dave"[..], &big[..]],
    )
    .await?;

    for (shape, position) in [
        ("the first input's opening", U256::ZERO),
        ("a plain uarch step", U256::ONE),
        ("a closing slot", U256::from(structure.big_span() - 1)),
        ("the second input's opening", structure.window_start(1)),
        ("a maximum-size input's opening", structure.window_start(2)),
        ("an inputless window's opening", structure.window_start(3)),
    ] {
        sealed.replay(shape, position).await?;
    }

    for seam in seam_witnesses(&sealed.inputs[0])? {
        let stepped = sealed
            .deployed_step(seam.before, seam.position, seam.proof)
            .await
            .with_context(|| format!("{}: the deployed step refused the witness", seam.shape))?;
        ensure!(
            stepped == seam.after,
            "{}: the deployed step returned {stepped}, the node expected {}",
            seam.shape,
            seam.after
        );
    }
    Ok(())
}

/// The yield program rejects its input, so the closing slot of the big
/// cycle in which it yields carries the revert: the state after is the
/// one before the input, which the step restores from the shadow slot.
#[tokio::test]
#[ignore = "needs the devnet bundle and the yield image; run `just sling test-harness`"]
async fn the_deployed_step_accepts_the_revert_closing_slot() -> Result<()> {
    let template = program_path()
        .join("../yield/machine-image")
        .canonicalize()?;
    let sealed = Sealed::over(template, &[&b"hello dave"[..]]).await?;

    let (_work, mut stf) = sealed.template_stf()?;
    stf.feed(0)?;
    let bigs = stf.run_big(u64::MAX)?;
    ensure!(bigs > 0 && stf.yielded()?, "the guest runs, then yields");
    let closing = U256::from(bigs) * U256::from(Structure::PRODUCTION.big_span()) - U256::ONE;

    let after = sealed
        .replay("the revert-carrying closing slot", closing)
        .await?;
    ensure!(
        after == Digest::from(sealed.world.book.initial_hash),
        "the revert restores the state before the input"
    );
    Ok(())
}
