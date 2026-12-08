// (c) Cartesi and individual authors (see AUTHORS)
// SPDX-License-Identifier: Apache-2.0 (see LICENSE)

//! A dishonest player that needs no machine: it commits to a tree whose
//! every leaf is the same wrong hash.
//!
//! Each node of such a tree is the hash of the node below with itself, so
//! the whole tree is one list of hashes, one per height. The contracts
//! check a commitment against itself, never against a machine, so the
//! player can join at every level. In a bisection the search goes left
//! wherever the two left children differ, and a constant tree's left child
//! never equals the honest one, so every match ends at position 0, where
//! the state both sides agree on is the tournament's initial state and
//! needs no proof. At the leaf the contract runs the state transition
//! itself, and only the honest claim can be its result.
//!
//! So this player always loses, and always at the first step of the epoch.
//! It cannot be aimed anywhere else. With an input in the epoch that step
//! delivers the input, whose bytes ride inside the honest side's proof.

use alloy::{
    primitives::{Address, FixedBytes, keccak256},
    providers::DynProvider,
};
use anyhow::{Context, Result, ensure};
use cartesi_rollups_contracts::i_tournament::{ITournament, Match};

use crate::chain::Chain;

/// `Match.Phase` of the tournament interface.
const BISECTING: u8 = 1;
const READY_TO_SEAL: u8 = 2;
/// `ITournament.TournamentKind`.
const LEAF: u8 = 0;

pub struct ConstantTree {
    wallet: DynProvider,
    leaf: FixedBytes<32>,
    joined: Vec<Address>,
    /// What it sent, in order: "join", "advance", "seal inner", "seal leaf".
    pub sent: Vec<&'static str>,
}

impl ConstantTree {
    /// A player on Anvil key `key` whose every leaf is `fill` repeated.
    pub fn new(chain: &Chain, key: usize, fill: u8) -> Self {
        Self {
            wallet: chain.wallet(key),
            leaf: FixedBytes([fill; 32]),
            joined: vec![],
            sent: vec![],
        }
    }

    pub fn count(&self, what: &str) -> usize {
        self.sent.iter().filter(|sent| **sent == what).count()
    }

    /// The tree's node at each height, the leaf first.
    fn nodes(&self, height: usize) -> Vec<FixedBytes<32>> {
        let mut nodes = vec![self.leaf];
        for _ in 0..height {
            let below = nodes[nodes.len() - 1];
            nodes.push(keccak256([below.as_slice(), below.as_slice()].concat()));
        }
        nodes
    }

    /// Sends at most one transaction, into the pool: the caller mines.
    ///
    /// It joins in the order that leaves every seal to the other side. A
    /// match is sealed by the side whose leaves the seal reveals: the first
    /// to join where the tournament's height is odd, the second where it
    /// is even. So it joins an even tournament at once and an odd one only
    /// after another commitment.
    pub async fn turn(&mut self, chain: &Chain, root: Address) -> Result<()> {
        for address in chain.tournaments_under(root).await? {
            let tournament = ITournament::new(address, self.wallet.clone());
            let descriptor = tournament.tournamentDescriptor().call().await?;
            let height = usize::try_from(descriptor.height)?;
            let nodes = self.nodes(height);
            let mine = nodes[height];

            if !self.joined.contains(&address) {
                if height % 2 == 1 && chain.commitments_joined(address).await?.is_empty() {
                    continue;
                }
                let bond = tournament.bondValue().call().await?;
                let call = tournament
                    .joinTournament(
                        self.leaf,
                        nodes[..height].to_vec(),
                        nodes[height - 1],
                        nodes[height - 1],
                    )
                    .value(bond);
                let gas = call.estimate_gas().await.context("the opponent's join")?;
                let _ = call.gas(padded(gas)).send().await?;
                self.joined.push(address);
                self.sent.push("join");
                return Ok(());
            }

            for created in chain.matches_created(address).await? {
                let side = if created.one == mine {
                    0u8
                } else if created.two == mine {
                    1u8
                } else {
                    continue;
                };
                let id = Match::Id {
                    commitmentOne: created.one,
                    commitmentTwo: created.two,
                };
                let bisecting = tournament
                    .bisectingMatch(created.matchIdHash)
                    .call()
                    .await?;
                if bisecting.actualPhase == BISECTING {
                    ensure!(
                        bisecting.value.segmentStartPosition.is_zero(),
                        "the bisection left position 0"
                    );
                    if bisecting.value.responder != side {
                        continue;
                    }
                    let at = usize::try_from(bisecting.value.currentHeight)?;
                    let call = tournament.advanceMatch(
                        id,
                        nodes[at - 1],
                        nodes[at - 1],
                        nodes[at - 2],
                        nodes[at - 2],
                    );
                    let gas = call
                        .estimate_gas()
                        .await
                        .context("the opponent's advance")?;
                    let _ = call.gas(padded(gas)).send().await?;
                    self.sent.push("advance");
                    return Ok(());
                }
                let ready = tournament
                    .readyToSealMatch(created.matchIdHash)
                    .call()
                    .await?;
                if ready.actualPhase == READY_TO_SEAL && ready.value.responder == side {
                    ensure!(
                        ready.value.segmentStartPosition.is_zero(),
                        "the bisection left position 0"
                    );
                    // Position 0: both sides agree on the tournament's
                    // initial state, which needs no proof.
                    let agree = descriptor.initialHash;
                    if descriptor.kind == LEAF {
                        let call =
                            tournament.sealLeafMatch(id, self.leaf, self.leaf, agree, vec![]);
                        let gas = call
                            .estimate_gas()
                            .await
                            .context("the opponent's leaf seal")?;
                        let _ = call.gas(padded(gas)).send().await?;
                        self.sent.push("seal leaf");
                    } else {
                        let call = tournament.sealInnerMatchAndCreateInnerTournament(
                            id,
                            self.leaf,
                            self.leaf,
                            agree,
                            vec![],
                        );
                        let gas = call
                            .estimate_gas()
                            .await
                            .context("the opponent's inner seal")?;
                        let _ = call.gas(padded(gas)).send().await?;
                        self.sent.push("seal inner");
                    }
                    return Ok(());
                }
            }
        }
        Ok(())
    }
}

/// An estimate with half again as headroom: the state can move between the
/// estimate and the block.
fn padded(estimate: u64) -> u64 {
    estimate.saturating_add(estimate / 2)
}
