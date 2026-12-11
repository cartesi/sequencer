// (c) Cartesi and individual authors (see AUTHORS)
// SPDX-License-Identifier: Apache-2.0 (see LICENSE)

//! What the node's end-to-end tests need, and nothing of the node's.
//!
//! The tests (`tests/dispute.rs`) are tests of the program that ships: the
//! built `cartesi-sling-node`, started the way an operator starts it,
//! against the contracts of the pinned rollups-contracts release. It is
//! judged by what an operator can see: the chain, the exit status and the
//! log. So this crate links no code of the node. It shares with it only
//! the generated contract bindings.
//!
//! - [`chain`]: Anvil over one of the release's two devnet states, one
//!   application made through `DaveAppFactory`, a miner that checks every
//!   receipt, and readers for the events the scenarios judge by.
//! - [`node`]: the node as a child process: started, signalled, reaped,
//!   and its log read.
//! - [`opponent`]: a dishonest player that needs no machine.

pub mod chain;
pub mod node;
pub mod opponent;
