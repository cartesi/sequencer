//! The uarch state's node the sling node reads.
//!
//! The emulator's addresses, its pristine uarch, its HTIF fields and the
//! widths of the meta-cycle fields are compiled into the contracts as well:
//! into the step verifier behind the state transition, and into
//! DaveConsensus. The two sides must agree, and this repository holds no
//! contract source to compare constants with. The deployed code of the
//! pinned rollups-contracts release is the reference instead. At startup
//! the node compares the state transition's `CM_MARCHID` and pristine uarch
//! hash with the linked emulator's and refuses a difference
//! (`args::discover_deployed_tournament`). Every other value is checked by
//! what the contracts accept: the harness tests settle epochs and win
//! disputes against the release's devnet state (`harness::tests`).

/// The uarch state's node in the machine hash tree, which every uarch reset
/// rewrites whole (solidity-step's `EmulatorCompat.resetState`), to the hash
/// `Machine::uarch_pristine_hash` returns.
pub use cartesi_machine::constants::ar::{UARCH_STATE_LOG2_SIZE, UARCH_STATE_START};
