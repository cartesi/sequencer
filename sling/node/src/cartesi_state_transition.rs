// (c) Cartesi and individual authors (see AUTHORS)
// SPDX-License-Identifier: Apache-2.0 (see LICENSE)

//! PRT's `CartesiStateTransition`, as far as the node reads it. The
//! rollups-contracts crate binds the tournament through its interfaces and
//! has no binding for the state transition contract, so the node declares
//! here the two getters it calls at startup and the errors it names when a
//! transaction reverts.

alloy::sol! {
    #[sol(rpc)]
    interface CartesiStateTransition {
        error CounterOutsideEpoch(uint256 counter);
        error InvalidAccessLogProofLength(uint256 consumed, uint256 provided);
        error InputBytesWithoutInput(uint64 inputLength);
        // OpenZeppelin's SafeCast, which the contract casts with.
        error SafeCastOverflowedUintDowncast(uint8 bits, uint256 value);

        function CM_MARCHID() external view returns (uint64);
        function UARCH_PRISTINE_STATE_HASH() external view returns (bytes32);
    }
}
