///Module containing a contract's types and functions.
/**

```solidity
library Machine {
    type Hash is bytes32;
}
```*/
#[allow(
    non_camel_case_types,
    non_snake_case,
    clippy::pub_underscore_fields,
    clippy::style,
    clippy::empty_structs_with_brackets
)]
pub mod Machine {
    use super::*;
    use alloy::sol_types as alloy_sol_types;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct Hash(alloy::sol_types::private::FixedBytes<32>);
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Hash>
        for alloy::sol_types::private::FixedBytes<32> {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy::sol_types::sol_data::FixedBytes<
                32,
            > as alloy_sol_types::SolType>::Token<'_> {
                alloy_sol_types::private::SolTypeValue::<
                    alloy::sol_types::sol_data::FixedBytes<32>,
                >::stv_to_tokens(self)
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::SolType>::tokenize(self)
                    .0
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::SolType>::abi_encode_packed_to(self, out)
            }
            #[inline]
            fn stv_abi_packed_encoded_size(&self) -> usize {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::SolType>::abi_encoded_size(self)
            }
        }
        impl Hash {
            /// The Solidity type name.
            pub const NAME: &'static str = stringify!(@ name);
            /// Convert from the underlying value type.
            #[inline]
            pub const fn from_underlying(
                value: alloy::sol_types::private::FixedBytes<32>,
            ) -> Self {
                Self(value)
            }
            /// Return the underlying value.
            #[inline]
            pub const fn into_underlying(
                self,
            ) -> alloy::sol_types::private::FixedBytes<32> {
                self.0
            }
            /// Return the single encoding of this value, delegating to the
            /// underlying type.
            #[inline]
            pub fn abi_encode(&self) -> alloy_sol_types::private::Vec<u8> {
                <Self as alloy_sol_types::SolType>::abi_encode(&self.0)
            }
            /// Return the packed encoding of this value, delegating to the
            /// underlying type.
            #[inline]
            pub fn abi_encode_packed(&self) -> alloy_sol_types::private::Vec<u8> {
                <Self as alloy_sol_types::SolType>::abi_encode_packed(&self.0)
            }
        }
        #[automatically_derived]
        impl From<alloy::sol_types::private::FixedBytes<32>> for Hash {
            fn from(value: alloy::sol_types::private::FixedBytes<32>) -> Self {
                Self::from_underlying(value)
            }
        }
        #[automatically_derived]
        impl From<Hash> for alloy::sol_types::private::FixedBytes<32> {
            fn from(value: Hash) -> Self {
                value.into_underlying()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for Hash {
            type RustType = alloy::sol_types::private::FixedBytes<32>;
            type Token<'a> = <alloy::sol_types::sol_data::FixedBytes<
                32,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = Self::NAME;
            const ENCODED_SIZE: Option<usize> = <alloy::sol_types::sol_data::FixedBytes<
                32,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: Option<usize> = <alloy::sol_types::sol_data::FixedBytes<
                32,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::SolType>::type_check(token)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::SolType>::detokenize(token)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for Hash {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(rust)
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(rust, out)
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic(rust)
            }
        }
    };
    use alloy::contract as alloy_contract;
    /**Creates a new wrapper around an on-chain [`Machine`](self) contract instance.

See the [wrapper's documentation](`MachineInstance`) for more details.*/
    #[inline]
    pub const fn new<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(
        address: alloy_sol_types::private::Address,
        __provider: P,
    ) -> MachineInstance<P, N> {
        MachineInstance::<P, N>::new(address, __provider)
    }
    /**A [`Machine`](self) instance.

Contains type-safe methods for interacting with an on-chain instance of the
[`Machine`](self) contract located at a given `address`, using a given
provider `P`.

If the contract bytecode is available (see the [`sol!`](alloy_sol_types::sol!)
documentation on how to provide it), the `deploy` and `deploy_builder` methods can
be used to deploy a new instance of the contract.

See the [module-level documentation](self) for all the available methods.*/
    #[derive(Clone)]
    pub struct MachineInstance<P, N = alloy_contract::private::Ethereum> {
        address: alloy_sol_types::private::Address,
        provider: P,
        _network: ::core::marker::PhantomData<N>,
    }
    #[automatically_derived]
    impl<P, N> ::core::fmt::Debug for MachineInstance<P, N> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            f.debug_tuple("MachineInstance").field(&self.address).finish()
        }
    }
    /// Instantiation and getters/setters.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > MachineInstance<P, N> {
        /**Creates a new wrapper around an on-chain [`Machine`](self) contract instance.

See the [wrapper's documentation](`MachineInstance`) for more details.*/
        #[inline]
        pub const fn new(
            address: alloy_sol_types::private::Address,
            __provider: P,
        ) -> Self {
            Self {
                address,
                provider: __provider,
                _network: ::core::marker::PhantomData,
            }
        }
        /// Returns a reference to the address.
        #[inline]
        pub const fn address(&self) -> &alloy_sol_types::private::Address {
            &self.address
        }
        /// Sets the address.
        #[inline]
        pub fn set_address(&mut self, address: alloy_sol_types::private::Address) {
            self.address = address;
        }
        /// Sets the address and returns `self`.
        pub fn at(mut self, address: alloy_sol_types::private::Address) -> Self {
            self.set_address(address);
            self
        }
        /// Returns a reference to the provider.
        #[inline]
        pub const fn provider(&self) -> &P {
            &self.provider
        }
    }
    impl<P: ::core::clone::Clone, N> MachineInstance<&P, N> {
        /// Clones the provider and returns a new instance with the cloned provider.
        #[inline]
        pub fn with_cloned_provider(self) -> MachineInstance<P, N> {
            MachineInstance {
                address: self.address,
                provider: ::core::clone::Clone::clone(&self.provider),
                _network: ::core::marker::PhantomData,
            }
        }
    }
    /// Function calls.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > MachineInstance<P, N> {
        /// Creates a new call builder using this contract instance's provider and address.
        ///
        /// Note that the call can be any function call, not just those defined in this
        /// contract. Prefer using the other methods for building type-safe contract calls.
        pub fn call_builder<C: alloy_sol_types::SolCall>(
            &self,
            call: &C,
        ) -> alloy_contract::SolCallBuilder<&P, C, N> {
            alloy_contract::SolCallBuilder::new_sol(&self.provider, &self.address, call)
        }
    }
    /// Event filters.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > MachineInstance<P, N> {
        /// Creates a new event filter using this contract instance's provider and address.
        ///
        /// Note that the type can be any event, not just those defined in this contract.
        /// Prefer using the other methods for building type-safe event filters.
        pub fn event_filter<E: alloy_sol_types::SolEvent>(
            &self,
        ) -> alloy_contract::Event<&P, E, N> {
            alloy_contract::Event::new_sol(&self.provider, &self.address)
        }
    }
}
///Module containing a contract's types and functions.
/**

```solidity
library Tree {
    type Node is bytes32;
}
```*/
#[allow(
    non_camel_case_types,
    non_snake_case,
    clippy::pub_underscore_fields,
    clippy::style,
    clippy::empty_structs_with_brackets
)]
pub mod Tree {
    use super::*;
    use alloy::sol_types as alloy_sol_types;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct Node(alloy::sol_types::private::FixedBytes<32>);
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Node>
        for alloy::sol_types::private::FixedBytes<32> {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy::sol_types::sol_data::FixedBytes<
                32,
            > as alloy_sol_types::SolType>::Token<'_> {
                alloy_sol_types::private::SolTypeValue::<
                    alloy::sol_types::sol_data::FixedBytes<32>,
                >::stv_to_tokens(self)
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::SolType>::tokenize(self)
                    .0
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::SolType>::abi_encode_packed_to(self, out)
            }
            #[inline]
            fn stv_abi_packed_encoded_size(&self) -> usize {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::SolType>::abi_encoded_size(self)
            }
        }
        impl Node {
            /// The Solidity type name.
            pub const NAME: &'static str = stringify!(@ name);
            /// Convert from the underlying value type.
            #[inline]
            pub const fn from_underlying(
                value: alloy::sol_types::private::FixedBytes<32>,
            ) -> Self {
                Self(value)
            }
            /// Return the underlying value.
            #[inline]
            pub const fn into_underlying(
                self,
            ) -> alloy::sol_types::private::FixedBytes<32> {
                self.0
            }
            /// Return the single encoding of this value, delegating to the
            /// underlying type.
            #[inline]
            pub fn abi_encode(&self) -> alloy_sol_types::private::Vec<u8> {
                <Self as alloy_sol_types::SolType>::abi_encode(&self.0)
            }
            /// Return the packed encoding of this value, delegating to the
            /// underlying type.
            #[inline]
            pub fn abi_encode_packed(&self) -> alloy_sol_types::private::Vec<u8> {
                <Self as alloy_sol_types::SolType>::abi_encode_packed(&self.0)
            }
        }
        #[automatically_derived]
        impl From<alloy::sol_types::private::FixedBytes<32>> for Node {
            fn from(value: alloy::sol_types::private::FixedBytes<32>) -> Self {
                Self::from_underlying(value)
            }
        }
        #[automatically_derived]
        impl From<Node> for alloy::sol_types::private::FixedBytes<32> {
            fn from(value: Node) -> Self {
                value.into_underlying()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for Node {
            type RustType = alloy::sol_types::private::FixedBytes<32>;
            type Token<'a> = <alloy::sol_types::sol_data::FixedBytes<
                32,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = Self::NAME;
            const ENCODED_SIZE: Option<usize> = <alloy::sol_types::sol_data::FixedBytes<
                32,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: Option<usize> = <alloy::sol_types::sol_data::FixedBytes<
                32,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::SolType>::type_check(token)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::SolType>::detokenize(token)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for Node {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(rust)
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(rust, out)
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic(rust)
            }
        }
    };
    use alloy::contract as alloy_contract;
    /**Creates a new wrapper around an on-chain [`Tree`](self) contract instance.

See the [wrapper's documentation](`TreeInstance`) for more details.*/
    #[inline]
    pub const fn new<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(address: alloy_sol_types::private::Address, __provider: P) -> TreeInstance<P, N> {
        TreeInstance::<P, N>::new(address, __provider)
    }
    /**A [`Tree`](self) instance.

Contains type-safe methods for interacting with an on-chain instance of the
[`Tree`](self) contract located at a given `address`, using a given
provider `P`.

If the contract bytecode is available (see the [`sol!`](alloy_sol_types::sol!)
documentation on how to provide it), the `deploy` and `deploy_builder` methods can
be used to deploy a new instance of the contract.

See the [module-level documentation](self) for all the available methods.*/
    #[derive(Clone)]
    pub struct TreeInstance<P, N = alloy_contract::private::Ethereum> {
        address: alloy_sol_types::private::Address,
        provider: P,
        _network: ::core::marker::PhantomData<N>,
    }
    #[automatically_derived]
    impl<P, N> ::core::fmt::Debug for TreeInstance<P, N> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            f.debug_tuple("TreeInstance").field(&self.address).finish()
        }
    }
    /// Instantiation and getters/setters.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > TreeInstance<P, N> {
        /**Creates a new wrapper around an on-chain [`Tree`](self) contract instance.

See the [wrapper's documentation](`TreeInstance`) for more details.*/
        #[inline]
        pub const fn new(
            address: alloy_sol_types::private::Address,
            __provider: P,
        ) -> Self {
            Self {
                address,
                provider: __provider,
                _network: ::core::marker::PhantomData,
            }
        }
        /// Returns a reference to the address.
        #[inline]
        pub const fn address(&self) -> &alloy_sol_types::private::Address {
            &self.address
        }
        /// Sets the address.
        #[inline]
        pub fn set_address(&mut self, address: alloy_sol_types::private::Address) {
            self.address = address;
        }
        /// Sets the address and returns `self`.
        pub fn at(mut self, address: alloy_sol_types::private::Address) -> Self {
            self.set_address(address);
            self
        }
        /// Returns a reference to the provider.
        #[inline]
        pub const fn provider(&self) -> &P {
            &self.provider
        }
    }
    impl<P: ::core::clone::Clone, N> TreeInstance<&P, N> {
        /// Clones the provider and returns a new instance with the cloned provider.
        #[inline]
        pub fn with_cloned_provider(self) -> TreeInstance<P, N> {
            TreeInstance {
                address: self.address,
                provider: ::core::clone::Clone::clone(&self.provider),
                _network: ::core::marker::PhantomData,
            }
        }
    }
    /// Function calls.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > TreeInstance<P, N> {
        /// Creates a new call builder using this contract instance's provider and address.
        ///
        /// Note that the call can be any function call, not just those defined in this
        /// contract. Prefer using the other methods for building type-safe contract calls.
        pub fn call_builder<C: alloy_sol_types::SolCall>(
            &self,
            call: &C,
        ) -> alloy_contract::SolCallBuilder<&P, C, N> {
            alloy_contract::SolCallBuilder::new_sol(&self.provider, &self.address, call)
        }
    }
    /// Event filters.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > TreeInstance<P, N> {
        /// Creates a new event filter using this contract instance's provider and address.
        ///
        /// Note that the type can be any event, not just those defined in this contract.
        /// Prefer using the other methods for building type-safe event filters.
        pub fn event_filter<E: alloy_sol_types::SolEvent>(
            &self,
        ) -> alloy_contract::Event<&P, E, N> {
            alloy_contract::Event::new_sol(&self.provider, &self.address)
        }
    }
}
/**

Generated by the following Solidity interface...
```solidity
library Machine {
    type Hash is bytes32;
}

library Tree {
    type Node is bytes32;
}

interface DaveConsensus {
    struct LeafProof {
        bytes32 dataBlock;
        bytes32[] siblings;
    }
    struct MachineValidityProof {
        LeafProof iflagsYProof;
        LeafProof htifTohostProof;
        LeafProof txBufferProof;
    }

    error ApplicationForeclosed(address appContract);
    error ApplicationMismatch(address expected, address received);
    error ApplicationNotDeployed(address appContract);
    error ApplicationReverted(address appContract, bytes error);
    error CallerIsNotSentry(address caller);
    error CallerIsNotSentryManager(address caller);
    error CannotRotateNonSentry(address nonSentry);
    error ClaimStagingPeriodNotOverYet(uint256 numberOfBlocksAfterStaging, uint256 claimStagingPeriod);
    error DataBlockTooLarge(uint256 log2DataBlockSize, uint256 maxLog2DataBlockSize);
    error DriveSmallerThanData(uint256 driveSize, uint256 dataSize);
    error DriveSmallerThanDataBlock(uint256 log2DriveSize, uint256 log2DataBlockSize);
    error DriveTooLarge(uint256 log2DriveSize, uint256 maxLog2DriveSize);
    error DuplicatedSentryAddress(uint256 sentryId, address sentry);
    error IllformedApplicationReturnData(address appContract, bytes data);
    error IncorrectEpochNumber(uint256 received, uint256 actual);
    error InputBoxNotDeployed(address inputBox);
    error InputHashMismatch(bytes32 fromReceivedInput, bytes32 fromInputBox);
    error InvalidMachineMerkleProof();
    error InvalidNodeIndex(uint256 nodeIndex, uint256 height);
    error InvalidPostEpochMachineHtifTohostRegister();
    error InvalidPostEpochMachineIflagsYRegister();
    error InvalidSiblingsArrayLength();
    error SentryAlreadyClaimed(uint256 epochNumber, uint256 sentryId);
    error TournamentFailedNoWinner();
    error TournamentNotFinishedYet();
    error TournamentResultAlreadyStaged();
    error TournamentResultNotStaged();
    error UnexpectedFinalStackDepth(uint256 stackDepth);
    error ZeroSentryAddress();

    event ConsensusCreation(address inputBox, address appContract, address tournamentFactory);
    event EpochSealed(uint256 indexed epochNumber, uint256 inputIndexLowerBound, uint256 inputIndexUpperBound, Machine.Hash initialMachineStateHash, bytes32 outputsMerkleRoot, address tournament);
    event EpochStaged(uint256 indexed epochNumber, Machine.Hash stagedPostEpochMachineStateHash, bytes32 stagedPostEpochOutputsMerkleRoot);
    event SentryClaim(uint256 indexed epochNumber, uint256 indexed sentryId, address indexed sentry, Machine.Hash postEpochMachineStateHash);
    event SentryRotation(uint256 indexed sentryId, address indexed oldSentry, address indexed newSentry);

    constructor(address inputBox, address appContract, address tournamentFactory, Machine.Hash initialMachineStateHash, uint256 claimStagingPeriod, address sentryManager, address[] sentries);

    function acceptStagedTournamentResult(uint256 epochNumber) external;
    function canAcceptStagedTournamentResult() external view returns (bool isTournamentResultStaged, bool doAllSentriesAgreeWithStagedTournamentResult, bool isClaimStagingPeriodOver, uint256 epochNumber, Machine.Hash stagedPostEpochMachineStateHash, bytes32 stagedPostEpochOutputsMerkleRoot);
    function canStageTournamentResult() external view returns (bool isFinished, bool isTournamentFailed, bool isTournamentResultStaged, uint256 epochNumber, Tree.Node winnerCommitment, Machine.Hash winnerPostEpochMachineStateHash);
    function getApplicationContract() external view returns (address);
    function getClaimStagingPeriod() external view returns (uint256);
    function getCurrentSealedEpoch() external view returns (uint256 epochNumber, uint256 inputIndexLowerBound, uint256 inputIndexUpperBound, address tournament, bool isTournamentResultStaged, uint256 stagingBlockNumber, Machine.Hash stagedPostEpochMachineStateHash, bytes32 stagedPostEpochOutputsMerkleRoot);
    function getDeploymentBlockNumber() external view returns (uint256);
    function getInputBox() external view returns (address);
    function getLastFinalizedMachineMerkleRoot(address appContract) external view returns (bytes32);
    function getNumberOfSentries() external view returns (uint256);
    function getSentryById(uint256 sentryId) external view returns (address);
    function getSentryClaimCount(uint256 epochNumber, Machine.Hash postEpochMachineStateHash) external view returns (uint256);
    function getSentryId(address sentry) external view returns (uint256);
    function getSentryManager() external view returns (address);
    function getTournamentFactory() external view returns (address);
    function hasSentryClaimedInEpoch(uint256 epochNumber, uint256 sentryId) external view returns (bool);
    function isOutputsMerkleRootValid(address appContract, bytes32 outputsMerkleRoot) external view returns (bool);
    function provideMerkleRootOfInput(uint256 inputIndexWithinEpoch, bytes memory input) external view returns (bytes32);
    function rotateSentry(address currentSentry, address newSentry) external;
    function stageTournamentResult(uint256 epochNumber, MachineValidityProof memory proof) external;
    function submitSentryClaim(uint256 epochNumber, Machine.Hash postEpochMachineStateHash) external;
    function supportsInterface(bytes4 interfaceId) external view returns (bool);
    function version() external pure returns (uint64 major, uint64 minor, uint64 patch, string memory preRelease, string memory buildMetadata);
    function wasInputFinalized(address appContract, uint256 inputIndex, uint256) external view returns (bool);
}
```

...which was generated by the following JSON ABI:
```json
[
  {
    "type": "constructor",
    "inputs": [
      {
        "name": "inputBox",
        "type": "address",
        "internalType": "contract IInputBox"
      },
      {
        "name": "appContract",
        "type": "address",
        "internalType": "address"
      },
      {
        "name": "tournamentFactory",
        "type": "address",
        "internalType": "contract ITournamentFactory"
      },
      {
        "name": "initialMachineStateHash",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      },
      {
        "name": "claimStagingPeriod",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "sentryManager",
        "type": "address",
        "internalType": "address"
      },
      {
        "name": "sentries",
        "type": "address[]",
        "internalType": "address[]"
      }
    ],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "acceptStagedTournamentResult",
    "inputs": [
      {
        "name": "epochNumber",
        "type": "uint256",
        "internalType": "uint256"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "canAcceptStagedTournamentResult",
    "inputs": [],
    "outputs": [
      {
        "name": "isTournamentResultStaged",
        "type": "bool",
        "internalType": "bool"
      },
      {
        "name": "doAllSentriesAgreeWithStagedTournamentResult",
        "type": "bool",
        "internalType": "bool"
      },
      {
        "name": "isClaimStagingPeriodOver",
        "type": "bool",
        "internalType": "bool"
      },
      {
        "name": "epochNumber",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "stagedPostEpochMachineStateHash",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      },
      {
        "name": "stagedPostEpochOutputsMerkleRoot",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "canStageTournamentResult",
    "inputs": [],
    "outputs": [
      {
        "name": "isFinished",
        "type": "bool",
        "internalType": "bool"
      },
      {
        "name": "isTournamentFailed",
        "type": "bool",
        "internalType": "bool"
      },
      {
        "name": "isTournamentResultStaged",
        "type": "bool",
        "internalType": "bool"
      },
      {
        "name": "epochNumber",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "winnerCommitment",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "winnerPostEpochMachineStateHash",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "getApplicationContract",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "address",
        "internalType": "address"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "getClaimStagingPeriod",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "uint256",
        "internalType": "uint256"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "getCurrentSealedEpoch",
    "inputs": [],
    "outputs": [
      {
        "name": "epochNumber",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "inputIndexLowerBound",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "inputIndexUpperBound",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "tournament",
        "type": "address",
        "internalType": "contract ITournament"
      },
      {
        "name": "isTournamentResultStaged",
        "type": "bool",
        "internalType": "bool"
      },
      {
        "name": "stagingBlockNumber",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "stagedPostEpochMachineStateHash",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      },
      {
        "name": "stagedPostEpochOutputsMerkleRoot",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "getDeploymentBlockNumber",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "uint256",
        "internalType": "uint256"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "getInputBox",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "address",
        "internalType": "contract IInputBox"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "getLastFinalizedMachineMerkleRoot",
    "inputs": [
      {
        "name": "appContract",
        "type": "address",
        "internalType": "address"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "getNumberOfSentries",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "uint256",
        "internalType": "uint256"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "getSentryById",
    "inputs": [
      {
        "name": "sentryId",
        "type": "uint256",
        "internalType": "uint256"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "address",
        "internalType": "address"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "getSentryClaimCount",
    "inputs": [
      {
        "name": "epochNumber",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "postEpochMachineStateHash",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "uint256",
        "internalType": "uint256"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "getSentryId",
    "inputs": [
      {
        "name": "sentry",
        "type": "address",
        "internalType": "address"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "uint256",
        "internalType": "uint256"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "getSentryManager",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "address",
        "internalType": "address"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "getTournamentFactory",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "address",
        "internalType": "contract ITournamentFactory"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "hasSentryClaimedInEpoch",
    "inputs": [
      {
        "name": "epochNumber",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "sentryId",
        "type": "uint256",
        "internalType": "uint256"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "bool",
        "internalType": "bool"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "isOutputsMerkleRootValid",
    "inputs": [
      {
        "name": "appContract",
        "type": "address",
        "internalType": "address"
      },
      {
        "name": "outputsMerkleRoot",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "bool",
        "internalType": "bool"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "provideMerkleRootOfInput",
    "inputs": [
      {
        "name": "inputIndexWithinEpoch",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "input",
        "type": "bytes",
        "internalType": "bytes"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "rotateSentry",
    "inputs": [
      {
        "name": "currentSentry",
        "type": "address",
        "internalType": "address"
      },
      {
        "name": "newSentry",
        "type": "address",
        "internalType": "address"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "stageTournamentResult",
    "inputs": [
      {
        "name": "epochNumber",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "proof",
        "type": "tuple",
        "internalType": "struct MachineValidityProof",
        "components": [
          {
            "name": "iflagsYProof",
            "type": "tuple",
            "internalType": "struct LeafProof",
            "components": [
              {
                "name": "dataBlock",
                "type": "bytes32",
                "internalType": "bytes32"
              },
              {
                "name": "siblings",
                "type": "bytes32[]",
                "internalType": "bytes32[]"
              }
            ]
          },
          {
            "name": "htifTohostProof",
            "type": "tuple",
            "internalType": "struct LeafProof",
            "components": [
              {
                "name": "dataBlock",
                "type": "bytes32",
                "internalType": "bytes32"
              },
              {
                "name": "siblings",
                "type": "bytes32[]",
                "internalType": "bytes32[]"
              }
            ]
          },
          {
            "name": "txBufferProof",
            "type": "tuple",
            "internalType": "struct LeafProof",
            "components": [
              {
                "name": "dataBlock",
                "type": "bytes32",
                "internalType": "bytes32"
              },
              {
                "name": "siblings",
                "type": "bytes32[]",
                "internalType": "bytes32[]"
              }
            ]
          }
        ]
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "submitSentryClaim",
    "inputs": [
      {
        "name": "epochNumber",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "postEpochMachineStateHash",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "supportsInterface",
    "inputs": [
      {
        "name": "interfaceId",
        "type": "bytes4",
        "internalType": "bytes4"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "bool",
        "internalType": "bool"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "version",
    "inputs": [],
    "outputs": [
      {
        "name": "major",
        "type": "uint64",
        "internalType": "uint64"
      },
      {
        "name": "minor",
        "type": "uint64",
        "internalType": "uint64"
      },
      {
        "name": "patch",
        "type": "uint64",
        "internalType": "uint64"
      },
      {
        "name": "preRelease",
        "type": "string",
        "internalType": "string"
      },
      {
        "name": "buildMetadata",
        "type": "string",
        "internalType": "string"
      }
    ],
    "stateMutability": "pure"
  },
  {
    "type": "function",
    "name": "wasInputFinalized",
    "inputs": [
      {
        "name": "appContract",
        "type": "address",
        "internalType": "address"
      },
      {
        "name": "inputIndex",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "",
        "type": "uint256",
        "internalType": "uint256"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "bool",
        "internalType": "bool"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "event",
    "name": "ConsensusCreation",
    "inputs": [
      {
        "name": "inputBox",
        "type": "address",
        "indexed": false,
        "internalType": "contract IInputBox"
      },
      {
        "name": "appContract",
        "type": "address",
        "indexed": false,
        "internalType": "address"
      },
      {
        "name": "tournamentFactory",
        "type": "address",
        "indexed": false,
        "internalType": "contract ITournamentFactory"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "EpochSealed",
    "inputs": [
      {
        "name": "epochNumber",
        "type": "uint256",
        "indexed": true,
        "internalType": "uint256"
      },
      {
        "name": "inputIndexLowerBound",
        "type": "uint256",
        "indexed": false,
        "internalType": "uint256"
      },
      {
        "name": "inputIndexUpperBound",
        "type": "uint256",
        "indexed": false,
        "internalType": "uint256"
      },
      {
        "name": "initialMachineStateHash",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Machine.Hash"
      },
      {
        "name": "outputsMerkleRoot",
        "type": "bytes32",
        "indexed": false,
        "internalType": "bytes32"
      },
      {
        "name": "tournament",
        "type": "address",
        "indexed": false,
        "internalType": "contract ITournament"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "EpochStaged",
    "inputs": [
      {
        "name": "epochNumber",
        "type": "uint256",
        "indexed": true,
        "internalType": "uint256"
      },
      {
        "name": "stagedPostEpochMachineStateHash",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Machine.Hash"
      },
      {
        "name": "stagedPostEpochOutputsMerkleRoot",
        "type": "bytes32",
        "indexed": false,
        "internalType": "bytes32"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "SentryClaim",
    "inputs": [
      {
        "name": "epochNumber",
        "type": "uint256",
        "indexed": true,
        "internalType": "uint256"
      },
      {
        "name": "sentryId",
        "type": "uint256",
        "indexed": true,
        "internalType": "uint256"
      },
      {
        "name": "sentry",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      },
      {
        "name": "postEpochMachineStateHash",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Machine.Hash"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "SentryRotation",
    "inputs": [
      {
        "name": "sentryId",
        "type": "uint256",
        "indexed": true,
        "internalType": "uint256"
      },
      {
        "name": "oldSentry",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      },
      {
        "name": "newSentry",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      }
    ],
    "anonymous": false
  },
  {
    "type": "error",
    "name": "ApplicationForeclosed",
    "inputs": [
      {
        "name": "appContract",
        "type": "address",
        "internalType": "address"
      }
    ]
  },
  {
    "type": "error",
    "name": "ApplicationMismatch",
    "inputs": [
      {
        "name": "expected",
        "type": "address",
        "internalType": "address"
      },
      {
        "name": "received",
        "type": "address",
        "internalType": "address"
      }
    ]
  },
  {
    "type": "error",
    "name": "ApplicationNotDeployed",
    "inputs": [
      {
        "name": "appContract",
        "type": "address",
        "internalType": "address"
      }
    ]
  },
  {
    "type": "error",
    "name": "ApplicationReverted",
    "inputs": [
      {
        "name": "appContract",
        "type": "address",
        "internalType": "address"
      },
      {
        "name": "error",
        "type": "bytes",
        "internalType": "bytes"
      }
    ]
  },
  {
    "type": "error",
    "name": "CallerIsNotSentry",
    "inputs": [
      {
        "name": "caller",
        "type": "address",
        "internalType": "address"
      }
    ]
  },
  {
    "type": "error",
    "name": "CallerIsNotSentryManager",
    "inputs": [
      {
        "name": "caller",
        "type": "address",
        "internalType": "address"
      }
    ]
  },
  {
    "type": "error",
    "name": "CannotRotateNonSentry",
    "inputs": [
      {
        "name": "nonSentry",
        "type": "address",
        "internalType": "address"
      }
    ]
  },
  {
    "type": "error",
    "name": "ClaimStagingPeriodNotOverYet",
    "inputs": [
      {
        "name": "numberOfBlocksAfterStaging",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "claimStagingPeriod",
        "type": "uint256",
        "internalType": "uint256"
      }
    ]
  },
  {
    "type": "error",
    "name": "DataBlockTooLarge",
    "inputs": [
      {
        "name": "log2DataBlockSize",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "maxLog2DataBlockSize",
        "type": "uint256",
        "internalType": "uint256"
      }
    ]
  },
  {
    "type": "error",
    "name": "DriveSmallerThanData",
    "inputs": [
      {
        "name": "driveSize",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "dataSize",
        "type": "uint256",
        "internalType": "uint256"
      }
    ]
  },
  {
    "type": "error",
    "name": "DriveSmallerThanDataBlock",
    "inputs": [
      {
        "name": "log2DriveSize",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "log2DataBlockSize",
        "type": "uint256",
        "internalType": "uint256"
      }
    ]
  },
  {
    "type": "error",
    "name": "DriveTooLarge",
    "inputs": [
      {
        "name": "log2DriveSize",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "maxLog2DriveSize",
        "type": "uint256",
        "internalType": "uint256"
      }
    ]
  },
  {
    "type": "error",
    "name": "DuplicatedSentryAddress",
    "inputs": [
      {
        "name": "sentryId",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "sentry",
        "type": "address",
        "internalType": "address"
      }
    ]
  },
  {
    "type": "error",
    "name": "IllformedApplicationReturnData",
    "inputs": [
      {
        "name": "appContract",
        "type": "address",
        "internalType": "address"
      },
      {
        "name": "data",
        "type": "bytes",
        "internalType": "bytes"
      }
    ]
  },
  {
    "type": "error",
    "name": "IncorrectEpochNumber",
    "inputs": [
      {
        "name": "received",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "actual",
        "type": "uint256",
        "internalType": "uint256"
      }
    ]
  },
  {
    "type": "error",
    "name": "InputBoxNotDeployed",
    "inputs": [
      {
        "name": "inputBox",
        "type": "address",
        "internalType": "address"
      }
    ]
  },
  {
    "type": "error",
    "name": "InputHashMismatch",
    "inputs": [
      {
        "name": "fromReceivedInput",
        "type": "bytes32",
        "internalType": "bytes32"
      },
      {
        "name": "fromInputBox",
        "type": "bytes32",
        "internalType": "bytes32"
      }
    ]
  },
  {
    "type": "error",
    "name": "InvalidMachineMerkleProof",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidNodeIndex",
    "inputs": [
      {
        "name": "nodeIndex",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "height",
        "type": "uint256",
        "internalType": "uint256"
      }
    ]
  },
  {
    "type": "error",
    "name": "InvalidPostEpochMachineHtifTohostRegister",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidPostEpochMachineIflagsYRegister",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidSiblingsArrayLength",
    "inputs": []
  },
  {
    "type": "error",
    "name": "SentryAlreadyClaimed",
    "inputs": [
      {
        "name": "epochNumber",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "sentryId",
        "type": "uint256",
        "internalType": "uint256"
      }
    ]
  },
  {
    "type": "error",
    "name": "TournamentFailedNoWinner",
    "inputs": []
  },
  {
    "type": "error",
    "name": "TournamentNotFinishedYet",
    "inputs": []
  },
  {
    "type": "error",
    "name": "TournamentResultAlreadyStaged",
    "inputs": []
  },
  {
    "type": "error",
    "name": "TournamentResultNotStaged",
    "inputs": []
  },
  {
    "type": "error",
    "name": "UnexpectedFinalStackDepth",
    "inputs": [
      {
        "name": "stackDepth",
        "type": "uint256",
        "internalType": "uint256"
      }
    ]
  },
  {
    "type": "error",
    "name": "ZeroSentryAddress",
    "inputs": []
  }
]
```*/
#[allow(
    non_camel_case_types,
    non_snake_case,
    clippy::pub_underscore_fields,
    clippy::style,
    clippy::empty_structs_with_brackets
)]
pub mod DaveConsensus {
    use super::*;
    use alloy::sol_types as alloy_sol_types;
    /// The creation / init bytecode of the contract.
    ///
    /// ```text
    ///0x61016080604052346103bb57612038803803809161001d828561043f565b8339810160e0828203126103bb5781516001600160a01b038116928382036103bb5761004b60208201610462565b9360408201519160018060a01b038316938484036103bb5760608201519360808301519161007b60a08501610462565b60c085015190946001600160401b0382116103bb57019780601f8a0112156103bb578851986001600160401b038a1161042b578960051b906040519a6100c4602084018d61043f565b8b526020808c01928201019283116103bb57602001905b8282106104135750505043610100526080528760a05260c05260e052610120525f5b84518110156101b257600581901b8501602001516001600160a01b03169081156101a357815f52600960205260405f20548061018c575061014051915f1983146101785760018093018061014052815f5260096020528060405f20555f52600a60205260405f2090838060a01b0319825416179055016100fd565b634e487b7160e01b5f52601160045260245ffd5b9050633c15c06360e01b5f5260045260245260445ffd5b63394935b560e01b5f5260045ffd5b50604080519182526001600160a01b038616602083015281018390527faf68463e16cb5595a44214bea8d366ecf7cd3410269c50f92c104b50a7829daa90606090a160805160a0516040516361a93c8760e01b81526001600160a01b0391821660048201529160209183916024918391165afa9081156103c7575f916103e1575b5063010000008110156103d25760205f91935b84600255604460405180948193630b64d79b60e01b83528760048401523060248401525af19081156103c7575f91610381575b5f7fa91d0b68c00a132585cc08007b46ff5f0abc622f5286b5701149b33784764ced60a0868686600180851b03169081600180861b0319600354161760035560405192868452602084015260408301528460608301526080820152a2604051611bc190816104778239608051818181610a7301528181610f2d0152611106015260a0518181816101dd01528181610441015281816104d401528181610750015281816109dc015281816110cd01526111d2015260c0518181816108a60152610b15015260e0518181816106d3015281816107190152610c76015261010051816106430152610120518181816104a10152610e6701526101405181818161013901526113660152f35b90506020813d6020116103bf575b8161039c6020938361043f565b810103126103bb57516001600160a01b03811681036103bb575f610279565b5f80fd5b3d915061038f565b6040513d5f823e3d90fd5b505f6020630100000093610246565b90506020813d60201161040b575b816103fc6020938361043f565b810103126103bb575183610233565b3d91506103ef565b6020809161042084610462565b8152019101906100db565b634e487b7160e01b5f52604160045260245ffd5b601f909101601f19168101906001600160401b0382119082101761042b57604052565b51906001600160a01b03821682036103bb5756fe60808060405260033611610011575f80fd5b5f3560e01c908162aace9a14610f1b5750806301ffc9a714610e965780630c2f5d7c14610e525780631239acd914610dd45780632b73ad3114610da757806347d309f714610d7857806350c8378d14610d4657806354fd4d5014610cc8578063592b96c4146109c65780635ac9cfbf1461099d5780635c2694fd1461093e5780637a96f480146108d5578063813a1aaf146108915780638bb6ae16146108595780639dab5b261461073c578063a04c656414610702578063ab36a12e14610666578063b3a1acd81461062c578063b55832c6146105df578063bf4e523014610470578063c050be001461042c578063c1dd774d1461019f578063e5cc8664146101605763f2f0143d14610122575f80fd5b3461015c575f36600319011261015c5760206040517f00000000000000000000000000000000000000000000000000000000000000008152f35b5f80fd5b3461015c57604036600319011261015c5761018161017c610f5c565b6111c4565b6024355f526007602052602060ff60405f2054166040519015158152f35b3461015c57604036600319011261015c5760043560243567ffffffffffffffff811161015c5780600401906060600319823603011261015c576102017f0000000000000000000000000000000000000000000000000000000000000000611234565b61020f5f5484818114610ffe565b60035460ff8160a01c1661041d5761022f6001600160a01b0382166113d4565b939291905061040e57156103ff5761025260188361024d8780611a35565b611a4a565b607881901b6001600160f81b031916606882901b60ff60f01b1617605882901b60ff60e81b1617604882901b60ff60e01b1617603882901b60ff60d81b1617602882901b60ff60d01b1617601882901b60ff60c81b161760089190911b60ff60c01b161760c01c156103f0576102d160198361024d6024870188611a35565b60b881901b6001600160f81b03191660a882901b60ff60f01b1617609882901b60ff60e81b1617608882901b60ff60e01b1617607882901b60ff60d81b1617606882901b60ff60d01b1617605882901b60ff60c81b161760489190911b60ff60c01b161760f881901c60021490816103de575b816103cc575b50156103bd576103906103847f13bd4fdfe8d8a96c44e1f8c899cde8f2ae549c60b4768631f1a88541f85bec629560446040960190611a35565b83630304000091611a4a565b436004556005839055600681905560ff60a01b19909116600160a01b1760035582519182526020820152a2005b634482d99760e11b5f5260045ffd5b60e01c61ffff1660011490508661034a565b9050600160ff8260f01c161490610344565b637ee96bc560e01b5f5260045ffd5b630ee145cb60e31b5f5260045ffd5b6316608bdf60e31b5f5260045ffd5b63d9c4bfb960e01b5f5260045ffd5b3461015c575f36600319011261015c576040517f00000000000000000000000000000000000000000000000000000000000000006001600160a01b03168152602090f35b3461015c57604036600319011261015c57610489610f5c565b6024356001600160a01b038116919082900361015c577f00000000000000000000000000000000000000000000000000000000000000006001600160a01b031633036105cc576104f87f0000000000000000000000000000000000000000000000000000000000000000611234565b6001600160a01b03165f8181526009602052604090205480156105b95782156105aa57825f52600960205260405f2054806105935750815f5260096020525f6040812055825f5260096020528060405f2055805f52600a60205260405f20836bffffffffffffffffffffffff60a01b8254161790557f1c5771374c7e30d72546ebada2373852b83c92f2e40da2e8987f059fa732682d5f80a4005b8390633c15c06360e01b5f5260045260245260445ffd5b63394935b560e01b5f5260045ffd5b5063704f598b60e01b5f5260045260245ffd5b637e5cc62f60e01b5f523360045260245ffd5b3461015c57604036600319011261015c576004355f52600b602052602061062260243560405f2060019160ff918160081c5f52602052161b60405f205416151590565b6040519015158152f35b3461015c575f36600319011261015c5760206040517f00000000000000000000000000000000000000000000000000000000000000008152f35b3461015c575f36600319011261015c5760c05f5f5f5f915f549060ff60035460a01c1694856106b7575b604051951515865215156020860152151560408501526060840152608083015260a0820152f35b50509150506106c4611364565b906106d16004544361101c565b7f00000000000000000000000000000000000000000000000000000000000000001115906005549160065493610690565b3461015c575f36600319011261015c5760206040517f00000000000000000000000000000000000000000000000000000000000000008152f35b3461015c5761074a36610f72565b906107747f0000000000000000000000000000000000000000000000000000000000000000611234565b335f52600960205260405f2054908115610846576107965f5482818114610ffe565b805f52600b60205260405f206107c3838260019160ff918160081c5f52602052161b60405f205416151590565b610830578260081c5f5260205260405f20600160ff84161b8154179055805f52600c60205260405f20835f5260205260405f20610800815461103d565b90556040519283527f0a242da6706fab1ed52cfaf047d4939b8c7acac1fe8ff75d911758adf345bdda60203394a4005b50638e2b82c960e01b5f5260045260245260445ffd5b6335c45b5960e11b5f523360045260245ffd5b3461015c57602036600319011261015c576001600160a01b0361087a610f5c565b165f526009602052602060405f2054604051908152f35b3461015c575f36600319011261015c576040517f00000000000000000000000000000000000000000000000000000000000000006001600160a01b03168152602090f35b3461015c57604036600319011261015c5760243567ffffffffffffffff811161015c573660238201121561015c5780600401359067ffffffffffffffff821161015c57366024838301011161015c576020916024610936920160043561108e565b604051908152f35b3461015c575f36600319011261015c575f5460035460c09160ff9161096b6001600160a01b0382166113d4565b9492959160409491945196151587521515602087015260a01c16151560408501526060840152608083015260a0820152f35b3461015c57602036600319011261015c576109b961017c610f5c565b6020600854604051908152f35b3461015c57602036600319011261015c576004357f0000000000000000000000000000000000000000000000000000000000000000610a0481611234565b610a135f548381809514610ffe565b60ff60035460a01c1615610cb957610a29611364565b15610c68575b60055490610a3f6006549361103d565b5f5560025460018190556040516361a93c8760e01b81526001600160a01b03928316600482015291602090839060249082907f0000000000000000000000000000000000000000000000000000000000000000165afa918215610c1b575f92610c32575b50610ab181610ac39361101c565b6301000000811015610c26579061104b565b6002555f828152600760209081526040808320805460ff1916600117905560088490556003805460ff60a01b1916905551630b64d79b60e01b81526004810184905230602482015291829060449082907f00000000000000000000000000000000000000000000000000000000000000006001600160a01b03165af1908115610c1b575f91610bb9575b507fa91d0b68c00a132585cc08007b46ff5f0abc622f5286b5701149b33784764ced9160a091600180841b0316806bffffffffffffffffffffffff841b60035416176003555f5494600154926002546040519485526020850152604084015260608301526080820152a2005b90506020813d602011610c13575b81610bd460209383610fac565b8101031261015c57516001600160a01b038116810361015c577fa91d0b68c00a132585cc08007b46ff5f0abc622f5286b5701149b33784764ced610b4d565b3d9150610bc7565b6040513d5f823e3d90fd5b5063010000009061104b565b91506020823d602011610c60575b81610c4d60209383610fac565b8101031261015c57905190610ab1610aa3565b3d9150610c40565b610c746004544361101c565b7f000000000000000000000000000000000000000000000000000000000000000090818110610ca4575050610a2f565b6336650f6560e21b5f5260045260245260445ffd5b634824a84d60e11b5f5260045ffd5b3461015c575f36600319011261015c575f6040610d428151610cea8382610fac565b60068152653132ba30971960d11b6020820152610d34835191610d0e602084610fac565b85835284519586956003875281602088015286015260a0606086015260a0850190610f88565b908382036080850152610f88565b0390f35b3461015c57602036600319011261015c576004355f52600a602052602060018060a01b0360405f205416604051908152f35b3461015c57610d8636610f72565b905f52600c60205260405f20905f52602052602060405f2054604051908152f35b3461015c57606036600319011261015c57610dc361017c610f5c565b602060015460243510604051908152f35b3461015c575f36600319011261015c576101005f5f5f905f54926001546002546003549060ff8260a01c169283610e3e575b6040805198895260208901919091528701526001600160a01b031660608601521515608085015260a084015260c083015260e0820152f35b600454600554600654985096509450610e06565b3461015c575f36600319011261015c576040517f00000000000000000000000000000000000000000000000000000000000000006001600160a01b03168152602090f35b3461015c57602036600319011261015c5760043563ffffffff60e01b811680910361015c5760209063da3d39f760e01b8114908115610f0b575b8115610efa575b8115610ee9575b506040519015158152f35b6301ffc9a760e01b14905082610ede565b634a3b727560e11b81149150610ed7565b62f52de960e71b81149150610ed0565b3461015c575f36600319011261015c577f00000000000000000000000000000000000000000000000000000000000000006001600160a01b03168152602090f35b600435906001600160a01b038216820361015c57565b604090600319011261015c576004359060243590565b805180835260209291819084018484015e5f828201840152601f01601f1916010190565b90601f8019910116810190811067ffffffffffffffff821117610fce57604052565b634e487b7160e01b5f52604160045260245ffd5b67ffffffffffffffff8111610fce57601f01601f191660200190565b15611007575050565b6304c9aca960e11b5f5260045260245260445ffd5b9190820391821161102957565b634e487b7160e01b5f52601160045260245ffd5b5f1981146110295760010190565b9190820180921161102957565b92919261106482610fe2565b916110726040519384610fac565b82948184528183011161015c578281602093845f960137010152565b61109a9060015461104b565b6002548110156111bd576110af368484611058565b602081519101206040519163677087c960e01b835260018060a01b037f0000000000000000000000000000000000000000000000000000000000000000166004840152602483015260208260448160018060a01b037f0000000000000000000000000000000000000000000000000000000000000000165afa918215610c1b575f92611189575b50818103611174575050906111636111689261115183611528565b600581111561116b57925b3691611058565b6115d5565b90565b5060059261115c565b6352faaeb760e11b5f5260045260245260445ffd5b9091506020813d6020116111b5575b816111a560209383610fac565b8101031261015c5751905f611136565b3d9150611198565b5050505f90565b6001600160a01b03908116907f0000000000000000000000000000000000000000000000000000000000000000168181036111fd575050565b631ef7e77760e11b5f5260045260245260445ffd5b6001600160a01b03909116815260406020820181905261116892910190610f88565b90813b15611343575f8060405160208101906383e4fbcd60e01b82526004815261125f602482610fac565b5190855afa3d1561133b573d9061127582610fe2565b916112836040519384610fac565b82523d5f602084013e5b1561131d5760208151036112ff57805160208281019183018390031261015c5751600181036112d35762fc4f0d60e11b5f9081526001600160a01b038516600452602490fd5b929091926112df575050565b6112fb6040519283926322350f7b60e21b845260048401611212565b0390fd5b6040516322350f7b60e21b81529081906112fb908560048401611212565b60405163ea9699e760e01b81529081906112fb908560048401611212565b60609061128d565b50634a8e84b360e01b5f9081526001600160a01b0391909116600452602490fd5b7f00000000000000000000000000000000000000000000000000000000000000008015159081611392575090565b90505f545f52600c60205260405f206005545f5260205260405f20541490565b5190811515820361015c57565b519067ffffffffffffffff8216820361015c57565b60405163016277bb60e21b81529061010090829060049082906001600160a01b03165afa908115610c1b575f91611467575b50805160078110156114535760020361142c57608060608201519101516001925f929190565b51600781101561145357600303611449576001906001905f905f90565b5f905f905f905f90565b634e487b7160e01b5f52602160045260245ffd5b9050610100813d8211611520575b816114836101009383610fac565b8101031261015c5760405190610100820182811067ffffffffffffffff821117610fce576040528051600781101561015c576115159160e09184526114ca602082016113b2565b60208501526114db604082016113b2565b6040850152606081015160608501526080810151608085015260a081015160a085015261150a60c082016113bf565b60c0850152016113bf565b60e08201525f611406565b3d9150611475565b8061153257505f90565b5f19810190811161102957611546906118db565b6101000361010081116110295790565b67ffffffffffffffff8111610fce5760051b60200190565b9061157882611556565b6115856040519182610fac565b8281528092611596601f1991611556565b0190602036910137565b8051156115ad5760200190565b634e487b7160e01b5f52603260045260245ffd5b80518210156115ad5760209160051b010190565b604082116118c35780516001831b8082116118ae57505081600511611896576004198201828111611029576001811b916003198401806001116110295761161b9061156e565b936116266020610fe2565b926116346040519485610fac565b602084526116426020610fe2565b602085019490601f190136863751602094859182919080831161185057509050205b8061166e886115a0565b526001905b8282111561182f575050825115611821575060021901806002116110295761169d9094939461156e565b935f93845b8281106116d6575050505050600181036116c457506116c0906115a0565b5190565b635f7d031160e01b5f5260045260245ffd5b83518160051b105f146117e7578060051b90808204861481151715611029578582019182811161102957868091611729948851809111155f146117945750870101205b611723888a6115c1565b5261103d565b91611734839661103d565b955b60018116156117465750916116a2565b955f198101908082116110295761175d828a6115c1565b5160011982019182116110295761178361178a9161177b848d6115c1565b516002611b64565b918a6115c1565b529560011c611736565b908261179f81610fe2565b926117ad6040519485610fac565b818452601f196117bc83610fe2565b0136838601378083106117d4575b5050500120611719565b829003918a01018383015e5f82816117ca565b916117346118186117f785611a13565b9461180286866115c1565b5161180d8a8c6115c1565b526001861b9061104b565b80941c9661103d565b93505050506116c0916115c1565b61183e8161184a926002611b64565b9182611723828b6115c1565b90611673565b61185983610fe2565b916118676040519384610fac565b838352601f1961187685610fe2565b0136858501378161188b575b50500120611664565b8383015e5f80611882565b50634315bd0960e11b5f52600452600560245260445ffd5b63115058cb60e21b5f5260045260245260445ffd5b50630d20732560e11b5f52600452604060245260445ffd5b905f918015611a0b576fffffffffffffffffffffffffffffffff198116156119f6575b6001600160c01b03198116156119e1575b6001600160e01b03198116156119cc575b6001600160f01b03198116156119b7575b6001600160f81b03198116156119a2575b600f60fc1b81161561198d575b600360fe1b811615611978575b600160ff1b161561196957565b90600181018091116110295790565b9160028101809111611029579160021b61195c565b9160048101809111611029579160041b61194f565b9160088101809111611029579160081b611942565b9160108101809111611029579160101b611931565b9160208101809111611029579160201b611920565b9160408101809111611029579160401b61190f565b9160808101809111611029579160801b6118fe565b506101009150565b80611a1f575061010090565b5f198101818111611029576115469119166118db565b903590603e198136030182121561015c570190565b909291926020820192603b611a5f8585611b2e565b905003611b1f57611a7967ffffffffffffffff9484611b2e565b949095169235604051602081019082825260208152611a99604082610fac565b5190209284861c611b08575f935b86851015611ae9578460051b88013590600187871c16155f14611ad8575f52602052600160405f205b940193611aa7565b905f52602052600160405f20611ad0565b945092509350935003611af95790565b6343adccd160e01b5f5260045ffd5b858563697b8b7960e01b5f5260045260245260445ffd5b637f69a66960e01b5f5260045ffd5b903590601e198136030182121561015c570180359067ffffffffffffffff821161015c57602001918160051b3603831361015c57565b600214611b7f57634e487b7160e01b5f52605160045260245ffd5b5f5260205260405f209056fea2646970667358221220141ef1d1240b2877b3925083667932f1cce7d418d404063b610c2eb32a44581464736f6c63430008260033
    /// ```
    #[rustfmt::skip]
    #[allow(clippy::all)]
    pub static BYTECODE: alloy_sol_types::private::Bytes = alloy_sol_types::private::Bytes::from_static(
        b"a\x01`\x80`@R4a\x03\xBBWa 8\x808\x03\x80\x91a\0\x1D\x82\x85a\x04?V[\x839\x81\x01`\xE0\x82\x82\x03\x12a\x03\xBBW\x81Q`\x01`\x01`\xA0\x1B\x03\x81\x16\x92\x83\x82\x03a\x03\xBBWa\0K` \x82\x01a\x04bV[\x93`@\x82\x01Q\x91`\x01\x80`\xA0\x1B\x03\x83\x16\x93\x84\x84\x03a\x03\xBBW``\x82\x01Q\x93`\x80\x83\x01Q\x91a\0{`\xA0\x85\x01a\x04bV[`\xC0\x85\x01Q\x90\x94`\x01`\x01`@\x1B\x03\x82\x11a\x03\xBBW\x01\x97\x80`\x1F\x8A\x01\x12\x15a\x03\xBBW\x88Q\x98`\x01`\x01`@\x1B\x03\x8A\x11a\x04+W\x89`\x05\x1B\x90`@Q\x9Aa\0\xC4` \x84\x01\x8Da\x04?V[\x8BR` \x80\x8C\x01\x92\x82\x01\x01\x92\x83\x11a\x03\xBBW` \x01\x90[\x82\x82\x10a\x04\x13WPPPCa\x01\0R`\x80R\x87`\xA0R`\xC0R`\xE0Ra\x01 R_[\x84Q\x81\x10\x15a\x01\xB2W`\x05\x81\x90\x1B\x85\x01` \x01Q`\x01`\x01`\xA0\x1B\x03\x16\x90\x81\x15a\x01\xA3W\x81_R`\t` R`@_ T\x80a\x01\x8CWPa\x01@Q\x91_\x19\x83\x14a\x01xW`\x01\x80\x93\x01\x80a\x01@R\x81_R`\t` R\x80`@_ U_R`\n` R`@_ \x90\x83\x80`\xA0\x1B\x03\x19\x82T\x16\x17\x90U\x01a\0\xFDV[cNH{q`\xE0\x1B_R`\x11`\x04R`$_\xFD[\x90Pc<\x15\xC0c`\xE0\x1B_R`\x04R`$R`D_\xFD[c9I5\xB5`\xE0\x1B_R`\x04_\xFD[P`@\x80Q\x91\x82R`\x01`\x01`\xA0\x1B\x03\x86\x16` \x83\x01R\x81\x01\x83\x90R\x7F\xAFhF>\x16\xCBU\x95\xA4B\x14\xBE\xA8\xD3f\xEC\xF7\xCD4\x10&\x9CP\xF9,\x10KP\xA7\x82\x9D\xAA\x90``\x90\xA1`\x80Q`\xA0Q`@Qca\xA9<\x87`\xE0\x1B\x81R`\x01`\x01`\xA0\x1B\x03\x91\x82\x16`\x04\x82\x01R\x91` \x91\x83\x91`$\x91\x83\x91\x16Z\xFA\x90\x81\x15a\x03\xC7W_\x91a\x03\xE1W[Pc\x01\0\0\0\x81\x10\x15a\x03\xD2W` _\x91\x93[\x84`\x02U`D`@Q\x80\x94\x81\x93c\x0Bd\xD7\x9B`\xE0\x1B\x83R\x87`\x04\x84\x01R0`$\x84\x01RZ\xF1\x90\x81\x15a\x03\xC7W_\x91a\x03\x81W[_\x7F\xA9\x1D\x0Bh\xC0\n\x13%\x85\xCC\x08\0{F\xFF_\n\xBCb/R\x86\xB5p\x11I\xB37\x84vL\xED`\xA0\x86\x86\x86`\x01\x80\x85\x1B\x03\x16\x90\x81`\x01\x80\x86\x1B\x03\x19`\x03T\x16\x17`\x03U`@Q\x92\x86\x84R` \x84\x01R`@\x83\x01R\x84``\x83\x01R`\x80\x82\x01R\xA2`@Qa\x1B\xC1\x90\x81a\x04w\x829`\x80Q\x81\x81\x81a\ns\x01R\x81\x81a\x0F-\x01Ra\x11\x06\x01R`\xA0Q\x81\x81\x81a\x01\xDD\x01R\x81\x81a\x04A\x01R\x81\x81a\x04\xD4\x01R\x81\x81a\x07P\x01R\x81\x81a\t\xDC\x01R\x81\x81a\x10\xCD\x01Ra\x11\xD2\x01R`\xC0Q\x81\x81\x81a\x08\xA6\x01Ra\x0B\x15\x01R`\xE0Q\x81\x81\x81a\x06\xD3\x01R\x81\x81a\x07\x19\x01Ra\x0Cv\x01Ra\x01\0Q\x81a\x06C\x01Ra\x01 Q\x81\x81\x81a\x04\xA1\x01Ra\x0Eg\x01Ra\x01@Q\x81\x81\x81a\x019\x01Ra\x13f\x01R\xF3[\x90P` \x81=` \x11a\x03\xBFW[\x81a\x03\x9C` \x93\x83a\x04?V[\x81\x01\x03\x12a\x03\xBBWQ`\x01`\x01`\xA0\x1B\x03\x81\x16\x81\x03a\x03\xBBW_a\x02yV[_\x80\xFD[=\x91Pa\x03\x8FV[`@Q=_\x82>=\x90\xFD[P_` c\x01\0\0\0\x93a\x02FV[\x90P` \x81=` \x11a\x04\x0BW[\x81a\x03\xFC` \x93\x83a\x04?V[\x81\x01\x03\x12a\x03\xBBWQ\x83a\x023V[=\x91Pa\x03\xEFV[` \x80\x91a\x04 \x84a\x04bV[\x81R\x01\x91\x01\x90a\0\xDBV[cNH{q`\xE0\x1B_R`A`\x04R`$_\xFD[`\x1F\x90\x91\x01`\x1F\x19\x16\x81\x01\x90`\x01`\x01`@\x1B\x03\x82\x11\x90\x82\x10\x17a\x04+W`@RV[Q\x90`\x01`\x01`\xA0\x1B\x03\x82\x16\x82\x03a\x03\xBBWV\xFE`\x80\x80`@R`\x036\x11a\0\x11W_\x80\xFD[_5`\xE0\x1C\x90\x81b\xAA\xCE\x9A\x14a\x0F\x1BWP\x80c\x01\xFF\xC9\xA7\x14a\x0E\x96W\x80c\x0C/]|\x14a\x0ERW\x80c\x129\xAC\xD9\x14a\r\xD4W\x80c+s\xAD1\x14a\r\xA7W\x80cG\xD3\t\xF7\x14a\rxW\x80cP\xC87\x8D\x14a\rFW\x80cT\xFDMP\x14a\x0C\xC8W\x80cY+\x96\xC4\x14a\t\xC6W\x80cZ\xC9\xCF\xBF\x14a\t\x9DW\x80c\\&\x94\xFD\x14a\t>W\x80cz\x96\xF4\x80\x14a\x08\xD5W\x80c\x81:\x1A\xAF\x14a\x08\x91W\x80c\x8B\xB6\xAE\x16\x14a\x08YW\x80c\x9D\xAB[&\x14a\x07<W\x80c\xA0Led\x14a\x07\x02W\x80c\xAB6\xA1.\x14a\x06fW\x80c\xB3\xA1\xAC\xD8\x14a\x06,W\x80c\xB5X2\xC6\x14a\x05\xDFW\x80c\xBFNR0\x14a\x04pW\x80c\xC0P\xBE\0\x14a\x04,W\x80c\xC1\xDDwM\x14a\x01\x9FW\x80c\xE5\xCC\x86d\x14a\x01`Wc\xF2\xF0\x14=\x14a\x01\"W_\x80\xFD[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W` `@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R\xF3[_\x80\xFD[4a\x01\\W`@6`\x03\x19\x01\x12a\x01\\Wa\x01\x81a\x01|a\x0F\\V[a\x11\xC4V[`$5_R`\x07` R` `\xFF`@_ T\x16`@Q\x90\x15\x15\x81R\xF3[4a\x01\\W`@6`\x03\x19\x01\x12a\x01\\W`\x045`$5g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01\\W\x80`\x04\x01\x90```\x03\x19\x826\x03\x01\x12a\x01\\Wa\x02\x01\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x124V[a\x02\x0F_T\x84\x81\x81\x14a\x0F\xFEV[`\x03T`\xFF\x81`\xA0\x1C\x16a\x04\x1DWa\x02/`\x01`\x01`\xA0\x1B\x03\x82\x16a\x13\xD4V[\x93\x92\x91\x90Pa\x04\x0EW\x15a\x03\xFFWa\x02R`\x18\x83a\x02M\x87\x80a\x1A5V[a\x1AJV[`x\x81\x90\x1B`\x01`\x01`\xF8\x1B\x03\x19\x16`h\x82\x90\x1B`\xFF`\xF0\x1B\x16\x17`X\x82\x90\x1B`\xFF`\xE8\x1B\x16\x17`H\x82\x90\x1B`\xFF`\xE0\x1B\x16\x17`8\x82\x90\x1B`\xFF`\xD8\x1B\x16\x17`(\x82\x90\x1B`\xFF`\xD0\x1B\x16\x17`\x18\x82\x90\x1B`\xFF`\xC8\x1B\x16\x17`\x08\x91\x90\x91\x1B`\xFF`\xC0\x1B\x16\x17`\xC0\x1C\x15a\x03\xF0Wa\x02\xD1`\x19\x83a\x02M`$\x87\x01\x88a\x1A5V[`\xB8\x81\x90\x1B`\x01`\x01`\xF8\x1B\x03\x19\x16`\xA8\x82\x90\x1B`\xFF`\xF0\x1B\x16\x17`\x98\x82\x90\x1B`\xFF`\xE8\x1B\x16\x17`\x88\x82\x90\x1B`\xFF`\xE0\x1B\x16\x17`x\x82\x90\x1B`\xFF`\xD8\x1B\x16\x17`h\x82\x90\x1B`\xFF`\xD0\x1B\x16\x17`X\x82\x90\x1B`\xFF`\xC8\x1B\x16\x17`H\x91\x90\x91\x1B`\xFF`\xC0\x1B\x16\x17`\xF8\x81\x90\x1C`\x02\x14\x90\x81a\x03\xDEW[\x81a\x03\xCCW[P\x15a\x03\xBDWa\x03\x90a\x03\x84\x7F\x13\xBDO\xDF\xE8\xD8\xA9lD\xE1\xF8\xC8\x99\xCD\xE8\xF2\xAET\x9C`\xB4v\x861\xF1\xA8\x85A\xF8[\xECb\x95`D`@\x96\x01\x90a\x1A5V[\x83c\x03\x04\0\0\x91a\x1AJV[C`\x04U`\x05\x83\x90U`\x06\x81\x90U`\xFF`\xA0\x1B\x19\x90\x91\x16`\x01`\xA0\x1B\x17`\x03U\x82Q\x91\x82R` \x82\x01R\xA2\0[cD\x82\xD9\x97`\xE1\x1B_R`\x04_\xFD[`\xE0\x1Ca\xFF\xFF\x16`\x01\x14\x90P\x86a\x03JV[\x90P`\x01`\xFF\x82`\xF0\x1C\x16\x14\x90a\x03DV[c~\xE9k\xC5`\xE0\x1B_R`\x04_\xFD[c\x0E\xE1E\xCB`\xE3\x1B_R`\x04_\xFD[c\x16`\x8B\xDF`\xE3\x1B_R`\x04_\xFD[c\xD9\xC4\xBF\xB9`\xE0\x1B_R`\x04_\xFD[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W`@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x01`\x01`\xA0\x1B\x03\x16\x81R` \x90\xF3[4a\x01\\W`@6`\x03\x19\x01\x12a\x01\\Wa\x04\x89a\x0F\\V[`$5`\x01`\x01`\xA0\x1B\x03\x81\x16\x91\x90\x82\x90\x03a\x01\\W\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x01`\x01`\xA0\x1B\x03\x163\x03a\x05\xCCWa\x04\xF8\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x124V[`\x01`\x01`\xA0\x1B\x03\x16_\x81\x81R`\t` R`@\x90 T\x80\x15a\x05\xB9W\x82\x15a\x05\xAAW\x82_R`\t` R`@_ T\x80a\x05\x93WP\x81_R`\t` R_`@\x81 U\x82_R`\t` R\x80`@_ U\x80_R`\n` R`@_ \x83k\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x1B\x82T\x16\x17\x90U\x7F\x1CWq7L~0\xD7%F\xEB\xAD\xA278R\xB8<\x92\xF2\xE4\r\xA2\xE8\x98\x7F\x05\x9F\xA72h-_\x80\xA4\0[\x83\x90c<\x15\xC0c`\xE0\x1B_R`\x04R`$R`D_\xFD[c9I5\xB5`\xE0\x1B_R`\x04_\xFD[PcpOY\x8B`\xE0\x1B_R`\x04R`$_\xFD[c~\\\xC6/`\xE0\x1B_R3`\x04R`$_\xFD[4a\x01\\W`@6`\x03\x19\x01\x12a\x01\\W`\x045_R`\x0B` R` a\x06\"`$5`@_ `\x01\x91`\xFF\x91\x81`\x08\x1C_R` R\x16\x1B`@_ T\x16\x15\x15\x90V[`@Q\x90\x15\x15\x81R\xF3[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W` `@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R\xF3[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W`\xC0____\x91_T\x90`\xFF`\x03T`\xA0\x1C\x16\x94\x85a\x06\xB7W[`@Q\x95\x15\x15\x86R\x15\x15` \x86\x01R\x15\x15`@\x85\x01R``\x84\x01R`\x80\x83\x01R`\xA0\x82\x01R\xF3[PP\x91PPa\x06\xC4a\x13dV[\x90a\x06\xD1`\x04TCa\x10\x1CV[\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x11\x15\x90`\x05T\x91`\x06T\x93a\x06\x90V[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W` `@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R\xF3[4a\x01\\Wa\x07J6a\x0FrV[\x90a\x07t\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x124V[3_R`\t` R`@_ T\x90\x81\x15a\x08FWa\x07\x96_T\x82\x81\x81\x14a\x0F\xFEV[\x80_R`\x0B` R`@_ a\x07\xC3\x83\x82`\x01\x91`\xFF\x91\x81`\x08\x1C_R` R\x16\x1B`@_ T\x16\x15\x15\x90V[a\x080W\x82`\x08\x1C_R` R`@_ `\x01`\xFF\x84\x16\x1B\x81T\x17\x90U\x80_R`\x0C` R`@_ \x83_R` R`@_ a\x08\0\x81Ta\x10=V[\x90U`@Q\x92\x83R\x7F\n$-\xA6po\xAB\x1E\xD5,\xFA\xF0G\xD4\x93\x9B\x8Cz\xCA\xC1\xFE\x8F\xF7]\x91\x17X\xAD\xF3E\xBD\xDA` 3\x94\xA4\0[Pc\x8E+\x82\xC9`\xE0\x1B_R`\x04R`$R`D_\xFD[c5\xC4[Y`\xE1\x1B_R3`\x04R`$_\xFD[4a\x01\\W` 6`\x03\x19\x01\x12a\x01\\W`\x01`\x01`\xA0\x1B\x03a\x08za\x0F\\V[\x16_R`\t` R` `@_ T`@Q\x90\x81R\xF3[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W`@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x01`\x01`\xA0\x1B\x03\x16\x81R` \x90\xF3[4a\x01\\W`@6`\x03\x19\x01\x12a\x01\\W`$5g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01\\W6`#\x82\x01\x12\x15a\x01\\W\x80`\x04\x015\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11a\x01\\W6`$\x83\x83\x01\x01\x11a\x01\\W` \x91`$a\t6\x92\x01`\x045a\x10\x8EV[`@Q\x90\x81R\xF3[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W_T`\x03T`\xC0\x91`\xFF\x91a\tk`\x01`\x01`\xA0\x1B\x03\x82\x16a\x13\xD4V[\x94\x92\x95\x91`@\x94\x91\x94Q\x96\x15\x15\x87R\x15\x15` \x87\x01R`\xA0\x1C\x16\x15\x15`@\x85\x01R``\x84\x01R`\x80\x83\x01R`\xA0\x82\x01R\xF3[4a\x01\\W` 6`\x03\x19\x01\x12a\x01\\Wa\t\xB9a\x01|a\x0F\\V[` `\x08T`@Q\x90\x81R\xF3[4a\x01\\W` 6`\x03\x19\x01\x12a\x01\\W`\x045\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\n\x04\x81a\x124V[a\n\x13_T\x83\x81\x80\x95\x14a\x0F\xFEV[`\xFF`\x03T`\xA0\x1C\x16\x15a\x0C\xB9Wa\n)a\x13dV[\x15a\x0ChW[`\x05T\x90a\n?`\x06T\x93a\x10=V[_U`\x02T`\x01\x81\x90U`@Qca\xA9<\x87`\xE0\x1B\x81R`\x01`\x01`\xA0\x1B\x03\x92\x83\x16`\x04\x82\x01R\x91` \x90\x83\x90`$\x90\x82\x90\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16Z\xFA\x91\x82\x15a\x0C\x1BW_\x92a\x0C2W[Pa\n\xB1\x81a\n\xC3\x93a\x10\x1CV[c\x01\0\0\0\x81\x10\x15a\x0C&W\x90a\x10KV[`\x02U_\x82\x81R`\x07` \x90\x81R`@\x80\x83 \x80T`\xFF\x19\x16`\x01\x17\x90U`\x08\x84\x90U`\x03\x80T`\xFF`\xA0\x1B\x19\x16\x90UQc\x0Bd\xD7\x9B`\xE0\x1B\x81R`\x04\x81\x01\x84\x90R0`$\x82\x01R\x91\x82\x90`D\x90\x82\x90\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x01`\x01`\xA0\x1B\x03\x16Z\xF1\x90\x81\x15a\x0C\x1BW_\x91a\x0B\xB9W[P\x7F\xA9\x1D\x0Bh\xC0\n\x13%\x85\xCC\x08\0{F\xFF_\n\xBCb/R\x86\xB5p\x11I\xB37\x84vL\xED\x91`\xA0\x91`\x01\x80\x84\x1B\x03\x16\x80k\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x1B`\x03T\x16\x17`\x03U_T\x94`\x01T\x92`\x02T`@Q\x94\x85R` \x85\x01R`@\x84\x01R``\x83\x01R`\x80\x82\x01R\xA2\0[\x90P` \x81=` \x11a\x0C\x13W[\x81a\x0B\xD4` \x93\x83a\x0F\xACV[\x81\x01\x03\x12a\x01\\WQ`\x01`\x01`\xA0\x1B\x03\x81\x16\x81\x03a\x01\\W\x7F\xA9\x1D\x0Bh\xC0\n\x13%\x85\xCC\x08\0{F\xFF_\n\xBCb/R\x86\xB5p\x11I\xB37\x84vL\xEDa\x0BMV[=\x91Pa\x0B\xC7V[`@Q=_\x82>=\x90\xFD[Pc\x01\0\0\0\x90a\x10KV[\x91P` \x82=` \x11a\x0C`W[\x81a\x0CM` \x93\x83a\x0F\xACV[\x81\x01\x03\x12a\x01\\W\x90Q\x90a\n\xB1a\n\xA3V[=\x91Pa\x0C@V[a\x0Ct`\x04TCa\x10\x1CV[\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x90\x81\x81\x10a\x0C\xA4WPPa\n/V[c6e\x0Fe`\xE2\x1B_R`\x04R`$R`D_\xFD[cH$\xA8M`\xE1\x1B_R`\x04_\xFD[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W_`@a\rB\x81Qa\x0C\xEA\x83\x82a\x0F\xACV[`\x06\x81Re12\xBA0\x97\x19`\xD1\x1B` \x82\x01Ra\r4\x83Q\x91a\r\x0E` \x84a\x0F\xACV[\x85\x83R\x84Q\x95\x86\x95`\x03\x87R\x81` \x88\x01R\x86\x01R`\xA0``\x86\x01R`\xA0\x85\x01\x90a\x0F\x88V[\x90\x83\x82\x03`\x80\x85\x01Ra\x0F\x88V[\x03\x90\xF3[4a\x01\\W` 6`\x03\x19\x01\x12a\x01\\W`\x045_R`\n` R` `\x01\x80`\xA0\x1B\x03`@_ T\x16`@Q\x90\x81R\xF3[4a\x01\\Wa\r\x866a\x0FrV[\x90_R`\x0C` R`@_ \x90_R` R` `@_ T`@Q\x90\x81R\xF3[4a\x01\\W``6`\x03\x19\x01\x12a\x01\\Wa\r\xC3a\x01|a\x0F\\V[` `\x01T`$5\x10`@Q\x90\x81R\xF3[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\Wa\x01\0___\x90_T\x92`\x01T`\x02T`\x03T\x90`\xFF\x82`\xA0\x1C\x16\x92\x83a\x0E>W[`@\x80Q\x98\x89R` \x89\x01\x91\x90\x91R\x87\x01R`\x01`\x01`\xA0\x1B\x03\x16``\x86\x01R\x15\x15`\x80\x85\x01R`\xA0\x84\x01R`\xC0\x83\x01R`\xE0\x82\x01R\xF3[`\x04T`\x05T`\x06T\x98P\x96P\x94Pa\x0E\x06V[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W`@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x01`\x01`\xA0\x1B\x03\x16\x81R` \x90\xF3[4a\x01\\W` 6`\x03\x19\x01\x12a\x01\\W`\x045c\xFF\xFF\xFF\xFF`\xE0\x1B\x81\x16\x80\x91\x03a\x01\\W` \x90c\xDA=9\xF7`\xE0\x1B\x81\x14\x90\x81\x15a\x0F\x0BW[\x81\x15a\x0E\xFAW[\x81\x15a\x0E\xE9W[P`@Q\x90\x15\x15\x81R\xF3[c\x01\xFF\xC9\xA7`\xE0\x1B\x14\x90P\x82a\x0E\xDEV[cJ;ru`\xE1\x1B\x81\x14\x91Pa\x0E\xD7V[b\xF5-\xE9`\xE7\x1B\x81\x14\x91Pa\x0E\xD0V[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x01`\x01`\xA0\x1B\x03\x16\x81R` \x90\xF3[`\x045\x90`\x01`\x01`\xA0\x1B\x03\x82\x16\x82\x03a\x01\\WV[`@\x90`\x03\x19\x01\x12a\x01\\W`\x045\x90`$5\x90V[\x80Q\x80\x83R` \x92\x91\x81\x90\x84\x01\x84\x84\x01^_\x82\x82\x01\x84\x01R`\x1F\x01`\x1F\x19\x16\x01\x01\x90V[\x90`\x1F\x80\x19\x91\x01\x16\x81\x01\x90\x81\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11\x17a\x0F\xCEW`@RV[cNH{q`\xE0\x1B_R`A`\x04R`$_\xFD[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x0F\xCEW`\x1F\x01`\x1F\x19\x16` \x01\x90V[\x15a\x10\x07WPPV[c\x04\xC9\xAC\xA9`\xE1\x1B_R`\x04R`$R`D_\xFD[\x91\x90\x82\x03\x91\x82\x11a\x10)WV[cNH{q`\xE0\x1B_R`\x11`\x04R`$_\xFD[_\x19\x81\x14a\x10)W`\x01\x01\x90V[\x91\x90\x82\x01\x80\x92\x11a\x10)WV[\x92\x91\x92a\x10d\x82a\x0F\xE2V[\x91a\x10r`@Q\x93\x84a\x0F\xACV[\x82\x94\x81\x84R\x81\x83\x01\x11a\x01\\W\x82\x81` \x93\x84_\x96\x017\x01\x01RV[a\x10\x9A\x90`\x01Ta\x10KV[`\x02T\x81\x10\x15a\x11\xBDWa\x10\xAF6\x84\x84a\x10XV[` \x81Q\x91\x01 `@Q\x91cgp\x87\xC9`\xE0\x1B\x83R`\x01\x80`\xA0\x1B\x03\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16`\x04\x84\x01R`$\x83\x01R` \x82`D\x81`\x01\x80`\xA0\x1B\x03\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16Z\xFA\x91\x82\x15a\x0C\x1BW_\x92a\x11\x89W[P\x81\x81\x03a\x11tWPP\x90a\x11ca\x11h\x92a\x11Q\x83a\x15(V[`\x05\x81\x11\x15a\x11kW\x92[6\x91a\x10XV[a\x15\xD5V[\x90V[P`\x05\x92a\x11\\V[cR\xFA\xAE\xB7`\xE1\x1B_R`\x04R`$R`D_\xFD[\x90\x91P` \x81=` \x11a\x11\xB5W[\x81a\x11\xA5` \x93\x83a\x0F\xACV[\x81\x01\x03\x12a\x01\\WQ\x90_a\x116V[=\x91Pa\x11\x98V[PPP_\x90V[`\x01`\x01`\xA0\x1B\x03\x90\x81\x16\x90\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x81\x81\x03a\x11\xFDWPPV[c\x1E\xF7\xE7w`\xE1\x1B_R`\x04R`$R`D_\xFD[`\x01`\x01`\xA0\x1B\x03\x90\x91\x16\x81R`@` \x82\x01\x81\x90Ra\x11h\x92\x91\x01\x90a\x0F\x88V[\x90\x81;\x15a\x13CW_\x80`@Q` \x81\x01\x90c\x83\xE4\xFB\xCD`\xE0\x1B\x82R`\x04\x81Ra\x12_`$\x82a\x0F\xACV[Q\x90\x85Z\xFA=\x15a\x13;W=\x90a\x12u\x82a\x0F\xE2V[\x91a\x12\x83`@Q\x93\x84a\x0F\xACV[\x82R=_` \x84\x01>[\x15a\x13\x1DW` \x81Q\x03a\x12\xFFW\x80Q` \x82\x81\x01\x91\x83\x01\x83\x90\x03\x12a\x01\\WQ`\x01\x81\x03a\x12\xD3Wb\xFCO\r`\xE1\x1B_\x90\x81R`\x01`\x01`\xA0\x1B\x03\x85\x16`\x04R`$\x90\xFD[\x92\x90\x91\x92a\x12\xDFWPPV[a\x12\xFB`@Q\x92\x83\x92c\"5\x0F{`\xE2\x1B\x84R`\x04\x84\x01a\x12\x12V[\x03\x90\xFD[`@Qc\"5\x0F{`\xE2\x1B\x81R\x90\x81\x90a\x12\xFB\x90\x85`\x04\x84\x01a\x12\x12V[`@Qc\xEA\x96\x99\xE7`\xE0\x1B\x81R\x90\x81\x90a\x12\xFB\x90\x85`\x04\x84\x01a\x12\x12V[``\x90a\x12\x8DV[PcJ\x8E\x84\xB3`\xE0\x1B_\x90\x81R`\x01`\x01`\xA0\x1B\x03\x91\x90\x91\x16`\x04R`$\x90\xFD[\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x80\x15\x15\x90\x81a\x13\x92WP\x90V[\x90P_T_R`\x0C` R`@_ `\x05T_R` R`@_ T\x14\x90V[Q\x90\x81\x15\x15\x82\x03a\x01\\WV[Q\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x82\x03a\x01\\WV[`@Qc\x01bw\xBB`\xE2\x1B\x81R\x90a\x01\0\x90\x82\x90`\x04\x90\x82\x90`\x01`\x01`\xA0\x1B\x03\x16Z\xFA\x90\x81\x15a\x0C\x1BW_\x91a\x14gW[P\x80Q`\x07\x81\x10\x15a\x14SW`\x02\x03a\x14,W`\x80``\x82\x01Q\x91\x01Q`\x01\x92_\x92\x91\x90V[Q`\x07\x81\x10\x15a\x14SW`\x03\x03a\x14IW`\x01\x90`\x01\x90_\x90_\x90V[_\x90_\x90_\x90_\x90V[cNH{q`\xE0\x1B_R`!`\x04R`$_\xFD[\x90Pa\x01\0\x81=\x82\x11a\x15 W[\x81a\x14\x83a\x01\0\x93\x83a\x0F\xACV[\x81\x01\x03\x12a\x01\\W`@Q\x90a\x01\0\x82\x01\x82\x81\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11\x17a\x0F\xCEW`@R\x80Q`\x07\x81\x10\x15a\x01\\Wa\x15\x15\x91`\xE0\x91\x84Ra\x14\xCA` \x82\x01a\x13\xB2V[` \x85\x01Ra\x14\xDB`@\x82\x01a\x13\xB2V[`@\x85\x01R``\x81\x01Q``\x85\x01R`\x80\x81\x01Q`\x80\x85\x01R`\xA0\x81\x01Q`\xA0\x85\x01Ra\x15\n`\xC0\x82\x01a\x13\xBFV[`\xC0\x85\x01R\x01a\x13\xBFV[`\xE0\x82\x01R_a\x14\x06V[=\x91Pa\x14uV[\x80a\x152WP_\x90V[_\x19\x81\x01\x90\x81\x11a\x10)Wa\x15F\x90a\x18\xDBV[a\x01\0\x03a\x01\0\x81\x11a\x10)W\x90V[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x0F\xCEW`\x05\x1B` \x01\x90V[\x90a\x15x\x82a\x15VV[a\x15\x85`@Q\x91\x82a\x0F\xACV[\x82\x81R\x80\x92a\x15\x96`\x1F\x19\x91a\x15VV[\x01\x90` 6\x91\x017V[\x80Q\x15a\x15\xADW` \x01\x90V[cNH{q`\xE0\x1B_R`2`\x04R`$_\xFD[\x80Q\x82\x10\x15a\x15\xADW` \x91`\x05\x1B\x01\x01\x90V[`@\x82\x11a\x18\xC3W\x80Q`\x01\x83\x1B\x80\x82\x11a\x18\xAEWPP\x81`\x05\x11a\x18\x96W`\x04\x19\x82\x01\x82\x81\x11a\x10)W`\x01\x81\x1B\x91`\x03\x19\x84\x01\x80`\x01\x11a\x10)Wa\x16\x1B\x90a\x15nV[\x93a\x16&` a\x0F\xE2V[\x92a\x164`@Q\x94\x85a\x0F\xACV[` \x84Ra\x16B` a\x0F\xE2V[` \x85\x01\x94\x90`\x1F\x19\x016\x867Q` \x94\x85\x91\x82\x91\x90\x80\x83\x11a\x18PWP\x90P [\x80a\x16n\x88a\x15\xA0V[R`\x01\x90[\x82\x82\x11\x15a\x18/WPP\x82Q\x15a\x18!WP`\x02\x19\x01\x80`\x02\x11a\x10)Wa\x16\x9D\x90\x94\x93\x94a\x15nV[\x93_\x93\x84[\x82\x81\x10a\x16\xD6WPPPPP`\x01\x81\x03a\x16\xC4WPa\x16\xC0\x90a\x15\xA0V[Q\x90V[c_}\x03\x11`\xE0\x1B_R`\x04R`$_\xFD[\x83Q\x81`\x05\x1B\x10_\x14a\x17\xE7W\x80`\x05\x1B\x90\x80\x82\x04\x86\x14\x81\x15\x17\x15a\x10)W\x85\x82\x01\x91\x82\x81\x11a\x10)W\x86\x80\x91a\x17)\x94\x88Q\x80\x91\x11\x15_\x14a\x17\x94WP\x87\x01\x01 [a\x17#\x88\x8Aa\x15\xC1V[Ra\x10=V[\x91a\x174\x83\x96a\x10=V[\x95[`\x01\x81\x16\x15a\x17FWP\x91a\x16\xA2V[\x95_\x19\x81\x01\x90\x80\x82\x11a\x10)Wa\x17]\x82\x8Aa\x15\xC1V[Q`\x01\x19\x82\x01\x91\x82\x11a\x10)Wa\x17\x83a\x17\x8A\x91a\x17{\x84\x8Da\x15\xC1V[Q`\x02a\x1BdV[\x91\x8Aa\x15\xC1V[R\x95`\x01\x1Ca\x176V[\x90\x82a\x17\x9F\x81a\x0F\xE2V[\x92a\x17\xAD`@Q\x94\x85a\x0F\xACV[\x81\x84R`\x1F\x19a\x17\xBC\x83a\x0F\xE2V[\x016\x83\x86\x017\x80\x83\x10a\x17\xD4W[PPP\x01 a\x17\x19V[\x82\x90\x03\x91\x8A\x01\x01\x83\x83\x01^_\x82\x81a\x17\xCAV[\x91a\x174a\x18\x18a\x17\xF7\x85a\x1A\x13V[\x94a\x18\x02\x86\x86a\x15\xC1V[Qa\x18\r\x8A\x8Ca\x15\xC1V[R`\x01\x86\x1B\x90a\x10KV[\x80\x94\x1C\x96a\x10=V[\x93PPPPa\x16\xC0\x91a\x15\xC1V[a\x18>\x81a\x18J\x92`\x02a\x1BdV[\x91\x82a\x17#\x82\x8Ba\x15\xC1V[\x90a\x16sV[a\x18Y\x83a\x0F\xE2V[\x91a\x18g`@Q\x93\x84a\x0F\xACV[\x83\x83R`\x1F\x19a\x18v\x85a\x0F\xE2V[\x016\x85\x85\x017\x81a\x18\x8BW[PP\x01 a\x16dV[\x83\x83\x01^_\x80a\x18\x82V[PcC\x15\xBD\t`\xE1\x1B_R`\x04R`\x05`$R`D_\xFD[c\x11PX\xCB`\xE2\x1B_R`\x04R`$R`D_\xFD[Pc\r s%`\xE1\x1B_R`\x04R`@`$R`D_\xFD[\x90_\x91\x80\x15a\x1A\x0BWo\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x19\x81\x16\x15a\x19\xF6W[`\x01`\x01`\xC0\x1B\x03\x19\x81\x16\x15a\x19\xE1W[`\x01`\x01`\xE0\x1B\x03\x19\x81\x16\x15a\x19\xCCW[`\x01`\x01`\xF0\x1B\x03\x19\x81\x16\x15a\x19\xB7W[`\x01`\x01`\xF8\x1B\x03\x19\x81\x16\x15a\x19\xA2W[`\x0F`\xFC\x1B\x81\x16\x15a\x19\x8DW[`\x03`\xFE\x1B\x81\x16\x15a\x19xW[`\x01`\xFF\x1B\x16\x15a\x19iWV[\x90`\x01\x81\x01\x80\x91\x11a\x10)W\x90V[\x91`\x02\x81\x01\x80\x91\x11a\x10)W\x91`\x02\x1Ba\x19\\V[\x91`\x04\x81\x01\x80\x91\x11a\x10)W\x91`\x04\x1Ba\x19OV[\x91`\x08\x81\x01\x80\x91\x11a\x10)W\x91`\x08\x1Ba\x19BV[\x91`\x10\x81\x01\x80\x91\x11a\x10)W\x91`\x10\x1Ba\x191V[\x91` \x81\x01\x80\x91\x11a\x10)W\x91` \x1Ba\x19 V[\x91`@\x81\x01\x80\x91\x11a\x10)W\x91`@\x1Ba\x19\x0FV[\x91`\x80\x81\x01\x80\x91\x11a\x10)W\x91`\x80\x1Ba\x18\xFEV[Pa\x01\0\x91PV[\x80a\x1A\x1FWPa\x01\0\x90V[_\x19\x81\x01\x81\x81\x11a\x10)Wa\x15F\x91\x19\x16a\x18\xDBV[\x905\x90`>\x19\x816\x03\x01\x82\x12\x15a\x01\\W\x01\x90V[\x90\x92\x91\x92` \x82\x01\x92`;a\x1A_\x85\x85a\x1B.V[\x90P\x03a\x1B\x1FWa\x1Ayg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x94\x84a\x1B.V[\x94\x90\x95\x16\x925`@Q` \x81\x01\x90\x82\x82R` \x81Ra\x1A\x99`@\x82a\x0F\xACV[Q\x90 \x92\x84\x86\x1Ca\x1B\x08W_\x93[\x86\x85\x10\x15a\x1A\xE9W\x84`\x05\x1B\x88\x015\x90`\x01\x87\x87\x1C\x16\x15_\x14a\x1A\xD8W_R` R`\x01`@_ [\x94\x01\x93a\x1A\xA7V[\x90_R` R`\x01`@_ a\x1A\xD0V[\x94P\x92P\x93P\x93P\x03a\x1A\xF9W\x90V[cC\xAD\xCC\xD1`\xE0\x1B_R`\x04_\xFD[\x85\x85ci{\x8By`\xE0\x1B_R`\x04R`$R`D_\xFD[c\x7Fi\xA6i`\xE0\x1B_R`\x04_\xFD[\x905\x90`\x1E\x19\x816\x03\x01\x82\x12\x15a\x01\\W\x01\x805\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11a\x01\\W` \x01\x91\x81`\x05\x1B6\x03\x83\x13a\x01\\WV[`\x02\x14a\x1B\x7FWcNH{q`\xE0\x1B_R`Q`\x04R`$_\xFD[_R` R`@_ \x90V\xFE\xA2dipfsX\"\x12 \x14\x1E\xF1\xD1$\x0B(w\xB3\x92P\x83fy2\xF1\xCC\xE7\xD4\x18\xD4\x04\x06;a\x0C.\xB3*DX\x14dsolcC\0\x08&\x003",
    );
    /// The runtime bytecode of the contract, as deployed on the network.
    ///
    /// ```text
    ///0x60808060405260033611610011575f80fd5b5f3560e01c908162aace9a14610f1b5750806301ffc9a714610e965780630c2f5d7c14610e525780631239acd914610dd45780632b73ad3114610da757806347d309f714610d7857806350c8378d14610d4657806354fd4d5014610cc8578063592b96c4146109c65780635ac9cfbf1461099d5780635c2694fd1461093e5780637a96f480146108d5578063813a1aaf146108915780638bb6ae16146108595780639dab5b261461073c578063a04c656414610702578063ab36a12e14610666578063b3a1acd81461062c578063b55832c6146105df578063bf4e523014610470578063c050be001461042c578063c1dd774d1461019f578063e5cc8664146101605763f2f0143d14610122575f80fd5b3461015c575f36600319011261015c5760206040517f00000000000000000000000000000000000000000000000000000000000000008152f35b5f80fd5b3461015c57604036600319011261015c5761018161017c610f5c565b6111c4565b6024355f526007602052602060ff60405f2054166040519015158152f35b3461015c57604036600319011261015c5760043560243567ffffffffffffffff811161015c5780600401906060600319823603011261015c576102017f0000000000000000000000000000000000000000000000000000000000000000611234565b61020f5f5484818114610ffe565b60035460ff8160a01c1661041d5761022f6001600160a01b0382166113d4565b939291905061040e57156103ff5761025260188361024d8780611a35565b611a4a565b607881901b6001600160f81b031916606882901b60ff60f01b1617605882901b60ff60e81b1617604882901b60ff60e01b1617603882901b60ff60d81b1617602882901b60ff60d01b1617601882901b60ff60c81b161760089190911b60ff60c01b161760c01c156103f0576102d160198361024d6024870188611a35565b60b881901b6001600160f81b03191660a882901b60ff60f01b1617609882901b60ff60e81b1617608882901b60ff60e01b1617607882901b60ff60d81b1617606882901b60ff60d01b1617605882901b60ff60c81b161760489190911b60ff60c01b161760f881901c60021490816103de575b816103cc575b50156103bd576103906103847f13bd4fdfe8d8a96c44e1f8c899cde8f2ae549c60b4768631f1a88541f85bec629560446040960190611a35565b83630304000091611a4a565b436004556005839055600681905560ff60a01b19909116600160a01b1760035582519182526020820152a2005b634482d99760e11b5f5260045ffd5b60e01c61ffff1660011490508661034a565b9050600160ff8260f01c161490610344565b637ee96bc560e01b5f5260045ffd5b630ee145cb60e31b5f5260045ffd5b6316608bdf60e31b5f5260045ffd5b63d9c4bfb960e01b5f5260045ffd5b3461015c575f36600319011261015c576040517f00000000000000000000000000000000000000000000000000000000000000006001600160a01b03168152602090f35b3461015c57604036600319011261015c57610489610f5c565b6024356001600160a01b038116919082900361015c577f00000000000000000000000000000000000000000000000000000000000000006001600160a01b031633036105cc576104f87f0000000000000000000000000000000000000000000000000000000000000000611234565b6001600160a01b03165f8181526009602052604090205480156105b95782156105aa57825f52600960205260405f2054806105935750815f5260096020525f6040812055825f5260096020528060405f2055805f52600a60205260405f20836bffffffffffffffffffffffff60a01b8254161790557f1c5771374c7e30d72546ebada2373852b83c92f2e40da2e8987f059fa732682d5f80a4005b8390633c15c06360e01b5f5260045260245260445ffd5b63394935b560e01b5f5260045ffd5b5063704f598b60e01b5f5260045260245ffd5b637e5cc62f60e01b5f523360045260245ffd5b3461015c57604036600319011261015c576004355f52600b602052602061062260243560405f2060019160ff918160081c5f52602052161b60405f205416151590565b6040519015158152f35b3461015c575f36600319011261015c5760206040517f00000000000000000000000000000000000000000000000000000000000000008152f35b3461015c575f36600319011261015c5760c05f5f5f5f915f549060ff60035460a01c1694856106b7575b604051951515865215156020860152151560408501526060840152608083015260a0820152f35b50509150506106c4611364565b906106d16004544361101c565b7f00000000000000000000000000000000000000000000000000000000000000001115906005549160065493610690565b3461015c575f36600319011261015c5760206040517f00000000000000000000000000000000000000000000000000000000000000008152f35b3461015c5761074a36610f72565b906107747f0000000000000000000000000000000000000000000000000000000000000000611234565b335f52600960205260405f2054908115610846576107965f5482818114610ffe565b805f52600b60205260405f206107c3838260019160ff918160081c5f52602052161b60405f205416151590565b610830578260081c5f5260205260405f20600160ff84161b8154179055805f52600c60205260405f20835f5260205260405f20610800815461103d565b90556040519283527f0a242da6706fab1ed52cfaf047d4939b8c7acac1fe8ff75d911758adf345bdda60203394a4005b50638e2b82c960e01b5f5260045260245260445ffd5b6335c45b5960e11b5f523360045260245ffd5b3461015c57602036600319011261015c576001600160a01b0361087a610f5c565b165f526009602052602060405f2054604051908152f35b3461015c575f36600319011261015c576040517f00000000000000000000000000000000000000000000000000000000000000006001600160a01b03168152602090f35b3461015c57604036600319011261015c5760243567ffffffffffffffff811161015c573660238201121561015c5780600401359067ffffffffffffffff821161015c57366024838301011161015c576020916024610936920160043561108e565b604051908152f35b3461015c575f36600319011261015c575f5460035460c09160ff9161096b6001600160a01b0382166113d4565b9492959160409491945196151587521515602087015260a01c16151560408501526060840152608083015260a0820152f35b3461015c57602036600319011261015c576109b961017c610f5c565b6020600854604051908152f35b3461015c57602036600319011261015c576004357f0000000000000000000000000000000000000000000000000000000000000000610a0481611234565b610a135f548381809514610ffe565b60ff60035460a01c1615610cb957610a29611364565b15610c68575b60055490610a3f6006549361103d565b5f5560025460018190556040516361a93c8760e01b81526001600160a01b03928316600482015291602090839060249082907f0000000000000000000000000000000000000000000000000000000000000000165afa918215610c1b575f92610c32575b50610ab181610ac39361101c565b6301000000811015610c26579061104b565b6002555f828152600760209081526040808320805460ff1916600117905560088490556003805460ff60a01b1916905551630b64d79b60e01b81526004810184905230602482015291829060449082907f00000000000000000000000000000000000000000000000000000000000000006001600160a01b03165af1908115610c1b575f91610bb9575b507fa91d0b68c00a132585cc08007b46ff5f0abc622f5286b5701149b33784764ced9160a091600180841b0316806bffffffffffffffffffffffff841b60035416176003555f5494600154926002546040519485526020850152604084015260608301526080820152a2005b90506020813d602011610c13575b81610bd460209383610fac565b8101031261015c57516001600160a01b038116810361015c577fa91d0b68c00a132585cc08007b46ff5f0abc622f5286b5701149b33784764ced610b4d565b3d9150610bc7565b6040513d5f823e3d90fd5b5063010000009061104b565b91506020823d602011610c60575b81610c4d60209383610fac565b8101031261015c57905190610ab1610aa3565b3d9150610c40565b610c746004544361101c565b7f000000000000000000000000000000000000000000000000000000000000000090818110610ca4575050610a2f565b6336650f6560e21b5f5260045260245260445ffd5b634824a84d60e11b5f5260045ffd5b3461015c575f36600319011261015c575f6040610d428151610cea8382610fac565b60068152653132ba30971960d11b6020820152610d34835191610d0e602084610fac565b85835284519586956003875281602088015286015260a0606086015260a0850190610f88565b908382036080850152610f88565b0390f35b3461015c57602036600319011261015c576004355f52600a602052602060018060a01b0360405f205416604051908152f35b3461015c57610d8636610f72565b905f52600c60205260405f20905f52602052602060405f2054604051908152f35b3461015c57606036600319011261015c57610dc361017c610f5c565b602060015460243510604051908152f35b3461015c575f36600319011261015c576101005f5f5f905f54926001546002546003549060ff8260a01c169283610e3e575b6040805198895260208901919091528701526001600160a01b031660608601521515608085015260a084015260c083015260e0820152f35b600454600554600654985096509450610e06565b3461015c575f36600319011261015c576040517f00000000000000000000000000000000000000000000000000000000000000006001600160a01b03168152602090f35b3461015c57602036600319011261015c5760043563ffffffff60e01b811680910361015c5760209063da3d39f760e01b8114908115610f0b575b8115610efa575b8115610ee9575b506040519015158152f35b6301ffc9a760e01b14905082610ede565b634a3b727560e11b81149150610ed7565b62f52de960e71b81149150610ed0565b3461015c575f36600319011261015c577f00000000000000000000000000000000000000000000000000000000000000006001600160a01b03168152602090f35b600435906001600160a01b038216820361015c57565b604090600319011261015c576004359060243590565b805180835260209291819084018484015e5f828201840152601f01601f1916010190565b90601f8019910116810190811067ffffffffffffffff821117610fce57604052565b634e487b7160e01b5f52604160045260245ffd5b67ffffffffffffffff8111610fce57601f01601f191660200190565b15611007575050565b6304c9aca960e11b5f5260045260245260445ffd5b9190820391821161102957565b634e487b7160e01b5f52601160045260245ffd5b5f1981146110295760010190565b9190820180921161102957565b92919261106482610fe2565b916110726040519384610fac565b82948184528183011161015c578281602093845f960137010152565b61109a9060015461104b565b6002548110156111bd576110af368484611058565b602081519101206040519163677087c960e01b835260018060a01b037f0000000000000000000000000000000000000000000000000000000000000000166004840152602483015260208260448160018060a01b037f0000000000000000000000000000000000000000000000000000000000000000165afa918215610c1b575f92611189575b50818103611174575050906111636111689261115183611528565b600581111561116b57925b3691611058565b6115d5565b90565b5060059261115c565b6352faaeb760e11b5f5260045260245260445ffd5b9091506020813d6020116111b5575b816111a560209383610fac565b8101031261015c5751905f611136565b3d9150611198565b5050505f90565b6001600160a01b03908116907f0000000000000000000000000000000000000000000000000000000000000000168181036111fd575050565b631ef7e77760e11b5f5260045260245260445ffd5b6001600160a01b03909116815260406020820181905261116892910190610f88565b90813b15611343575f8060405160208101906383e4fbcd60e01b82526004815261125f602482610fac565b5190855afa3d1561133b573d9061127582610fe2565b916112836040519384610fac565b82523d5f602084013e5b1561131d5760208151036112ff57805160208281019183018390031261015c5751600181036112d35762fc4f0d60e11b5f9081526001600160a01b038516600452602490fd5b929091926112df575050565b6112fb6040519283926322350f7b60e21b845260048401611212565b0390fd5b6040516322350f7b60e21b81529081906112fb908560048401611212565b60405163ea9699e760e01b81529081906112fb908560048401611212565b60609061128d565b50634a8e84b360e01b5f9081526001600160a01b0391909116600452602490fd5b7f00000000000000000000000000000000000000000000000000000000000000008015159081611392575090565b90505f545f52600c60205260405f206005545f5260205260405f20541490565b5190811515820361015c57565b519067ffffffffffffffff8216820361015c57565b60405163016277bb60e21b81529061010090829060049082906001600160a01b03165afa908115610c1b575f91611467575b50805160078110156114535760020361142c57608060608201519101516001925f929190565b51600781101561145357600303611449576001906001905f905f90565b5f905f905f905f90565b634e487b7160e01b5f52602160045260245ffd5b9050610100813d8211611520575b816114836101009383610fac565b8101031261015c5760405190610100820182811067ffffffffffffffff821117610fce576040528051600781101561015c576115159160e09184526114ca602082016113b2565b60208501526114db604082016113b2565b6040850152606081015160608501526080810151608085015260a081015160a085015261150a60c082016113bf565b60c0850152016113bf565b60e08201525f611406565b3d9150611475565b8061153257505f90565b5f19810190811161102957611546906118db565b6101000361010081116110295790565b67ffffffffffffffff8111610fce5760051b60200190565b9061157882611556565b6115856040519182610fac565b8281528092611596601f1991611556565b0190602036910137565b8051156115ad5760200190565b634e487b7160e01b5f52603260045260245ffd5b80518210156115ad5760209160051b010190565b604082116118c35780516001831b8082116118ae57505081600511611896576004198201828111611029576001811b916003198401806001116110295761161b9061156e565b936116266020610fe2565b926116346040519485610fac565b602084526116426020610fe2565b602085019490601f190136863751602094859182919080831161185057509050205b8061166e886115a0565b526001905b8282111561182f575050825115611821575060021901806002116110295761169d9094939461156e565b935f93845b8281106116d6575050505050600181036116c457506116c0906115a0565b5190565b635f7d031160e01b5f5260045260245ffd5b83518160051b105f146117e7578060051b90808204861481151715611029578582019182811161102957868091611729948851809111155f146117945750870101205b611723888a6115c1565b5261103d565b91611734839661103d565b955b60018116156117465750916116a2565b955f198101908082116110295761175d828a6115c1565b5160011982019182116110295761178361178a9161177b848d6115c1565b516002611b64565b918a6115c1565b529560011c611736565b908261179f81610fe2565b926117ad6040519485610fac565b818452601f196117bc83610fe2565b0136838601378083106117d4575b5050500120611719565b829003918a01018383015e5f82816117ca565b916117346118186117f785611a13565b9461180286866115c1565b5161180d8a8c6115c1565b526001861b9061104b565b80941c9661103d565b93505050506116c0916115c1565b61183e8161184a926002611b64565b9182611723828b6115c1565b90611673565b61185983610fe2565b916118676040519384610fac565b838352601f1961187685610fe2565b0136858501378161188b575b50500120611664565b8383015e5f80611882565b50634315bd0960e11b5f52600452600560245260445ffd5b63115058cb60e21b5f5260045260245260445ffd5b50630d20732560e11b5f52600452604060245260445ffd5b905f918015611a0b576fffffffffffffffffffffffffffffffff198116156119f6575b6001600160c01b03198116156119e1575b6001600160e01b03198116156119cc575b6001600160f01b03198116156119b7575b6001600160f81b03198116156119a2575b600f60fc1b81161561198d575b600360fe1b811615611978575b600160ff1b161561196957565b90600181018091116110295790565b9160028101809111611029579160021b61195c565b9160048101809111611029579160041b61194f565b9160088101809111611029579160081b611942565b9160108101809111611029579160101b611931565b9160208101809111611029579160201b611920565b9160408101809111611029579160401b61190f565b9160808101809111611029579160801b6118fe565b506101009150565b80611a1f575061010090565b5f198101818111611029576115469119166118db565b903590603e198136030182121561015c570190565b909291926020820192603b611a5f8585611b2e565b905003611b1f57611a7967ffffffffffffffff9484611b2e565b949095169235604051602081019082825260208152611a99604082610fac565b5190209284861c611b08575f935b86851015611ae9578460051b88013590600187871c16155f14611ad8575f52602052600160405f205b940193611aa7565b905f52602052600160405f20611ad0565b945092509350935003611af95790565b6343adccd160e01b5f5260045ffd5b858563697b8b7960e01b5f5260045260245260445ffd5b637f69a66960e01b5f5260045ffd5b903590601e198136030182121561015c570180359067ffffffffffffffff821161015c57602001918160051b3603831361015c57565b600214611b7f57634e487b7160e01b5f52605160045260245ffd5b5f5260205260405f209056fea2646970667358221220141ef1d1240b2877b3925083667932f1cce7d418d404063b610c2eb32a44581464736f6c63430008260033
    /// ```
    #[rustfmt::skip]
    #[allow(clippy::all)]
    pub static DEPLOYED_BYTECODE: alloy_sol_types::private::Bytes = alloy_sol_types::private::Bytes::from_static(
        b"`\x80\x80`@R`\x036\x11a\0\x11W_\x80\xFD[_5`\xE0\x1C\x90\x81b\xAA\xCE\x9A\x14a\x0F\x1BWP\x80c\x01\xFF\xC9\xA7\x14a\x0E\x96W\x80c\x0C/]|\x14a\x0ERW\x80c\x129\xAC\xD9\x14a\r\xD4W\x80c+s\xAD1\x14a\r\xA7W\x80cG\xD3\t\xF7\x14a\rxW\x80cP\xC87\x8D\x14a\rFW\x80cT\xFDMP\x14a\x0C\xC8W\x80cY+\x96\xC4\x14a\t\xC6W\x80cZ\xC9\xCF\xBF\x14a\t\x9DW\x80c\\&\x94\xFD\x14a\t>W\x80cz\x96\xF4\x80\x14a\x08\xD5W\x80c\x81:\x1A\xAF\x14a\x08\x91W\x80c\x8B\xB6\xAE\x16\x14a\x08YW\x80c\x9D\xAB[&\x14a\x07<W\x80c\xA0Led\x14a\x07\x02W\x80c\xAB6\xA1.\x14a\x06fW\x80c\xB3\xA1\xAC\xD8\x14a\x06,W\x80c\xB5X2\xC6\x14a\x05\xDFW\x80c\xBFNR0\x14a\x04pW\x80c\xC0P\xBE\0\x14a\x04,W\x80c\xC1\xDDwM\x14a\x01\x9FW\x80c\xE5\xCC\x86d\x14a\x01`Wc\xF2\xF0\x14=\x14a\x01\"W_\x80\xFD[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W` `@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R\xF3[_\x80\xFD[4a\x01\\W`@6`\x03\x19\x01\x12a\x01\\Wa\x01\x81a\x01|a\x0F\\V[a\x11\xC4V[`$5_R`\x07` R` `\xFF`@_ T\x16`@Q\x90\x15\x15\x81R\xF3[4a\x01\\W`@6`\x03\x19\x01\x12a\x01\\W`\x045`$5g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01\\W\x80`\x04\x01\x90```\x03\x19\x826\x03\x01\x12a\x01\\Wa\x02\x01\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x124V[a\x02\x0F_T\x84\x81\x81\x14a\x0F\xFEV[`\x03T`\xFF\x81`\xA0\x1C\x16a\x04\x1DWa\x02/`\x01`\x01`\xA0\x1B\x03\x82\x16a\x13\xD4V[\x93\x92\x91\x90Pa\x04\x0EW\x15a\x03\xFFWa\x02R`\x18\x83a\x02M\x87\x80a\x1A5V[a\x1AJV[`x\x81\x90\x1B`\x01`\x01`\xF8\x1B\x03\x19\x16`h\x82\x90\x1B`\xFF`\xF0\x1B\x16\x17`X\x82\x90\x1B`\xFF`\xE8\x1B\x16\x17`H\x82\x90\x1B`\xFF`\xE0\x1B\x16\x17`8\x82\x90\x1B`\xFF`\xD8\x1B\x16\x17`(\x82\x90\x1B`\xFF`\xD0\x1B\x16\x17`\x18\x82\x90\x1B`\xFF`\xC8\x1B\x16\x17`\x08\x91\x90\x91\x1B`\xFF`\xC0\x1B\x16\x17`\xC0\x1C\x15a\x03\xF0Wa\x02\xD1`\x19\x83a\x02M`$\x87\x01\x88a\x1A5V[`\xB8\x81\x90\x1B`\x01`\x01`\xF8\x1B\x03\x19\x16`\xA8\x82\x90\x1B`\xFF`\xF0\x1B\x16\x17`\x98\x82\x90\x1B`\xFF`\xE8\x1B\x16\x17`\x88\x82\x90\x1B`\xFF`\xE0\x1B\x16\x17`x\x82\x90\x1B`\xFF`\xD8\x1B\x16\x17`h\x82\x90\x1B`\xFF`\xD0\x1B\x16\x17`X\x82\x90\x1B`\xFF`\xC8\x1B\x16\x17`H\x91\x90\x91\x1B`\xFF`\xC0\x1B\x16\x17`\xF8\x81\x90\x1C`\x02\x14\x90\x81a\x03\xDEW[\x81a\x03\xCCW[P\x15a\x03\xBDWa\x03\x90a\x03\x84\x7F\x13\xBDO\xDF\xE8\xD8\xA9lD\xE1\xF8\xC8\x99\xCD\xE8\xF2\xAET\x9C`\xB4v\x861\xF1\xA8\x85A\xF8[\xECb\x95`D`@\x96\x01\x90a\x1A5V[\x83c\x03\x04\0\0\x91a\x1AJV[C`\x04U`\x05\x83\x90U`\x06\x81\x90U`\xFF`\xA0\x1B\x19\x90\x91\x16`\x01`\xA0\x1B\x17`\x03U\x82Q\x91\x82R` \x82\x01R\xA2\0[cD\x82\xD9\x97`\xE1\x1B_R`\x04_\xFD[`\xE0\x1Ca\xFF\xFF\x16`\x01\x14\x90P\x86a\x03JV[\x90P`\x01`\xFF\x82`\xF0\x1C\x16\x14\x90a\x03DV[c~\xE9k\xC5`\xE0\x1B_R`\x04_\xFD[c\x0E\xE1E\xCB`\xE3\x1B_R`\x04_\xFD[c\x16`\x8B\xDF`\xE3\x1B_R`\x04_\xFD[c\xD9\xC4\xBF\xB9`\xE0\x1B_R`\x04_\xFD[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W`@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x01`\x01`\xA0\x1B\x03\x16\x81R` \x90\xF3[4a\x01\\W`@6`\x03\x19\x01\x12a\x01\\Wa\x04\x89a\x0F\\V[`$5`\x01`\x01`\xA0\x1B\x03\x81\x16\x91\x90\x82\x90\x03a\x01\\W\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x01`\x01`\xA0\x1B\x03\x163\x03a\x05\xCCWa\x04\xF8\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x124V[`\x01`\x01`\xA0\x1B\x03\x16_\x81\x81R`\t` R`@\x90 T\x80\x15a\x05\xB9W\x82\x15a\x05\xAAW\x82_R`\t` R`@_ T\x80a\x05\x93WP\x81_R`\t` R_`@\x81 U\x82_R`\t` R\x80`@_ U\x80_R`\n` R`@_ \x83k\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF`\xA0\x1B\x82T\x16\x17\x90U\x7F\x1CWq7L~0\xD7%F\xEB\xAD\xA278R\xB8<\x92\xF2\xE4\r\xA2\xE8\x98\x7F\x05\x9F\xA72h-_\x80\xA4\0[\x83\x90c<\x15\xC0c`\xE0\x1B_R`\x04R`$R`D_\xFD[c9I5\xB5`\xE0\x1B_R`\x04_\xFD[PcpOY\x8B`\xE0\x1B_R`\x04R`$_\xFD[c~\\\xC6/`\xE0\x1B_R3`\x04R`$_\xFD[4a\x01\\W`@6`\x03\x19\x01\x12a\x01\\W`\x045_R`\x0B` R` a\x06\"`$5`@_ `\x01\x91`\xFF\x91\x81`\x08\x1C_R` R\x16\x1B`@_ T\x16\x15\x15\x90V[`@Q\x90\x15\x15\x81R\xF3[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W` `@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R\xF3[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W`\xC0____\x91_T\x90`\xFF`\x03T`\xA0\x1C\x16\x94\x85a\x06\xB7W[`@Q\x95\x15\x15\x86R\x15\x15` \x86\x01R\x15\x15`@\x85\x01R``\x84\x01R`\x80\x83\x01R`\xA0\x82\x01R\xF3[PP\x91PPa\x06\xC4a\x13dV[\x90a\x06\xD1`\x04TCa\x10\x1CV[\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x11\x15\x90`\x05T\x91`\x06T\x93a\x06\x90V[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W` `@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x81R\xF3[4a\x01\\Wa\x07J6a\x0FrV[\x90a\x07t\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\x124V[3_R`\t` R`@_ T\x90\x81\x15a\x08FWa\x07\x96_T\x82\x81\x81\x14a\x0F\xFEV[\x80_R`\x0B` R`@_ a\x07\xC3\x83\x82`\x01\x91`\xFF\x91\x81`\x08\x1C_R` R\x16\x1B`@_ T\x16\x15\x15\x90V[a\x080W\x82`\x08\x1C_R` R`@_ `\x01`\xFF\x84\x16\x1B\x81T\x17\x90U\x80_R`\x0C` R`@_ \x83_R` R`@_ a\x08\0\x81Ta\x10=V[\x90U`@Q\x92\x83R\x7F\n$-\xA6po\xAB\x1E\xD5,\xFA\xF0G\xD4\x93\x9B\x8Cz\xCA\xC1\xFE\x8F\xF7]\x91\x17X\xAD\xF3E\xBD\xDA` 3\x94\xA4\0[Pc\x8E+\x82\xC9`\xE0\x1B_R`\x04R`$R`D_\xFD[c5\xC4[Y`\xE1\x1B_R3`\x04R`$_\xFD[4a\x01\\W` 6`\x03\x19\x01\x12a\x01\\W`\x01`\x01`\xA0\x1B\x03a\x08za\x0F\\V[\x16_R`\t` R` `@_ T`@Q\x90\x81R\xF3[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W`@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x01`\x01`\xA0\x1B\x03\x16\x81R` \x90\xF3[4a\x01\\W`@6`\x03\x19\x01\x12a\x01\\W`$5g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x01\\W6`#\x82\x01\x12\x15a\x01\\W\x80`\x04\x015\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11a\x01\\W6`$\x83\x83\x01\x01\x11a\x01\\W` \x91`$a\t6\x92\x01`\x045a\x10\x8EV[`@Q\x90\x81R\xF3[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W_T`\x03T`\xC0\x91`\xFF\x91a\tk`\x01`\x01`\xA0\x1B\x03\x82\x16a\x13\xD4V[\x94\x92\x95\x91`@\x94\x91\x94Q\x96\x15\x15\x87R\x15\x15` \x87\x01R`\xA0\x1C\x16\x15\x15`@\x85\x01R``\x84\x01R`\x80\x83\x01R`\xA0\x82\x01R\xF3[4a\x01\\W` 6`\x03\x19\x01\x12a\x01\\Wa\t\xB9a\x01|a\x0F\\V[` `\x08T`@Q\x90\x81R\xF3[4a\x01\\W` 6`\x03\x19\x01\x12a\x01\\W`\x045\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0a\n\x04\x81a\x124V[a\n\x13_T\x83\x81\x80\x95\x14a\x0F\xFEV[`\xFF`\x03T`\xA0\x1C\x16\x15a\x0C\xB9Wa\n)a\x13dV[\x15a\x0ChW[`\x05T\x90a\n?`\x06T\x93a\x10=V[_U`\x02T`\x01\x81\x90U`@Qca\xA9<\x87`\xE0\x1B\x81R`\x01`\x01`\xA0\x1B\x03\x92\x83\x16`\x04\x82\x01R\x91` \x90\x83\x90`$\x90\x82\x90\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16Z\xFA\x91\x82\x15a\x0C\x1BW_\x92a\x0C2W[Pa\n\xB1\x81a\n\xC3\x93a\x10\x1CV[c\x01\0\0\0\x81\x10\x15a\x0C&W\x90a\x10KV[`\x02U_\x82\x81R`\x07` \x90\x81R`@\x80\x83 \x80T`\xFF\x19\x16`\x01\x17\x90U`\x08\x84\x90U`\x03\x80T`\xFF`\xA0\x1B\x19\x16\x90UQc\x0Bd\xD7\x9B`\xE0\x1B\x81R`\x04\x81\x01\x84\x90R0`$\x82\x01R\x91\x82\x90`D\x90\x82\x90\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x01`\x01`\xA0\x1B\x03\x16Z\xF1\x90\x81\x15a\x0C\x1BW_\x91a\x0B\xB9W[P\x7F\xA9\x1D\x0Bh\xC0\n\x13%\x85\xCC\x08\0{F\xFF_\n\xBCb/R\x86\xB5p\x11I\xB37\x84vL\xED\x91`\xA0\x91`\x01\x80\x84\x1B\x03\x16\x80k\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x84\x1B`\x03T\x16\x17`\x03U_T\x94`\x01T\x92`\x02T`@Q\x94\x85R` \x85\x01R`@\x84\x01R``\x83\x01R`\x80\x82\x01R\xA2\0[\x90P` \x81=` \x11a\x0C\x13W[\x81a\x0B\xD4` \x93\x83a\x0F\xACV[\x81\x01\x03\x12a\x01\\WQ`\x01`\x01`\xA0\x1B\x03\x81\x16\x81\x03a\x01\\W\x7F\xA9\x1D\x0Bh\xC0\n\x13%\x85\xCC\x08\0{F\xFF_\n\xBCb/R\x86\xB5p\x11I\xB37\x84vL\xEDa\x0BMV[=\x91Pa\x0B\xC7V[`@Q=_\x82>=\x90\xFD[Pc\x01\0\0\0\x90a\x10KV[\x91P` \x82=` \x11a\x0C`W[\x81a\x0CM` \x93\x83a\x0F\xACV[\x81\x01\x03\x12a\x01\\W\x90Q\x90a\n\xB1a\n\xA3V[=\x91Pa\x0C@V[a\x0Ct`\x04TCa\x10\x1CV[\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x90\x81\x81\x10a\x0C\xA4WPPa\n/V[c6e\x0Fe`\xE2\x1B_R`\x04R`$R`D_\xFD[cH$\xA8M`\xE1\x1B_R`\x04_\xFD[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W_`@a\rB\x81Qa\x0C\xEA\x83\x82a\x0F\xACV[`\x06\x81Re12\xBA0\x97\x19`\xD1\x1B` \x82\x01Ra\r4\x83Q\x91a\r\x0E` \x84a\x0F\xACV[\x85\x83R\x84Q\x95\x86\x95`\x03\x87R\x81` \x88\x01R\x86\x01R`\xA0``\x86\x01R`\xA0\x85\x01\x90a\x0F\x88V[\x90\x83\x82\x03`\x80\x85\x01Ra\x0F\x88V[\x03\x90\xF3[4a\x01\\W` 6`\x03\x19\x01\x12a\x01\\W`\x045_R`\n` R` `\x01\x80`\xA0\x1B\x03`@_ T\x16`@Q\x90\x81R\xF3[4a\x01\\Wa\r\x866a\x0FrV[\x90_R`\x0C` R`@_ \x90_R` R` `@_ T`@Q\x90\x81R\xF3[4a\x01\\W``6`\x03\x19\x01\x12a\x01\\Wa\r\xC3a\x01|a\x0F\\V[` `\x01T`$5\x10`@Q\x90\x81R\xF3[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\Wa\x01\0___\x90_T\x92`\x01T`\x02T`\x03T\x90`\xFF\x82`\xA0\x1C\x16\x92\x83a\x0E>W[`@\x80Q\x98\x89R` \x89\x01\x91\x90\x91R\x87\x01R`\x01`\x01`\xA0\x1B\x03\x16``\x86\x01R\x15\x15`\x80\x85\x01R`\xA0\x84\x01R`\xC0\x83\x01R`\xE0\x82\x01R\xF3[`\x04T`\x05T`\x06T\x98P\x96P\x94Pa\x0E\x06V[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W`@Q\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x01`\x01`\xA0\x1B\x03\x16\x81R` \x90\xF3[4a\x01\\W` 6`\x03\x19\x01\x12a\x01\\W`\x045c\xFF\xFF\xFF\xFF`\xE0\x1B\x81\x16\x80\x91\x03a\x01\\W` \x90c\xDA=9\xF7`\xE0\x1B\x81\x14\x90\x81\x15a\x0F\x0BW[\x81\x15a\x0E\xFAW[\x81\x15a\x0E\xE9W[P`@Q\x90\x15\x15\x81R\xF3[c\x01\xFF\xC9\xA7`\xE0\x1B\x14\x90P\x82a\x0E\xDEV[cJ;ru`\xE1\x1B\x81\x14\x91Pa\x0E\xD7V[b\xF5-\xE9`\xE7\x1B\x81\x14\x91Pa\x0E\xD0V[4a\x01\\W_6`\x03\x19\x01\x12a\x01\\W\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0`\x01`\x01`\xA0\x1B\x03\x16\x81R` \x90\xF3[`\x045\x90`\x01`\x01`\xA0\x1B\x03\x82\x16\x82\x03a\x01\\WV[`@\x90`\x03\x19\x01\x12a\x01\\W`\x045\x90`$5\x90V[\x80Q\x80\x83R` \x92\x91\x81\x90\x84\x01\x84\x84\x01^_\x82\x82\x01\x84\x01R`\x1F\x01`\x1F\x19\x16\x01\x01\x90V[\x90`\x1F\x80\x19\x91\x01\x16\x81\x01\x90\x81\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11\x17a\x0F\xCEW`@RV[cNH{q`\xE0\x1B_R`A`\x04R`$_\xFD[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x0F\xCEW`\x1F\x01`\x1F\x19\x16` \x01\x90V[\x15a\x10\x07WPPV[c\x04\xC9\xAC\xA9`\xE1\x1B_R`\x04R`$R`D_\xFD[\x91\x90\x82\x03\x91\x82\x11a\x10)WV[cNH{q`\xE0\x1B_R`\x11`\x04R`$_\xFD[_\x19\x81\x14a\x10)W`\x01\x01\x90V[\x91\x90\x82\x01\x80\x92\x11a\x10)WV[\x92\x91\x92a\x10d\x82a\x0F\xE2V[\x91a\x10r`@Q\x93\x84a\x0F\xACV[\x82\x94\x81\x84R\x81\x83\x01\x11a\x01\\W\x82\x81` \x93\x84_\x96\x017\x01\x01RV[a\x10\x9A\x90`\x01Ta\x10KV[`\x02T\x81\x10\x15a\x11\xBDWa\x10\xAF6\x84\x84a\x10XV[` \x81Q\x91\x01 `@Q\x91cgp\x87\xC9`\xE0\x1B\x83R`\x01\x80`\xA0\x1B\x03\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16`\x04\x84\x01R`$\x83\x01R` \x82`D\x81`\x01\x80`\xA0\x1B\x03\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16Z\xFA\x91\x82\x15a\x0C\x1BW_\x92a\x11\x89W[P\x81\x81\x03a\x11tWPP\x90a\x11ca\x11h\x92a\x11Q\x83a\x15(V[`\x05\x81\x11\x15a\x11kW\x92[6\x91a\x10XV[a\x15\xD5V[\x90V[P`\x05\x92a\x11\\V[cR\xFA\xAE\xB7`\xE1\x1B_R`\x04R`$R`D_\xFD[\x90\x91P` \x81=` \x11a\x11\xB5W[\x81a\x11\xA5` \x93\x83a\x0F\xACV[\x81\x01\x03\x12a\x01\\WQ\x90_a\x116V[=\x91Pa\x11\x98V[PPP_\x90V[`\x01`\x01`\xA0\x1B\x03\x90\x81\x16\x90\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x16\x81\x81\x03a\x11\xFDWPPV[c\x1E\xF7\xE7w`\xE1\x1B_R`\x04R`$R`D_\xFD[`\x01`\x01`\xA0\x1B\x03\x90\x91\x16\x81R`@` \x82\x01\x81\x90Ra\x11h\x92\x91\x01\x90a\x0F\x88V[\x90\x81;\x15a\x13CW_\x80`@Q` \x81\x01\x90c\x83\xE4\xFB\xCD`\xE0\x1B\x82R`\x04\x81Ra\x12_`$\x82a\x0F\xACV[Q\x90\x85Z\xFA=\x15a\x13;W=\x90a\x12u\x82a\x0F\xE2V[\x91a\x12\x83`@Q\x93\x84a\x0F\xACV[\x82R=_` \x84\x01>[\x15a\x13\x1DW` \x81Q\x03a\x12\xFFW\x80Q` \x82\x81\x01\x91\x83\x01\x83\x90\x03\x12a\x01\\WQ`\x01\x81\x03a\x12\xD3Wb\xFCO\r`\xE1\x1B_\x90\x81R`\x01`\x01`\xA0\x1B\x03\x85\x16`\x04R`$\x90\xFD[\x92\x90\x91\x92a\x12\xDFWPPV[a\x12\xFB`@Q\x92\x83\x92c\"5\x0F{`\xE2\x1B\x84R`\x04\x84\x01a\x12\x12V[\x03\x90\xFD[`@Qc\"5\x0F{`\xE2\x1B\x81R\x90\x81\x90a\x12\xFB\x90\x85`\x04\x84\x01a\x12\x12V[`@Qc\xEA\x96\x99\xE7`\xE0\x1B\x81R\x90\x81\x90a\x12\xFB\x90\x85`\x04\x84\x01a\x12\x12V[``\x90a\x12\x8DV[PcJ\x8E\x84\xB3`\xE0\x1B_\x90\x81R`\x01`\x01`\xA0\x1B\x03\x91\x90\x91\x16`\x04R`$\x90\xFD[\x7F\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x80\x15\x15\x90\x81a\x13\x92WP\x90V[\x90P_T_R`\x0C` R`@_ `\x05T_R` R`@_ T\x14\x90V[Q\x90\x81\x15\x15\x82\x03a\x01\\WV[Q\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x16\x82\x03a\x01\\WV[`@Qc\x01bw\xBB`\xE2\x1B\x81R\x90a\x01\0\x90\x82\x90`\x04\x90\x82\x90`\x01`\x01`\xA0\x1B\x03\x16Z\xFA\x90\x81\x15a\x0C\x1BW_\x91a\x14gW[P\x80Q`\x07\x81\x10\x15a\x14SW`\x02\x03a\x14,W`\x80``\x82\x01Q\x91\x01Q`\x01\x92_\x92\x91\x90V[Q`\x07\x81\x10\x15a\x14SW`\x03\x03a\x14IW`\x01\x90`\x01\x90_\x90_\x90V[_\x90_\x90_\x90_\x90V[cNH{q`\xE0\x1B_R`!`\x04R`$_\xFD[\x90Pa\x01\0\x81=\x82\x11a\x15 W[\x81a\x14\x83a\x01\0\x93\x83a\x0F\xACV[\x81\x01\x03\x12a\x01\\W`@Q\x90a\x01\0\x82\x01\x82\x81\x10g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11\x17a\x0F\xCEW`@R\x80Q`\x07\x81\x10\x15a\x01\\Wa\x15\x15\x91`\xE0\x91\x84Ra\x14\xCA` \x82\x01a\x13\xB2V[` \x85\x01Ra\x14\xDB`@\x82\x01a\x13\xB2V[`@\x85\x01R``\x81\x01Q``\x85\x01R`\x80\x81\x01Q`\x80\x85\x01R`\xA0\x81\x01Q`\xA0\x85\x01Ra\x15\n`\xC0\x82\x01a\x13\xBFV[`\xC0\x85\x01R\x01a\x13\xBFV[`\xE0\x82\x01R_a\x14\x06V[=\x91Pa\x14uV[\x80a\x152WP_\x90V[_\x19\x81\x01\x90\x81\x11a\x10)Wa\x15F\x90a\x18\xDBV[a\x01\0\x03a\x01\0\x81\x11a\x10)W\x90V[g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x81\x11a\x0F\xCEW`\x05\x1B` \x01\x90V[\x90a\x15x\x82a\x15VV[a\x15\x85`@Q\x91\x82a\x0F\xACV[\x82\x81R\x80\x92a\x15\x96`\x1F\x19\x91a\x15VV[\x01\x90` 6\x91\x017V[\x80Q\x15a\x15\xADW` \x01\x90V[cNH{q`\xE0\x1B_R`2`\x04R`$_\xFD[\x80Q\x82\x10\x15a\x15\xADW` \x91`\x05\x1B\x01\x01\x90V[`@\x82\x11a\x18\xC3W\x80Q`\x01\x83\x1B\x80\x82\x11a\x18\xAEWPP\x81`\x05\x11a\x18\x96W`\x04\x19\x82\x01\x82\x81\x11a\x10)W`\x01\x81\x1B\x91`\x03\x19\x84\x01\x80`\x01\x11a\x10)Wa\x16\x1B\x90a\x15nV[\x93a\x16&` a\x0F\xE2V[\x92a\x164`@Q\x94\x85a\x0F\xACV[` \x84Ra\x16B` a\x0F\xE2V[` \x85\x01\x94\x90`\x1F\x19\x016\x867Q` \x94\x85\x91\x82\x91\x90\x80\x83\x11a\x18PWP\x90P [\x80a\x16n\x88a\x15\xA0V[R`\x01\x90[\x82\x82\x11\x15a\x18/WPP\x82Q\x15a\x18!WP`\x02\x19\x01\x80`\x02\x11a\x10)Wa\x16\x9D\x90\x94\x93\x94a\x15nV[\x93_\x93\x84[\x82\x81\x10a\x16\xD6WPPPPP`\x01\x81\x03a\x16\xC4WPa\x16\xC0\x90a\x15\xA0V[Q\x90V[c_}\x03\x11`\xE0\x1B_R`\x04R`$_\xFD[\x83Q\x81`\x05\x1B\x10_\x14a\x17\xE7W\x80`\x05\x1B\x90\x80\x82\x04\x86\x14\x81\x15\x17\x15a\x10)W\x85\x82\x01\x91\x82\x81\x11a\x10)W\x86\x80\x91a\x17)\x94\x88Q\x80\x91\x11\x15_\x14a\x17\x94WP\x87\x01\x01 [a\x17#\x88\x8Aa\x15\xC1V[Ra\x10=V[\x91a\x174\x83\x96a\x10=V[\x95[`\x01\x81\x16\x15a\x17FWP\x91a\x16\xA2V[\x95_\x19\x81\x01\x90\x80\x82\x11a\x10)Wa\x17]\x82\x8Aa\x15\xC1V[Q`\x01\x19\x82\x01\x91\x82\x11a\x10)Wa\x17\x83a\x17\x8A\x91a\x17{\x84\x8Da\x15\xC1V[Q`\x02a\x1BdV[\x91\x8Aa\x15\xC1V[R\x95`\x01\x1Ca\x176V[\x90\x82a\x17\x9F\x81a\x0F\xE2V[\x92a\x17\xAD`@Q\x94\x85a\x0F\xACV[\x81\x84R`\x1F\x19a\x17\xBC\x83a\x0F\xE2V[\x016\x83\x86\x017\x80\x83\x10a\x17\xD4W[PPP\x01 a\x17\x19V[\x82\x90\x03\x91\x8A\x01\x01\x83\x83\x01^_\x82\x81a\x17\xCAV[\x91a\x174a\x18\x18a\x17\xF7\x85a\x1A\x13V[\x94a\x18\x02\x86\x86a\x15\xC1V[Qa\x18\r\x8A\x8Ca\x15\xC1V[R`\x01\x86\x1B\x90a\x10KV[\x80\x94\x1C\x96a\x10=V[\x93PPPPa\x16\xC0\x91a\x15\xC1V[a\x18>\x81a\x18J\x92`\x02a\x1BdV[\x91\x82a\x17#\x82\x8Ba\x15\xC1V[\x90a\x16sV[a\x18Y\x83a\x0F\xE2V[\x91a\x18g`@Q\x93\x84a\x0F\xACV[\x83\x83R`\x1F\x19a\x18v\x85a\x0F\xE2V[\x016\x85\x85\x017\x81a\x18\x8BW[PP\x01 a\x16dV[\x83\x83\x01^_\x80a\x18\x82V[PcC\x15\xBD\t`\xE1\x1B_R`\x04R`\x05`$R`D_\xFD[c\x11PX\xCB`\xE2\x1B_R`\x04R`$R`D_\xFD[Pc\r s%`\xE1\x1B_R`\x04R`@`$R`D_\xFD[\x90_\x91\x80\x15a\x1A\x0BWo\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x19\x81\x16\x15a\x19\xF6W[`\x01`\x01`\xC0\x1B\x03\x19\x81\x16\x15a\x19\xE1W[`\x01`\x01`\xE0\x1B\x03\x19\x81\x16\x15a\x19\xCCW[`\x01`\x01`\xF0\x1B\x03\x19\x81\x16\x15a\x19\xB7W[`\x01`\x01`\xF8\x1B\x03\x19\x81\x16\x15a\x19\xA2W[`\x0F`\xFC\x1B\x81\x16\x15a\x19\x8DW[`\x03`\xFE\x1B\x81\x16\x15a\x19xW[`\x01`\xFF\x1B\x16\x15a\x19iWV[\x90`\x01\x81\x01\x80\x91\x11a\x10)W\x90V[\x91`\x02\x81\x01\x80\x91\x11a\x10)W\x91`\x02\x1Ba\x19\\V[\x91`\x04\x81\x01\x80\x91\x11a\x10)W\x91`\x04\x1Ba\x19OV[\x91`\x08\x81\x01\x80\x91\x11a\x10)W\x91`\x08\x1Ba\x19BV[\x91`\x10\x81\x01\x80\x91\x11a\x10)W\x91`\x10\x1Ba\x191V[\x91` \x81\x01\x80\x91\x11a\x10)W\x91` \x1Ba\x19 V[\x91`@\x81\x01\x80\x91\x11a\x10)W\x91`@\x1Ba\x19\x0FV[\x91`\x80\x81\x01\x80\x91\x11a\x10)W\x91`\x80\x1Ba\x18\xFEV[Pa\x01\0\x91PV[\x80a\x1A\x1FWPa\x01\0\x90V[_\x19\x81\x01\x81\x81\x11a\x10)Wa\x15F\x91\x19\x16a\x18\xDBV[\x905\x90`>\x19\x816\x03\x01\x82\x12\x15a\x01\\W\x01\x90V[\x90\x92\x91\x92` \x82\x01\x92`;a\x1A_\x85\x85a\x1B.V[\x90P\x03a\x1B\x1FWa\x1Ayg\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x94\x84a\x1B.V[\x94\x90\x95\x16\x925`@Q` \x81\x01\x90\x82\x82R` \x81Ra\x1A\x99`@\x82a\x0F\xACV[Q\x90 \x92\x84\x86\x1Ca\x1B\x08W_\x93[\x86\x85\x10\x15a\x1A\xE9W\x84`\x05\x1B\x88\x015\x90`\x01\x87\x87\x1C\x16\x15_\x14a\x1A\xD8W_R` R`\x01`@_ [\x94\x01\x93a\x1A\xA7V[\x90_R` R`\x01`@_ a\x1A\xD0V[\x94P\x92P\x93P\x93P\x03a\x1A\xF9W\x90V[cC\xAD\xCC\xD1`\xE0\x1B_R`\x04_\xFD[\x85\x85ci{\x8By`\xE0\x1B_R`\x04R`$R`D_\xFD[c\x7Fi\xA6i`\xE0\x1B_R`\x04_\xFD[\x905\x90`\x1E\x19\x816\x03\x01\x82\x12\x15a\x01\\W\x01\x805\x90g\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x82\x11a\x01\\W` \x01\x91\x81`\x05\x1B6\x03\x83\x13a\x01\\WV[`\x02\x14a\x1B\x7FWcNH{q`\xE0\x1B_R`Q`\x04R`$_\xFD[_R` R`@_ \x90V\xFE\xA2dipfsX\"\x12 \x14\x1E\xF1\xD1$\x0B(w\xB3\x92P\x83fy2\xF1\xCC\xE7\xD4\x18\xD4\x04\x06;a\x0C.\xB3*DX\x14dsolcC\0\x08&\x003",
    );
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**```solidity
struct LeafProof { bytes32 dataBlock; bytes32[] siblings; }
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct LeafProof {
        #[allow(missing_docs)]
        pub dataBlock: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub siblings: alloy::sol_types::private::Vec<
            alloy::sol_types::private::FixedBytes<32>,
        >,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::FixedBytes<32>,
            alloy::sol_types::sol_data::Array<alloy::sol_types::sol_data::FixedBytes<32>>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::FixedBytes<32>,
            alloy::sol_types::private::Vec<alloy::sol_types::private::FixedBytes<32>>,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<LeafProof> for UnderlyingRustTuple<'_> {
            fn from(value: LeafProof) -> Self {
                (value.dataBlock, value.siblings)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for LeafProof {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    dataBlock: tuple.0,
                    siblings: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for LeafProof {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Self> for LeafProof {
            #[inline]
            fn stv_to_tokens(&self) -> <Self as alloy_sol_types::SolType>::Token<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.dataBlock),
                    <alloy::sol_types::sol_data::Array<
                        alloy::sol_types::sol_data::FixedBytes<32>,
                    > as alloy_sol_types::SolType>::tokenize(&self.siblings),
                )
            }
            #[inline]
            fn stv_abi_encoded_size(&self) -> usize {
                if let Some(size) = <Self as alloy_sol_types::SolType>::ENCODED_SIZE {
                    return size;
                }
                let tuple = <UnderlyingRustTuple<
                    '_,
                > as ::core::convert::From<Self>>::from(self.clone());
                <UnderlyingSolTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_encoded_size(&tuple)
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <Self as alloy_sol_types::SolStruct>::eip712_hash_struct(self)
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                let tuple = <UnderlyingRustTuple<
                    '_,
                > as ::core::convert::From<Self>>::from(self.clone());
                <UnderlyingSolTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_encode_packed_to(&tuple, out)
            }
            #[inline]
            fn stv_abi_packed_encoded_size(&self) -> usize {
                if let Some(size) = <Self as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE {
                    return size;
                }
                let tuple = <UnderlyingRustTuple<
                    '_,
                > as ::core::convert::From<Self>>::from(self.clone());
                <UnderlyingSolTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_packed_encoded_size(&tuple)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for LeafProof {
            type RustType = Self;
            type Token<'a> = <UnderlyingSolTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = <Self as alloy_sol_types::SolStruct>::NAME;
            const ENCODED_SIZE: Option<usize> = <UnderlyingSolTuple<
                '_,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: Option<usize> = <UnderlyingSolTuple<
                '_,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                <UnderlyingSolTuple<'_> as alloy_sol_types::SolType>::valid_token(token)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                let tuple = <UnderlyingSolTuple<
                    '_,
                > as alloy_sol_types::SolType>::detokenize(token);
                <Self as ::core::convert::From<UnderlyingRustTuple<'_>>>::from(tuple)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolStruct for LeafProof {
            const NAME: &'static str = "LeafProof";
            #[inline]
            fn eip712_root_type() -> alloy_sol_types::private::Cow<'static, str> {
                alloy_sol_types::private::Cow::Borrowed(
                    "LeafProof(bytes32 dataBlock,bytes32[] siblings)",
                )
            }
            #[inline]
            fn eip712_components() -> alloy_sol_types::private::Vec<
                alloy_sol_types::private::Cow<'static, str>,
            > {
                alloy_sol_types::private::Vec::new()
            }
            #[inline]
            fn eip712_encode_type() -> alloy_sol_types::private::Cow<'static, str> {
                <Self as alloy_sol_types::SolStruct>::eip712_root_type()
            }
            #[inline]
            fn eip712_encode_data(&self) -> alloy_sol_types::private::Vec<u8> {
                [
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::eip712_data_word(&self.dataBlock)
                        .0,
                    <alloy::sol_types::sol_data::Array<
                        alloy::sol_types::sol_data::FixedBytes<32>,
                    > as alloy_sol_types::SolType>::eip712_data_word(&self.siblings)
                        .0,
                ]
                    .concat()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for LeafProof {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                0usize
                    + <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.dataBlock,
                    )
                    + <alloy::sol_types::sol_data::Array<
                        alloy::sol_types::sol_data::FixedBytes<32>,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.siblings,
                    )
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                out.reserve(
                    <Self as alloy_sol_types::EventTopic>::topic_preimage_length(rust),
                );
                <alloy::sol_types::sol_data::FixedBytes<
                    32,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.dataBlock,
                    out,
                );
                <alloy::sol_types::sol_data::Array<
                    alloy::sol_types::sol_data::FixedBytes<32>,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.siblings,
                    out,
                );
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                let mut out = alloy_sol_types::private::Vec::new();
                <Self as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    rust,
                    &mut out,
                );
                alloy_sol_types::abi::token::WordToken(
                    alloy_sol_types::private::keccak256(out),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**```solidity
struct MachineValidityProof { LeafProof iflagsYProof; LeafProof htifTohostProof; LeafProof txBufferProof; }
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct MachineValidityProof {
        #[allow(missing_docs)]
        pub iflagsYProof: <LeafProof as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub htifTohostProof: <LeafProof as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub txBufferProof: <LeafProof as alloy::sol_types::SolType>::RustType,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (LeafProof, LeafProof, LeafProof);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            <LeafProof as alloy::sol_types::SolType>::RustType,
            <LeafProof as alloy::sol_types::SolType>::RustType,
            <LeafProof as alloy::sol_types::SolType>::RustType,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<MachineValidityProof> for UnderlyingRustTuple<'_> {
            fn from(value: MachineValidityProof) -> Self {
                (value.iflagsYProof, value.htifTohostProof, value.txBufferProof)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for MachineValidityProof {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    iflagsYProof: tuple.0,
                    htifTohostProof: tuple.1,
                    txBufferProof: tuple.2,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for MachineValidityProof {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Self> for MachineValidityProof {
            #[inline]
            fn stv_to_tokens(&self) -> <Self as alloy_sol_types::SolType>::Token<'_> {
                (
                    <LeafProof as alloy_sol_types::SolType>::tokenize(
                        &self.iflagsYProof,
                    ),
                    <LeafProof as alloy_sol_types::SolType>::tokenize(
                        &self.htifTohostProof,
                    ),
                    <LeafProof as alloy_sol_types::SolType>::tokenize(
                        &self.txBufferProof,
                    ),
                )
            }
            #[inline]
            fn stv_abi_encoded_size(&self) -> usize {
                if let Some(size) = <Self as alloy_sol_types::SolType>::ENCODED_SIZE {
                    return size;
                }
                let tuple = <UnderlyingRustTuple<
                    '_,
                > as ::core::convert::From<Self>>::from(self.clone());
                <UnderlyingSolTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_encoded_size(&tuple)
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <Self as alloy_sol_types::SolStruct>::eip712_hash_struct(self)
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                let tuple = <UnderlyingRustTuple<
                    '_,
                > as ::core::convert::From<Self>>::from(self.clone());
                <UnderlyingSolTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_encode_packed_to(&tuple, out)
            }
            #[inline]
            fn stv_abi_packed_encoded_size(&self) -> usize {
                if let Some(size) = <Self as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE {
                    return size;
                }
                let tuple = <UnderlyingRustTuple<
                    '_,
                > as ::core::convert::From<Self>>::from(self.clone());
                <UnderlyingSolTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_packed_encoded_size(&tuple)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for MachineValidityProof {
            type RustType = Self;
            type Token<'a> = <UnderlyingSolTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = <Self as alloy_sol_types::SolStruct>::NAME;
            const ENCODED_SIZE: Option<usize> = <UnderlyingSolTuple<
                '_,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: Option<usize> = <UnderlyingSolTuple<
                '_,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                <UnderlyingSolTuple<'_> as alloy_sol_types::SolType>::valid_token(token)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                let tuple = <UnderlyingSolTuple<
                    '_,
                > as alloy_sol_types::SolType>::detokenize(token);
                <Self as ::core::convert::From<UnderlyingRustTuple<'_>>>::from(tuple)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolStruct for MachineValidityProof {
            const NAME: &'static str = "MachineValidityProof";
            #[inline]
            fn eip712_root_type() -> alloy_sol_types::private::Cow<'static, str> {
                alloy_sol_types::private::Cow::Borrowed(
                    "MachineValidityProof(LeafProof iflagsYProof,LeafProof htifTohostProof,LeafProof txBufferProof)",
                )
            }
            #[inline]
            fn eip712_components() -> alloy_sol_types::private::Vec<
                alloy_sol_types::private::Cow<'static, str>,
            > {
                let mut components = alloy_sol_types::private::Vec::with_capacity(3);
                components
                    .push(<LeafProof as alloy_sol_types::SolStruct>::eip712_root_type());
                components
                    .extend(
                        <LeafProof as alloy_sol_types::SolStruct>::eip712_components(),
                    );
                components
                    .push(<LeafProof as alloy_sol_types::SolStruct>::eip712_root_type());
                components
                    .extend(
                        <LeafProof as alloy_sol_types::SolStruct>::eip712_components(),
                    );
                components
                    .push(<LeafProof as alloy_sol_types::SolStruct>::eip712_root_type());
                components
                    .extend(
                        <LeafProof as alloy_sol_types::SolStruct>::eip712_components(),
                    );
                components
            }
            #[inline]
            fn eip712_encode_data(&self) -> alloy_sol_types::private::Vec<u8> {
                [
                    <LeafProof as alloy_sol_types::SolType>::eip712_data_word(
                            &self.iflagsYProof,
                        )
                        .0,
                    <LeafProof as alloy_sol_types::SolType>::eip712_data_word(
                            &self.htifTohostProof,
                        )
                        .0,
                    <LeafProof as alloy_sol_types::SolType>::eip712_data_word(
                            &self.txBufferProof,
                        )
                        .0,
                ]
                    .concat()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for MachineValidityProof {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                0usize
                    + <LeafProof as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.iflagsYProof,
                    )
                    + <LeafProof as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.htifTohostProof,
                    )
                    + <LeafProof as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.txBufferProof,
                    )
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                out.reserve(
                    <Self as alloy_sol_types::EventTopic>::topic_preimage_length(rust),
                );
                <LeafProof as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.iflagsYProof,
                    out,
                );
                <LeafProof as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.htifTohostProof,
                    out,
                );
                <LeafProof as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.txBufferProof,
                    out,
                );
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                let mut out = alloy_sol_types::private::Vec::new();
                <Self as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    rust,
                    &mut out,
                );
                alloy_sol_types::abi::token::WordToken(
                    alloy_sol_types::private::keccak256(out),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `ApplicationForeclosed(address)` and selector `0x01f89e1a`.
```solidity
error ApplicationForeclosed(address appContract);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ApplicationForeclosed {
        #[allow(missing_docs)]
        pub appContract: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<ApplicationForeclosed> for UnderlyingRustTuple<'_> {
            fn from(value: ApplicationForeclosed) -> Self {
                (value.appContract,)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for ApplicationForeclosed {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self { appContract: tuple.0 }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for ApplicationForeclosed {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ApplicationForeclosed(address)";
            const SELECTOR: [u8; 4] = [1u8, 248u8, 158u8, 26u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.appContract,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `ApplicationMismatch(address,address)` and selector `0x3defceee`.
```solidity
error ApplicationMismatch(address expected, address received);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ApplicationMismatch {
        #[allow(missing_docs)]
        pub expected: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub received: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Address,
            alloy::sol_types::sol_data::Address,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::Address,
            alloy::sol_types::private::Address,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<ApplicationMismatch> for UnderlyingRustTuple<'_> {
            fn from(value: ApplicationMismatch) -> Self {
                (value.expected, value.received)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for ApplicationMismatch {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    expected: tuple.0,
                    received: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for ApplicationMismatch {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ApplicationMismatch(address,address)";
            const SELECTOR: [u8; 4] = [61u8, 239u8, 206u8, 238u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.expected,
                    ),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.received,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `ApplicationNotDeployed(address)` and selector `0x4a8e84b3`.
```solidity
error ApplicationNotDeployed(address appContract);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ApplicationNotDeployed {
        #[allow(missing_docs)]
        pub appContract: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<ApplicationNotDeployed> for UnderlyingRustTuple<'_> {
            fn from(value: ApplicationNotDeployed) -> Self {
                (value.appContract,)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for ApplicationNotDeployed {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self { appContract: tuple.0 }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for ApplicationNotDeployed {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ApplicationNotDeployed(address)";
            const SELECTOR: [u8; 4] = [74u8, 142u8, 132u8, 179u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.appContract,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `ApplicationReverted(address,bytes)` and selector `0xea9699e7`.
```solidity
error ApplicationReverted(address appContract, bytes error);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ApplicationReverted {
        #[allow(missing_docs)]
        pub appContract: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub error: alloy::sol_types::private::Bytes,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Address,
            alloy::sol_types::sol_data::Bytes,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::Address,
            alloy::sol_types::private::Bytes,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<ApplicationReverted> for UnderlyingRustTuple<'_> {
            fn from(value: ApplicationReverted) -> Self {
                (value.appContract, value.error)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for ApplicationReverted {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    appContract: tuple.0,
                    error: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for ApplicationReverted {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ApplicationReverted(address,bytes)";
            const SELECTOR: [u8; 4] = [234u8, 150u8, 153u8, 231u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.appContract,
                    ),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.error,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `CallerIsNotSentry(address)` and selector `0x6b88b6b2`.
```solidity
error CallerIsNotSentry(address caller);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct CallerIsNotSentry {
        #[allow(missing_docs)]
        pub caller: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<CallerIsNotSentry> for UnderlyingRustTuple<'_> {
            fn from(value: CallerIsNotSentry) -> Self {
                (value.caller,)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for CallerIsNotSentry {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self { caller: tuple.0 }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for CallerIsNotSentry {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "CallerIsNotSentry(address)";
            const SELECTOR: [u8; 4] = [107u8, 136u8, 182u8, 178u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.caller,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `CallerIsNotSentryManager(address)` and selector `0x7e5cc62f`.
```solidity
error CallerIsNotSentryManager(address caller);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct CallerIsNotSentryManager {
        #[allow(missing_docs)]
        pub caller: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<CallerIsNotSentryManager>
        for UnderlyingRustTuple<'_> {
            fn from(value: CallerIsNotSentryManager) -> Self {
                (value.caller,)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for CallerIsNotSentryManager {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self { caller: tuple.0 }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for CallerIsNotSentryManager {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "CallerIsNotSentryManager(address)";
            const SELECTOR: [u8; 4] = [126u8, 92u8, 198u8, 47u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.caller,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `CannotRotateNonSentry(address)` and selector `0x704f598b`.
```solidity
error CannotRotateNonSentry(address nonSentry);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct CannotRotateNonSentry {
        #[allow(missing_docs)]
        pub nonSentry: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<CannotRotateNonSentry> for UnderlyingRustTuple<'_> {
            fn from(value: CannotRotateNonSentry) -> Self {
                (value.nonSentry,)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for CannotRotateNonSentry {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self { nonSentry: tuple.0 }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for CannotRotateNonSentry {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "CannotRotateNonSentry(address)";
            const SELECTOR: [u8; 4] = [112u8, 79u8, 89u8, 139u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.nonSentry,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `ClaimStagingPeriodNotOverYet(uint256,uint256)` and selector `0xd9943d94`.
```solidity
error ClaimStagingPeriodNotOverYet(uint256 numberOfBlocksAfterStaging, uint256 claimStagingPeriod);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ClaimStagingPeriodNotOverYet {
        #[allow(missing_docs)]
        pub numberOfBlocksAfterStaging: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub claimStagingPeriod: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Uint<256>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::primitives::aliases::U256,
            alloy::sol_types::private::primitives::aliases::U256,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<ClaimStagingPeriodNotOverYet>
        for UnderlyingRustTuple<'_> {
            fn from(value: ClaimStagingPeriodNotOverYet) -> Self {
                (value.numberOfBlocksAfterStaging, value.claimStagingPeriod)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for ClaimStagingPeriodNotOverYet {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    numberOfBlocksAfterStaging: tuple.0,
                    claimStagingPeriod: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for ClaimStagingPeriodNotOverYet {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ClaimStagingPeriodNotOverYet(uint256,uint256)";
            const SELECTOR: [u8; 4] = [217u8, 148u8, 61u8, 148u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(
                        &self.numberOfBlocksAfterStaging,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.claimStagingPeriod),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `DataBlockTooLarge(uint256,uint256)` and selector `0x8013d145`.
```solidity
error DataBlockTooLarge(uint256 log2DataBlockSize, uint256 maxLog2DataBlockSize);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct DataBlockTooLarge {
        #[allow(missing_docs)]
        pub log2DataBlockSize: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub maxLog2DataBlockSize: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Uint<256>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::primitives::aliases::U256,
            alloy::sol_types::private::primitives::aliases::U256,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<DataBlockTooLarge> for UnderlyingRustTuple<'_> {
            fn from(value: DataBlockTooLarge) -> Self {
                (value.log2DataBlockSize, value.maxLog2DataBlockSize)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for DataBlockTooLarge {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    log2DataBlockSize: tuple.0,
                    maxLog2DataBlockSize: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for DataBlockTooLarge {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "DataBlockTooLarge(uint256,uint256)";
            const SELECTOR: [u8; 4] = [128u8, 19u8, 209u8, 69u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.log2DataBlockSize),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.maxLog2DataBlockSize),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `DriveSmallerThanData(uint256,uint256)` and selector `0x4541632c`.
```solidity
error DriveSmallerThanData(uint256 driveSize, uint256 dataSize);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct DriveSmallerThanData {
        #[allow(missing_docs)]
        pub driveSize: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub dataSize: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Uint<256>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::primitives::aliases::U256,
            alloy::sol_types::private::primitives::aliases::U256,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<DriveSmallerThanData> for UnderlyingRustTuple<'_> {
            fn from(value: DriveSmallerThanData) -> Self {
                (value.driveSize, value.dataSize)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for DriveSmallerThanData {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    driveSize: tuple.0,
                    dataSize: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for DriveSmallerThanData {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "DriveSmallerThanData(uint256,uint256)";
            const SELECTOR: [u8; 4] = [69u8, 65u8, 99u8, 44u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.driveSize),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.dataSize),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `DriveSmallerThanDataBlock(uint256,uint256)` and selector `0x862b7a12`.
```solidity
error DriveSmallerThanDataBlock(uint256 log2DriveSize, uint256 log2DataBlockSize);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct DriveSmallerThanDataBlock {
        #[allow(missing_docs)]
        pub log2DriveSize: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub log2DataBlockSize: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Uint<256>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::primitives::aliases::U256,
            alloy::sol_types::private::primitives::aliases::U256,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<DriveSmallerThanDataBlock>
        for UnderlyingRustTuple<'_> {
            fn from(value: DriveSmallerThanDataBlock) -> Self {
                (value.log2DriveSize, value.log2DataBlockSize)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for DriveSmallerThanDataBlock {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    log2DriveSize: tuple.0,
                    log2DataBlockSize: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for DriveSmallerThanDataBlock {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "DriveSmallerThanDataBlock(uint256,uint256)";
            const SELECTOR: [u8; 4] = [134u8, 43u8, 122u8, 18u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.log2DriveSize),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.log2DataBlockSize),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `DriveTooLarge(uint256,uint256)` and selector `0x1a40e64a`.
```solidity
error DriveTooLarge(uint256 log2DriveSize, uint256 maxLog2DriveSize);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct DriveTooLarge {
        #[allow(missing_docs)]
        pub log2DriveSize: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub maxLog2DriveSize: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Uint<256>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::primitives::aliases::U256,
            alloy::sol_types::private::primitives::aliases::U256,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<DriveTooLarge> for UnderlyingRustTuple<'_> {
            fn from(value: DriveTooLarge) -> Self {
                (value.log2DriveSize, value.maxLog2DriveSize)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for DriveTooLarge {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    log2DriveSize: tuple.0,
                    maxLog2DriveSize: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for DriveTooLarge {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "DriveTooLarge(uint256,uint256)";
            const SELECTOR: [u8; 4] = [26u8, 64u8, 230u8, 74u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.log2DriveSize),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.maxLog2DriveSize),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `DuplicatedSentryAddress(uint256,address)` and selector `0x3c15c063`.
```solidity
error DuplicatedSentryAddress(uint256 sentryId, address sentry);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct DuplicatedSentryAddress {
        #[allow(missing_docs)]
        pub sentryId: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub sentry: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Address,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::primitives::aliases::U256,
            alloy::sol_types::private::Address,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<DuplicatedSentryAddress> for UnderlyingRustTuple<'_> {
            fn from(value: DuplicatedSentryAddress) -> Self {
                (value.sentryId, value.sentry)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for DuplicatedSentryAddress {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    sentryId: tuple.0,
                    sentry: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for DuplicatedSentryAddress {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "DuplicatedSentryAddress(uint256,address)";
            const SELECTOR: [u8; 4] = [60u8, 21u8, 192u8, 99u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.sentryId),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.sentry,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `IllformedApplicationReturnData(address,bytes)` and selector `0x88d43dec`.
```solidity
error IllformedApplicationReturnData(address appContract, bytes data);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct IllformedApplicationReturnData {
        #[allow(missing_docs)]
        pub appContract: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub data: alloy::sol_types::private::Bytes,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Address,
            alloy::sol_types::sol_data::Bytes,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::Address,
            alloy::sol_types::private::Bytes,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<IllformedApplicationReturnData>
        for UnderlyingRustTuple<'_> {
            fn from(value: IllformedApplicationReturnData) -> Self {
                (value.appContract, value.data)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for IllformedApplicationReturnData {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    appContract: tuple.0,
                    data: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for IllformedApplicationReturnData {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "IllformedApplicationReturnData(address,bytes)";
            const SELECTOR: [u8; 4] = [136u8, 212u8, 61u8, 236u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.appContract,
                    ),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.data,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `IncorrectEpochNumber(uint256,uint256)` and selector `0x09935952`.
```solidity
error IncorrectEpochNumber(uint256 received, uint256 actual);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct IncorrectEpochNumber {
        #[allow(missing_docs)]
        pub received: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub actual: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Uint<256>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::primitives::aliases::U256,
            alloy::sol_types::private::primitives::aliases::U256,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<IncorrectEpochNumber> for UnderlyingRustTuple<'_> {
            fn from(value: IncorrectEpochNumber) -> Self {
                (value.received, value.actual)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for IncorrectEpochNumber {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    received: tuple.0,
                    actual: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for IncorrectEpochNumber {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "IncorrectEpochNumber(uint256,uint256)";
            const SELECTOR: [u8; 4] = [9u8, 147u8, 89u8, 82u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.received),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.actual),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `InputBoxNotDeployed(address)` and selector `0xc78c5c85`.
```solidity
error InputBoxNotDeployed(address inputBox);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InputBoxNotDeployed {
        #[allow(missing_docs)]
        pub inputBox: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<InputBoxNotDeployed> for UnderlyingRustTuple<'_> {
            fn from(value: InputBoxNotDeployed) -> Self {
                (value.inputBox,)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InputBoxNotDeployed {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self { inputBox: tuple.0 }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InputBoxNotDeployed {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InputBoxNotDeployed(address)";
            const SELECTOR: [u8; 4] = [199u8, 140u8, 92u8, 133u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.inputBox,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `InputHashMismatch(bytes32,bytes32)` and selector `0xa5f55d6e`.
```solidity
error InputHashMismatch(bytes32 fromReceivedInput, bytes32 fromInputBox);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InputHashMismatch {
        #[allow(missing_docs)]
        pub fromReceivedInput: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub fromInputBox: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::FixedBytes<32>,
            alloy::sol_types::sol_data::FixedBytes<32>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::FixedBytes<32>,
            alloy::sol_types::private::FixedBytes<32>,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<InputHashMismatch> for UnderlyingRustTuple<'_> {
            fn from(value: InputHashMismatch) -> Self {
                (value.fromReceivedInput, value.fromInputBox)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InputHashMismatch {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    fromReceivedInput: tuple.0,
                    fromInputBox: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InputHashMismatch {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InputHashMismatch(bytes32,bytes32)";
            const SELECTOR: [u8; 4] = [165u8, 245u8, 93u8, 110u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.fromReceivedInput),
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.fromInputBox),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `InvalidMachineMerkleProof()` and selector `0x43adccd1`.
```solidity
error InvalidMachineMerkleProof();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidMachineMerkleProof;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<InvalidMachineMerkleProof>
        for UnderlyingRustTuple<'_> {
            fn from(value: InvalidMachineMerkleProof) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for InvalidMachineMerkleProof {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidMachineMerkleProof {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidMachineMerkleProof()";
            const SELECTOR: [u8; 4] = [67u8, 173u8, 204u8, 209u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `InvalidNodeIndex(uint256,uint256)` and selector `0x697b8b79`.
```solidity
error InvalidNodeIndex(uint256 nodeIndex, uint256 height);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidNodeIndex {
        #[allow(missing_docs)]
        pub nodeIndex: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub height: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Uint<256>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::primitives::aliases::U256,
            alloy::sol_types::private::primitives::aliases::U256,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<InvalidNodeIndex> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidNodeIndex) -> Self {
                (value.nodeIndex, value.height)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidNodeIndex {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    nodeIndex: tuple.0,
                    height: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidNodeIndex {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidNodeIndex(uint256,uint256)";
            const SELECTOR: [u8; 4] = [105u8, 123u8, 139u8, 121u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.nodeIndex),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.height),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `InvalidPostEpochMachineHtifTohostRegister()` and selector `0x8905b32e`.
```solidity
error InvalidPostEpochMachineHtifTohostRegister();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidPostEpochMachineHtifTohostRegister;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<InvalidPostEpochMachineHtifTohostRegister>
        for UnderlyingRustTuple<'_> {
            fn from(value: InvalidPostEpochMachineHtifTohostRegister) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for InvalidPostEpochMachineHtifTohostRegister {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidPostEpochMachineHtifTohostRegister {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidPostEpochMachineHtifTohostRegister()";
            const SELECTOR: [u8; 4] = [137u8, 5u8, 179u8, 46u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `InvalidPostEpochMachineIflagsYRegister()` and selector `0x7ee96bc5`.
```solidity
error InvalidPostEpochMachineIflagsYRegister();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidPostEpochMachineIflagsYRegister;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<InvalidPostEpochMachineIflagsYRegister>
        for UnderlyingRustTuple<'_> {
            fn from(value: InvalidPostEpochMachineIflagsYRegister) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for InvalidPostEpochMachineIflagsYRegister {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidPostEpochMachineIflagsYRegister {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidPostEpochMachineIflagsYRegister()";
            const SELECTOR: [u8; 4] = [126u8, 233u8, 107u8, 197u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `InvalidSiblingsArrayLength()` and selector `0x7f69a669`.
```solidity
error InvalidSiblingsArrayLength();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidSiblingsArrayLength;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<InvalidSiblingsArrayLength>
        for UnderlyingRustTuple<'_> {
            fn from(value: InvalidSiblingsArrayLength) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for InvalidSiblingsArrayLength {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidSiblingsArrayLength {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidSiblingsArrayLength()";
            const SELECTOR: [u8; 4] = [127u8, 105u8, 166u8, 105u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `SentryAlreadyClaimed(uint256,uint256)` and selector `0x8e2b82c9`.
```solidity
error SentryAlreadyClaimed(uint256 epochNumber, uint256 sentryId);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct SentryAlreadyClaimed {
        #[allow(missing_docs)]
        pub epochNumber: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub sentryId: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Uint<256>,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::primitives::aliases::U256,
            alloy::sol_types::private::primitives::aliases::U256,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<SentryAlreadyClaimed> for UnderlyingRustTuple<'_> {
            fn from(value: SentryAlreadyClaimed) -> Self {
                (value.epochNumber, value.sentryId)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for SentryAlreadyClaimed {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    epochNumber: tuple.0,
                    sentryId: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for SentryAlreadyClaimed {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "SentryAlreadyClaimed(uint256,uint256)";
            const SELECTOR: [u8; 4] = [142u8, 43u8, 130u8, 201u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.epochNumber),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.sentryId),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `TournamentFailedNoWinner()` and selector `0xb3045ef8`.
```solidity
error TournamentFailedNoWinner();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct TournamentFailedNoWinner;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<TournamentFailedNoWinner>
        for UnderlyingRustTuple<'_> {
            fn from(value: TournamentFailedNoWinner) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for TournamentFailedNoWinner {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for TournamentFailedNoWinner {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "TournamentFailedNoWinner()";
            const SELECTOR: [u8; 4] = [179u8, 4u8, 94u8, 248u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `TournamentNotFinishedYet()` and selector `0x770a2e58`.
```solidity
error TournamentNotFinishedYet();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct TournamentNotFinishedYet;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<TournamentNotFinishedYet>
        for UnderlyingRustTuple<'_> {
            fn from(value: TournamentNotFinishedYet) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for TournamentNotFinishedYet {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for TournamentNotFinishedYet {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "TournamentNotFinishedYet()";
            const SELECTOR: [u8; 4] = [119u8, 10u8, 46u8, 88u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `TournamentResultAlreadyStaged()` and selector `0xd9c4bfb9`.
```solidity
error TournamentResultAlreadyStaged();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct TournamentResultAlreadyStaged;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<TournamentResultAlreadyStaged>
        for UnderlyingRustTuple<'_> {
            fn from(value: TournamentResultAlreadyStaged) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for TournamentResultAlreadyStaged {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for TournamentResultAlreadyStaged {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "TournamentResultAlreadyStaged()";
            const SELECTOR: [u8; 4] = [217u8, 196u8, 191u8, 185u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `TournamentResultNotStaged()` and selector `0x9049509a`.
```solidity
error TournamentResultNotStaged();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct TournamentResultNotStaged;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<TournamentResultNotStaged>
        for UnderlyingRustTuple<'_> {
            fn from(value: TournamentResultNotStaged) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for TournamentResultNotStaged {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for TournamentResultNotStaged {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "TournamentResultNotStaged()";
            const SELECTOR: [u8; 4] = [144u8, 73u8, 80u8, 154u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `UnexpectedFinalStackDepth(uint256)` and selector `0x5f7d0311`.
```solidity
error UnexpectedFinalStackDepth(uint256 stackDepth);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct UnexpectedFinalStackDepth {
        #[allow(missing_docs)]
        pub stackDepth: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::primitives::aliases::U256,
        );
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnexpectedFinalStackDepth>
        for UnderlyingRustTuple<'_> {
            fn from(value: UnexpectedFinalStackDepth) -> Self {
                (value.stackDepth,)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for UnexpectedFinalStackDepth {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self { stackDepth: tuple.0 }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for UnexpectedFinalStackDepth {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "UnexpectedFinalStackDepth(uint256)";
            const SELECTOR: [u8; 4] = [95u8, 125u8, 3u8, 17u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.stackDepth),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `ZeroSentryAddress()` and selector `0x394935b5`.
```solidity
error ZeroSentryAddress();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ZeroSentryAddress;
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[doc(hidden)]
        #[allow(dead_code)]
        type UnderlyingSolTuple<'a> = ();
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = ();
        #[cfg(test)]
        #[allow(dead_code, unreachable_patterns)]
        fn _type_assertion(
            _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
        ) {
            match _t {
                alloy_sol_types::private::AssertTypeEq::<
                    <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                >(_) => {}
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<ZeroSentryAddress> for UnderlyingRustTuple<'_> {
            fn from(value: ZeroSentryAddress) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for ZeroSentryAddress {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for ZeroSentryAddress {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ZeroSentryAddress()";
            const SELECTOR: [u8; 4] = [57u8, 73u8, 53u8, 181u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                <Self::Parameters<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Self::new)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `ConsensusCreation(address,address,address)` and selector `0xaf68463e16cb5595a44214bea8d366ecf7cd3410269c50f92c104b50a7829daa`.
```solidity
event ConsensusCreation(address inputBox, address appContract, address tournamentFactory);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct ConsensusCreation {
        #[allow(missing_docs)]
        pub inputBox: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub appContract: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub tournamentFactory: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for ConsensusCreation {
            type DataTuple<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
            );
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (alloy_sol_types::sol_data::FixedBytes<32>,);
            const SIGNATURE: &'static str = "ConsensusCreation(address,address,address)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                175u8, 104u8, 70u8, 62u8, 22u8, 203u8, 85u8, 149u8, 164u8, 66u8, 20u8,
                190u8, 168u8, 211u8, 102u8, 236u8, 247u8, 205u8, 52u8, 16u8, 38u8, 156u8,
                80u8, 249u8, 44u8, 16u8, 75u8, 80u8, 167u8, 130u8, 157u8, 170u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    inputBox: data.0,
                    appContract: data.1,
                    tournamentFactory: data.2,
                }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(
                        alloy_sol_types::Error::invalid_event_signature_hash(
                            Self::SIGNATURE,
                            topics.0,
                            Self::SIGNATURE_HASH,
                        ),
                    );
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.inputBox,
                    ),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.appContract,
                    ),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.tournamentFactory,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (Self::SIGNATURE_HASH.into(),)
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(
                    Self::SIGNATURE_HASH,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for ConsensusCreation {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&ConsensusCreation> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &ConsensusCreation) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `EpochSealed(uint256,uint256,uint256,bytes32,bytes32,address)` and selector `0xa91d0b68c00a132585cc08007b46ff5f0abc622f5286b5701149b33784764ced`.
```solidity
event EpochSealed(uint256 indexed epochNumber, uint256 inputIndexLowerBound, uint256 inputIndexUpperBound, Machine.Hash initialMachineStateHash, bytes32 outputsMerkleRoot, address tournament);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct EpochSealed {
        #[allow(missing_docs)]
        pub epochNumber: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub inputIndexLowerBound: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub inputIndexUpperBound: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub initialMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub outputsMerkleRoot: alloy::sol_types::private::FixedBytes<32>,
        #[allow(missing_docs)]
        pub tournament: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for EpochSealed {
            type DataTuple<'a> = (
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Uint<256>,
                Machine::Hash,
                alloy::sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
            );
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Uint<256>,
            );
            const SIGNATURE: &'static str = "EpochSealed(uint256,uint256,uint256,bytes32,bytes32,address)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                169u8, 29u8, 11u8, 104u8, 192u8, 10u8, 19u8, 37u8, 133u8, 204u8, 8u8,
                0u8, 123u8, 70u8, 255u8, 95u8, 10u8, 188u8, 98u8, 47u8, 82u8, 134u8,
                181u8, 112u8, 17u8, 73u8, 179u8, 55u8, 132u8, 118u8, 76u8, 237u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    epochNumber: topics.1,
                    inputIndexLowerBound: data.0,
                    inputIndexUpperBound: data.1,
                    initialMachineStateHash: data.2,
                    outputsMerkleRoot: data.3,
                    tournament: data.4,
                }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(
                        alloy_sol_types::Error::invalid_event_signature_hash(
                            Self::SIGNATURE,
                            topics.0,
                            Self::SIGNATURE_HASH,
                        ),
                    );
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.inputIndexLowerBound),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.inputIndexUpperBound),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.initialMachineStateHash,
                    ),
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.outputsMerkleRoot),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.tournament,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (Self::SIGNATURE_HASH.into(), self.epochNumber.clone())
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(
                    Self::SIGNATURE_HASH,
                );
                out[1usize] = <alloy::sol_types::sol_data::Uint<
                    256,
                > as alloy_sol_types::EventTopic>::encode_topic(&self.epochNumber);
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for EpochSealed {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&EpochSealed> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &EpochSealed) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `EpochStaged(uint256,bytes32,bytes32)` and selector `0x13bd4fdfe8d8a96c44e1f8c899cde8f2ae549c60b4768631f1a88541f85bec62`.
```solidity
event EpochStaged(uint256 indexed epochNumber, Machine.Hash stagedPostEpochMachineStateHash, bytes32 stagedPostEpochOutputsMerkleRoot);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct EpochStaged {
        #[allow(missing_docs)]
        pub epochNumber: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub stagedPostEpochMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub stagedPostEpochOutputsMerkleRoot: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for EpochStaged {
            type DataTuple<'a> = (
                Machine::Hash,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Uint<256>,
            );
            const SIGNATURE: &'static str = "EpochStaged(uint256,bytes32,bytes32)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                19u8, 189u8, 79u8, 223u8, 232u8, 216u8, 169u8, 108u8, 68u8, 225u8, 248u8,
                200u8, 153u8, 205u8, 232u8, 242u8, 174u8, 84u8, 156u8, 96u8, 180u8,
                118u8, 134u8, 49u8, 241u8, 168u8, 133u8, 65u8, 248u8, 91u8, 236u8, 98u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    epochNumber: topics.1,
                    stagedPostEpochMachineStateHash: data.0,
                    stagedPostEpochOutputsMerkleRoot: data.1,
                }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(
                        alloy_sol_types::Error::invalid_event_signature_hash(
                            Self::SIGNATURE,
                            topics.0,
                            Self::SIGNATURE_HASH,
                        ),
                    );
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                (
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.stagedPostEpochMachineStateHash,
                    ),
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(
                        &self.stagedPostEpochOutputsMerkleRoot,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (Self::SIGNATURE_HASH.into(), self.epochNumber.clone())
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(
                    Self::SIGNATURE_HASH,
                );
                out[1usize] = <alloy::sol_types::sol_data::Uint<
                    256,
                > as alloy_sol_types::EventTopic>::encode_topic(&self.epochNumber);
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for EpochStaged {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&EpochStaged> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &EpochStaged) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `SentryClaim(uint256,uint256,address,bytes32)` and selector `0x0a242da6706fab1ed52cfaf047d4939b8c7acac1fe8ff75d911758adf345bdda`.
```solidity
event SentryClaim(uint256 indexed epochNumber, uint256 indexed sentryId, address indexed sentry, Machine.Hash postEpochMachineStateHash);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct SentryClaim {
        #[allow(missing_docs)]
        pub epochNumber: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub sentryId: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub sentry: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub postEpochMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for SentryClaim {
            type DataTuple<'a> = (Machine::Hash,);
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Address,
            );
            const SIGNATURE: &'static str = "SentryClaim(uint256,uint256,address,bytes32)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                10u8, 36u8, 45u8, 166u8, 112u8, 111u8, 171u8, 30u8, 213u8, 44u8, 250u8,
                240u8, 71u8, 212u8, 147u8, 155u8, 140u8, 122u8, 202u8, 193u8, 254u8,
                143u8, 247u8, 93u8, 145u8, 23u8, 88u8, 173u8, 243u8, 69u8, 189u8, 218u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    epochNumber: topics.1,
                    sentryId: topics.2,
                    sentry: topics.3,
                    postEpochMachineStateHash: data.0,
                }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(
                        alloy_sol_types::Error::invalid_event_signature_hash(
                            Self::SIGNATURE,
                            topics.0,
                            Self::SIGNATURE_HASH,
                        ),
                    );
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                (
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.postEpochMachineStateHash,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (
                    Self::SIGNATURE_HASH.into(),
                    self.epochNumber.clone(),
                    self.sentryId.clone(),
                    self.sentry.clone(),
                )
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(
                    Self::SIGNATURE_HASH,
                );
                out[1usize] = <alloy::sol_types::sol_data::Uint<
                    256,
                > as alloy_sol_types::EventTopic>::encode_topic(&self.epochNumber);
                out[2usize] = <alloy::sol_types::sol_data::Uint<
                    256,
                > as alloy_sol_types::EventTopic>::encode_topic(&self.sentryId);
                out[3usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.sentry,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for SentryClaim {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&SentryClaim> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &SentryClaim) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `SentryRotation(uint256,address,address)` and selector `0x1c5771374c7e30d72546ebada2373852b83c92f2e40da2e8987f059fa732682d`.
```solidity
event SentryRotation(uint256 indexed sentryId, address indexed oldSentry, address indexed newSentry);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct SentryRotation {
        #[allow(missing_docs)]
        pub sentryId: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub oldSentry: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub newSentry: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::SolEvent for SentryRotation {
            type DataTuple<'a> = ();
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
            );
            const SIGNATURE: &'static str = "SentryRotation(uint256,address,address)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                28u8, 87u8, 113u8, 55u8, 76u8, 126u8, 48u8, 215u8, 37u8, 70u8, 235u8,
                173u8, 162u8, 55u8, 56u8, 82u8, 184u8, 60u8, 146u8, 242u8, 228u8, 13u8,
                162u8, 232u8, 152u8, 127u8, 5u8, 159u8, 167u8, 50u8, 104u8, 45u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    sentryId: topics.1,
                    oldSentry: topics.2,
                    newSentry: topics.3,
                }
            }
            #[inline]
            fn check_signature(
                topics: &<Self::TopicList as alloy_sol_types::SolType>::RustType,
            ) -> alloy_sol_types::Result<()> {
                if topics.0 != Self::SIGNATURE_HASH {
                    return Err(
                        alloy_sol_types::Error::invalid_event_signature_hash(
                            Self::SIGNATURE,
                            topics.0,
                            Self::SIGNATURE_HASH,
                        ),
                    );
                }
                Ok(())
            }
            #[inline]
            fn tokenize_body(&self) -> Self::DataToken<'_> {
                ()
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (
                    Self::SIGNATURE_HASH.into(),
                    self.sentryId.clone(),
                    self.oldSentry.clone(),
                    self.newSentry.clone(),
                )
            }
            #[inline]
            fn encode_topics_raw(
                &self,
                out: &mut [alloy_sol_types::abi::token::WordToken],
            ) -> alloy_sol_types::Result<()> {
                if out.len() < <Self::TopicList as alloy_sol_types::TopicList>::COUNT {
                    return Err(alloy_sol_types::Error::Overrun);
                }
                out[0usize] = alloy_sol_types::abi::token::WordToken(
                    Self::SIGNATURE_HASH,
                );
                out[1usize] = <alloy::sol_types::sol_data::Uint<
                    256,
                > as alloy_sol_types::EventTopic>::encode_topic(&self.sentryId);
                out[2usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.oldSentry,
                );
                out[3usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.newSentry,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for SentryRotation {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&SentryRotation> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &SentryRotation) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    /**Constructor`.
```solidity
constructor(address inputBox, address appContract, address tournamentFactory, Machine.Hash initialMachineStateHash, uint256 claimStagingPeriod, address sentryManager, address[] sentries);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct constructorCall {
        #[allow(missing_docs)]
        pub inputBox: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub appContract: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub tournamentFactory: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub initialMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub claimStagingPeriod: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub sentryManager: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub sentries: alloy::sol_types::private::Vec<alloy::sol_types::private::Address>,
    }
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
                Machine::Hash,
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Array<alloy::sol_types::sol_data::Address>,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Address,
                alloy::sol_types::private::Address,
                alloy::sol_types::private::Address,
                <Machine::Hash as alloy::sol_types::SolType>::RustType,
                alloy::sol_types::private::primitives::aliases::U256,
                alloy::sol_types::private::Address,
                alloy::sol_types::private::Vec<alloy::sol_types::private::Address>,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<constructorCall> for UnderlyingRustTuple<'_> {
                fn from(value: constructorCall) -> Self {
                    (
                        value.inputBox,
                        value.appContract,
                        value.tournamentFactory,
                        value.initialMachineStateHash,
                        value.claimStagingPeriod,
                        value.sentryManager,
                        value.sentries,
                    )
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for constructorCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        inputBox: tuple.0,
                        appContract: tuple.1,
                        tournamentFactory: tuple.2,
                        initialMachineStateHash: tuple.3,
                        claimStagingPeriod: tuple.4,
                        sentryManager: tuple.5,
                        sentries: tuple.6,
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolConstructor for constructorCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
                Machine::Hash,
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Array<alloy::sol_types::sol_data::Address>,
            );
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.inputBox,
                    ),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.appContract,
                    ),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.tournamentFactory,
                    ),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.initialMachineStateHash,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.claimStagingPeriod),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.sentryManager,
                    ),
                    <alloy::sol_types::sol_data::Array<
                        alloy::sol_types::sol_data::Address,
                    > as alloy_sol_types::SolType>::tokenize(&self.sentries),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `acceptStagedTournamentResult(uint256)` and selector `0x592b96c4`.
```solidity
function acceptStagedTournamentResult(uint256 epochNumber) external;
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct acceptStagedTournamentResultCall {
        #[allow(missing_docs)]
        pub epochNumber: alloy::sol_types::private::primitives::aliases::U256,
    }
    ///Container type for the return parameters of the [`acceptStagedTournamentResult(uint256)`](acceptStagedTournamentResultCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct acceptStagedTournamentResultReturn {}
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::primitives::aliases::U256,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<acceptStagedTournamentResultCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: acceptStagedTournamentResultCall) -> Self {
                    (value.epochNumber,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for acceptStagedTournamentResultCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { epochNumber: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<acceptStagedTournamentResultReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: acceptStagedTournamentResultReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for acceptStagedTournamentResultReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl acceptStagedTournamentResultReturn {
            fn _tokenize(
                &self,
            ) -> <acceptStagedTournamentResultCall as alloy_sol_types::SolCall>::ReturnToken<
                '_,
            > {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for acceptStagedTournamentResultCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = acceptStagedTournamentResultReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "acceptStagedTournamentResult(uint256)";
            const SELECTOR: [u8; 4] = [89u8, 43u8, 150u8, 196u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.epochNumber),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                acceptStagedTournamentResultReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Into::into)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `canAcceptStagedTournamentResult()` and selector `0xab36a12e`.
```solidity
function canAcceptStagedTournamentResult() external view returns (bool isTournamentResultStaged, bool doAllSentriesAgreeWithStagedTournamentResult, bool isClaimStagingPeriodOver, uint256 epochNumber, Machine.Hash stagedPostEpochMachineStateHash, bytes32 stagedPostEpochOutputsMerkleRoot);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct canAcceptStagedTournamentResultCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`canAcceptStagedTournamentResult()`](canAcceptStagedTournamentResultCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct canAcceptStagedTournamentResultReturn {
        #[allow(missing_docs)]
        pub isTournamentResultStaged: bool,
        #[allow(missing_docs)]
        pub doAllSentriesAgreeWithStagedTournamentResult: bool,
        #[allow(missing_docs)]
        pub isClaimStagingPeriodOver: bool,
        #[allow(missing_docs)]
        pub epochNumber: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub stagedPostEpochMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub stagedPostEpochOutputsMerkleRoot: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<canAcceptStagedTournamentResultCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: canAcceptStagedTournamentResultCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for canAcceptStagedTournamentResultCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Uint<256>,
                Machine::Hash,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                bool,
                bool,
                bool,
                alloy::sol_types::private::primitives::aliases::U256,
                <Machine::Hash as alloy::sol_types::SolType>::RustType,
                alloy::sol_types::private::FixedBytes<32>,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<canAcceptStagedTournamentResultReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: canAcceptStagedTournamentResultReturn) -> Self {
                    (
                        value.isTournamentResultStaged,
                        value.doAllSentriesAgreeWithStagedTournamentResult,
                        value.isClaimStagingPeriodOver,
                        value.epochNumber,
                        value.stagedPostEpochMachineStateHash,
                        value.stagedPostEpochOutputsMerkleRoot,
                    )
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for canAcceptStagedTournamentResultReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        isTournamentResultStaged: tuple.0,
                        doAllSentriesAgreeWithStagedTournamentResult: tuple.1,
                        isClaimStagingPeriodOver: tuple.2,
                        epochNumber: tuple.3,
                        stagedPostEpochMachineStateHash: tuple.4,
                        stagedPostEpochOutputsMerkleRoot: tuple.5,
                    }
                }
            }
        }
        impl canAcceptStagedTournamentResultReturn {
            fn _tokenize(
                &self,
            ) -> <canAcceptStagedTournamentResultCall as alloy_sol_types::SolCall>::ReturnToken<
                '_,
            > {
                (
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.isTournamentResultStaged,
                    ),
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.doAllSentriesAgreeWithStagedTournamentResult,
                    ),
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.isClaimStagingPeriodOver,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.epochNumber),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.stagedPostEpochMachineStateHash,
                    ),
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(
                        &self.stagedPostEpochOutputsMerkleRoot,
                    ),
                )
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for canAcceptStagedTournamentResultCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = canAcceptStagedTournamentResultReturn;
            type ReturnTuple<'a> = (
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Uint<256>,
                Machine::Hash,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "canAcceptStagedTournamentResult()";
            const SELECTOR: [u8; 4] = [171u8, 54u8, 161u8, 46u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                canAcceptStagedTournamentResultReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Into::into)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `canStageTournamentResult()` and selector `0x5c2694fd`.
```solidity
function canStageTournamentResult() external view returns (bool isFinished, bool isTournamentFailed, bool isTournamentResultStaged, uint256 epochNumber, Tree.Node winnerCommitment, Machine.Hash winnerPostEpochMachineStateHash);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct canStageTournamentResultCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`canStageTournamentResult()`](canStageTournamentResultCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct canStageTournamentResultReturn {
        #[allow(missing_docs)]
        pub isFinished: bool,
        #[allow(missing_docs)]
        pub isTournamentFailed: bool,
        #[allow(missing_docs)]
        pub isTournamentResultStaged: bool,
        #[allow(missing_docs)]
        pub epochNumber: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub winnerCommitment: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub winnerPostEpochMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<canStageTournamentResultCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: canStageTournamentResultCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for canStageTournamentResultCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Uint<256>,
                Tree::Node,
                Machine::Hash,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                bool,
                bool,
                bool,
                alloy::sol_types::private::primitives::aliases::U256,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
                <Machine::Hash as alloy::sol_types::SolType>::RustType,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<canStageTournamentResultReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: canStageTournamentResultReturn) -> Self {
                    (
                        value.isFinished,
                        value.isTournamentFailed,
                        value.isTournamentResultStaged,
                        value.epochNumber,
                        value.winnerCommitment,
                        value.winnerPostEpochMachineStateHash,
                    )
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for canStageTournamentResultReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        isFinished: tuple.0,
                        isTournamentFailed: tuple.1,
                        isTournamentResultStaged: tuple.2,
                        epochNumber: tuple.3,
                        winnerCommitment: tuple.4,
                        winnerPostEpochMachineStateHash: tuple.5,
                    }
                }
            }
        }
        impl canStageTournamentResultReturn {
            fn _tokenize(
                &self,
            ) -> <canStageTournamentResultCall as alloy_sol_types::SolCall>::ReturnToken<
                '_,
            > {
                (
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.isFinished,
                    ),
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.isTournamentFailed,
                    ),
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.isTournamentResultStaged,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.epochNumber),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.winnerCommitment,
                    ),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.winnerPostEpochMachineStateHash,
                    ),
                )
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for canStageTournamentResultCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = canStageTournamentResultReturn;
            type ReturnTuple<'a> = (
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Uint<256>,
                Tree::Node,
                Machine::Hash,
            );
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "canStageTournamentResult()";
            const SELECTOR: [u8; 4] = [92u8, 38u8, 148u8, 253u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                canStageTournamentResultReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Into::into)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getApplicationContract()` and selector `0xc050be00`.
```solidity
function getApplicationContract() external view returns (address);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getApplicationContractCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getApplicationContract()`](getApplicationContractCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getApplicationContractReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getApplicationContractCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getApplicationContractCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getApplicationContractCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getApplicationContractReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getApplicationContractReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getApplicationContractReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getApplicationContractCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::Address;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Address,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getApplicationContract()";
            const SELECTOR: [u8; 4] = [192u8, 80u8, 190u8, 0u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: getApplicationContractReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: getApplicationContractReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getClaimStagingPeriod()` and selector `0xa04c6564`.
```solidity
function getClaimStagingPeriod() external view returns (uint256);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getClaimStagingPeriodCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getClaimStagingPeriod()`](getClaimStagingPeriodCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getClaimStagingPeriodReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getClaimStagingPeriodCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getClaimStagingPeriodCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getClaimStagingPeriodCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::primitives::aliases::U256,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getClaimStagingPeriodReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getClaimStagingPeriodReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getClaimStagingPeriodReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getClaimStagingPeriodCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::primitives::aliases::U256;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getClaimStagingPeriod()";
            const SELECTOR: [u8; 4] = [160u8, 76u8, 101u8, 100u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: getClaimStagingPeriodReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: getClaimStagingPeriodReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getCurrentSealedEpoch()` and selector `0x1239acd9`.
```solidity
function getCurrentSealedEpoch() external view returns (uint256 epochNumber, uint256 inputIndexLowerBound, uint256 inputIndexUpperBound, address tournament, bool isTournamentResultStaged, uint256 stagingBlockNumber, Machine.Hash stagedPostEpochMachineStateHash, bytes32 stagedPostEpochOutputsMerkleRoot);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getCurrentSealedEpochCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getCurrentSealedEpoch()`](getCurrentSealedEpochCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getCurrentSealedEpochReturn {
        #[allow(missing_docs)]
        pub epochNumber: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub inputIndexLowerBound: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub inputIndexUpperBound: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub tournament: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub isTournamentResultStaged: bool,
        #[allow(missing_docs)]
        pub stagingBlockNumber: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub stagedPostEpochMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub stagedPostEpochOutputsMerkleRoot: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getCurrentSealedEpochCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getCurrentSealedEpochCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getCurrentSealedEpochCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Uint<256>,
                Machine::Hash,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::primitives::aliases::U256,
                alloy::sol_types::private::primitives::aliases::U256,
                alloy::sol_types::private::primitives::aliases::U256,
                alloy::sol_types::private::Address,
                bool,
                alloy::sol_types::private::primitives::aliases::U256,
                <Machine::Hash as alloy::sol_types::SolType>::RustType,
                alloy::sol_types::private::FixedBytes<32>,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getCurrentSealedEpochReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getCurrentSealedEpochReturn) -> Self {
                    (
                        value.epochNumber,
                        value.inputIndexLowerBound,
                        value.inputIndexUpperBound,
                        value.tournament,
                        value.isTournamentResultStaged,
                        value.stagingBlockNumber,
                        value.stagedPostEpochMachineStateHash,
                        value.stagedPostEpochOutputsMerkleRoot,
                    )
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getCurrentSealedEpochReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        epochNumber: tuple.0,
                        inputIndexLowerBound: tuple.1,
                        inputIndexUpperBound: tuple.2,
                        tournament: tuple.3,
                        isTournamentResultStaged: tuple.4,
                        stagingBlockNumber: tuple.5,
                        stagedPostEpochMachineStateHash: tuple.6,
                        stagedPostEpochOutputsMerkleRoot: tuple.7,
                    }
                }
            }
        }
        impl getCurrentSealedEpochReturn {
            fn _tokenize(
                &self,
            ) -> <getCurrentSealedEpochCall as alloy_sol_types::SolCall>::ReturnToken<
                '_,
            > {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.epochNumber),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.inputIndexLowerBound),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.inputIndexUpperBound),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.tournament,
                    ),
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.isTournamentResultStaged,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.stagingBlockNumber),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.stagedPostEpochMachineStateHash,
                    ),
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(
                        &self.stagedPostEpochOutputsMerkleRoot,
                    ),
                )
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getCurrentSealedEpochCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = getCurrentSealedEpochReturn;
            type ReturnTuple<'a> = (
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Bool,
                alloy::sol_types::sol_data::Uint<256>,
                Machine::Hash,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getCurrentSealedEpoch()";
            const SELECTOR: [u8; 4] = [18u8, 57u8, 172u8, 217u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                getCurrentSealedEpochReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Into::into)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getDeploymentBlockNumber()` and selector `0xb3a1acd8`.
```solidity
function getDeploymentBlockNumber() external view returns (uint256);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getDeploymentBlockNumberCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getDeploymentBlockNumber()`](getDeploymentBlockNumberCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getDeploymentBlockNumberReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getDeploymentBlockNumberCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getDeploymentBlockNumberCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getDeploymentBlockNumberCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::primitives::aliases::U256,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getDeploymentBlockNumberReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getDeploymentBlockNumberReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getDeploymentBlockNumberReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getDeploymentBlockNumberCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::primitives::aliases::U256;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getDeploymentBlockNumber()";
            const SELECTOR: [u8; 4] = [179u8, 161u8, 172u8, 216u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: getDeploymentBlockNumberReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: getDeploymentBlockNumberReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getInputBox()` and selector `0x00aace9a`.
```solidity
function getInputBox() external view returns (address);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getInputBoxCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getInputBox()`](getInputBoxCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getInputBoxReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getInputBoxCall> for UnderlyingRustTuple<'_> {
                fn from(value: getInputBoxCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for getInputBoxCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getInputBoxReturn> for UnderlyingRustTuple<'_> {
                fn from(value: getInputBoxReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for getInputBoxReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getInputBoxCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::Address;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Address,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getInputBox()";
            const SELECTOR: [u8; 4] = [0u8, 170u8, 206u8, 154u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: getInputBoxReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: getInputBoxReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getLastFinalizedMachineMerkleRoot(address)` and selector `0x5ac9cfbf`.
```solidity
function getLastFinalizedMachineMerkleRoot(address appContract) external view returns (bytes32);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getLastFinalizedMachineMerkleRootCall {
        #[allow(missing_docs)]
        pub appContract: alloy::sol_types::private::Address,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getLastFinalizedMachineMerkleRoot(address)`](getLastFinalizedMachineMerkleRootCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getLastFinalizedMachineMerkleRootReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getLastFinalizedMachineMerkleRootCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getLastFinalizedMachineMerkleRootCall) -> Self {
                    (value.appContract,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getLastFinalizedMachineMerkleRootCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { appContract: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getLastFinalizedMachineMerkleRootReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getLastFinalizedMachineMerkleRootReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getLastFinalizedMachineMerkleRootReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getLastFinalizedMachineMerkleRootCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::Address,);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getLastFinalizedMachineMerkleRoot(address)";
            const SELECTOR: [u8; 4] = [90u8, 201u8, 207u8, 191u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.appContract,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: getLastFinalizedMachineMerkleRootReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: getLastFinalizedMachineMerkleRootReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getNumberOfSentries()` and selector `0xf2f0143d`.
```solidity
function getNumberOfSentries() external view returns (uint256);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getNumberOfSentriesCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getNumberOfSentries()`](getNumberOfSentriesCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getNumberOfSentriesReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getNumberOfSentriesCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getNumberOfSentriesCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getNumberOfSentriesCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::primitives::aliases::U256,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getNumberOfSentriesReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getNumberOfSentriesReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getNumberOfSentriesReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getNumberOfSentriesCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::primitives::aliases::U256;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getNumberOfSentries()";
            const SELECTOR: [u8; 4] = [242u8, 240u8, 20u8, 61u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: getNumberOfSentriesReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: getNumberOfSentriesReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getSentryById(uint256)` and selector `0x50c8378d`.
```solidity
function getSentryById(uint256 sentryId) external view returns (address);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getSentryByIdCall {
        #[allow(missing_docs)]
        pub sentryId: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getSentryById(uint256)`](getSentryByIdCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getSentryByIdReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::primitives::aliases::U256,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getSentryByIdCall> for UnderlyingRustTuple<'_> {
                fn from(value: getSentryByIdCall) -> Self {
                    (value.sentryId,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for getSentryByIdCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { sentryId: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getSentryByIdReturn> for UnderlyingRustTuple<'_> {
                fn from(value: getSentryByIdReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for getSentryByIdReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getSentryByIdCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::Address;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Address,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getSentryById(uint256)";
            const SELECTOR: [u8; 4] = [80u8, 200u8, 55u8, 141u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.sentryId),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: getSentryByIdReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: getSentryByIdReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getSentryClaimCount(uint256,bytes32)` and selector `0x47d309f7`.
```solidity
function getSentryClaimCount(uint256 epochNumber, Machine.Hash postEpochMachineStateHash) external view returns (uint256);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getSentryClaimCountCall {
        #[allow(missing_docs)]
        pub epochNumber: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub postEpochMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getSentryClaimCount(uint256,bytes32)`](getSentryClaimCountCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getSentryClaimCountReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Uint<256>,
                Machine::Hash,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::primitives::aliases::U256,
                <Machine::Hash as alloy::sol_types::SolType>::RustType,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getSentryClaimCountCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getSentryClaimCountCall) -> Self {
                    (value.epochNumber, value.postEpochMachineStateHash)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getSentryClaimCountCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        epochNumber: tuple.0,
                        postEpochMachineStateHash: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::primitives::aliases::U256,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getSentryClaimCountReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getSentryClaimCountReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getSentryClaimCountReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getSentryClaimCountCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::Uint<256>, Machine::Hash);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::primitives::aliases::U256;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getSentryClaimCount(uint256,bytes32)";
            const SELECTOR: [u8; 4] = [71u8, 211u8, 9u8, 247u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.epochNumber),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.postEpochMachineStateHash,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: getSentryClaimCountReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: getSentryClaimCountReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getSentryId(address)` and selector `0x8bb6ae16`.
```solidity
function getSentryId(address sentry) external view returns (uint256);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getSentryIdCall {
        #[allow(missing_docs)]
        pub sentry: alloy::sol_types::private::Address,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getSentryId(address)`](getSentryIdCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getSentryIdReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getSentryIdCall> for UnderlyingRustTuple<'_> {
                fn from(value: getSentryIdCall) -> Self {
                    (value.sentry,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for getSentryIdCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { sentry: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::primitives::aliases::U256,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getSentryIdReturn> for UnderlyingRustTuple<'_> {
                fn from(value: getSentryIdReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for getSentryIdReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getSentryIdCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::Address,);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::primitives::aliases::U256;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getSentryId(address)";
            const SELECTOR: [u8; 4] = [139u8, 182u8, 174u8, 22u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.sentry,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: getSentryIdReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: getSentryIdReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getSentryManager()` and selector `0x0c2f5d7c`.
```solidity
function getSentryManager() external view returns (address);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getSentryManagerCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getSentryManager()`](getSentryManagerCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getSentryManagerReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getSentryManagerCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getSentryManagerCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getSentryManagerCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getSentryManagerReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getSentryManagerReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getSentryManagerReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getSentryManagerCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::Address;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Address,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getSentryManager()";
            const SELECTOR: [u8; 4] = [12u8, 47u8, 93u8, 124u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: getSentryManagerReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: getSentryManagerReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getTournamentFactory()` and selector `0x813a1aaf`.
```solidity
function getTournamentFactory() external view returns (address);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getTournamentFactoryCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getTournamentFactory()`](getTournamentFactoryCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getTournamentFactoryReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::Address,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getTournamentFactoryCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getTournamentFactoryCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getTournamentFactoryCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Address,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::Address,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<getTournamentFactoryReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getTournamentFactoryReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getTournamentFactoryReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getTournamentFactoryCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::Address;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Address,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getTournamentFactory()";
            const SELECTOR: [u8; 4] = [129u8, 58u8, 26u8, 175u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: getTournamentFactoryReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: getTournamentFactoryReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `hasSentryClaimedInEpoch(uint256,uint256)` and selector `0xb55832c6`.
```solidity
function hasSentryClaimedInEpoch(uint256 epochNumber, uint256 sentryId) external view returns (bool);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct hasSentryClaimedInEpochCall {
        #[allow(missing_docs)]
        pub epochNumber: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub sentryId: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`hasSentryClaimedInEpoch(uint256,uint256)`](hasSentryClaimedInEpochCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct hasSentryClaimedInEpochReturn {
        #[allow(missing_docs)]
        pub _0: bool,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Uint<256>,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::primitives::aliases::U256,
                alloy::sol_types::private::primitives::aliases::U256,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<hasSentryClaimedInEpochCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: hasSentryClaimedInEpochCall) -> Self {
                    (value.epochNumber, value.sentryId)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for hasSentryClaimedInEpochCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        epochNumber: tuple.0,
                        sentryId: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (bool,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<hasSentryClaimedInEpochReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: hasSentryClaimedInEpochReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for hasSentryClaimedInEpochReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for hasSentryClaimedInEpochCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Uint<256>,
            );
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = bool;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "hasSentryClaimedInEpoch(uint256,uint256)";
            const SELECTOR: [u8; 4] = [181u8, 88u8, 50u8, 198u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.epochNumber),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.sentryId),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: hasSentryClaimedInEpochReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: hasSentryClaimedInEpochReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `isOutputsMerkleRootValid(address,bytes32)` and selector `0xe5cc8664`.
```solidity
function isOutputsMerkleRootValid(address appContract, bytes32 outputsMerkleRoot) external view returns (bool);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct isOutputsMerkleRootValidCall {
        #[allow(missing_docs)]
        pub appContract: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub outputsMerkleRoot: alloy::sol_types::private::FixedBytes<32>,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`isOutputsMerkleRootValid(address,bytes32)`](isOutputsMerkleRootValidCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct isOutputsMerkleRootValidReturn {
        #[allow(missing_docs)]
        pub _0: bool,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Address,
                alloy::sol_types::private::FixedBytes<32>,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<isOutputsMerkleRootValidCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: isOutputsMerkleRootValidCall) -> Self {
                    (value.appContract, value.outputsMerkleRoot)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for isOutputsMerkleRootValidCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        appContract: tuple.0,
                        outputsMerkleRoot: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (bool,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<isOutputsMerkleRootValidReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: isOutputsMerkleRootValidReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for isOutputsMerkleRootValidReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for isOutputsMerkleRootValidCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::FixedBytes<32>,
            );
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = bool;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "isOutputsMerkleRootValid(address,bytes32)";
            const SELECTOR: [u8; 4] = [229u8, 204u8, 134u8, 100u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.appContract,
                    ),
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(&self.outputsMerkleRoot),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: isOutputsMerkleRootValidReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: isOutputsMerkleRootValidReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `provideMerkleRootOfInput(uint256,bytes)` and selector `0x7a96f480`.
```solidity
function provideMerkleRootOfInput(uint256 inputIndexWithinEpoch, bytes memory input) external view returns (bytes32);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct provideMerkleRootOfInputCall {
        #[allow(missing_docs)]
        pub inputIndexWithinEpoch: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub input: alloy::sol_types::private::Bytes,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`provideMerkleRootOfInput(uint256,bytes)`](provideMerkleRootOfInputCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct provideMerkleRootOfInputReturn {
        #[allow(missing_docs)]
        pub _0: alloy::sol_types::private::FixedBytes<32>,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Bytes,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::primitives::aliases::U256,
                alloy::sol_types::private::Bytes,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<provideMerkleRootOfInputCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: provideMerkleRootOfInputCall) -> Self {
                    (value.inputIndexWithinEpoch, value.input)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for provideMerkleRootOfInputCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        inputIndexWithinEpoch: tuple.0,
                        input: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<32>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<provideMerkleRootOfInputReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: provideMerkleRootOfInputReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for provideMerkleRootOfInputReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for provideMerkleRootOfInputCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Bytes,
            );
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::FixedBytes<32>;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<32>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "provideMerkleRootOfInput(uint256,bytes)";
            const SELECTOR: [u8; 4] = [122u8, 150u8, 244u8, 128u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(
                        &self.inputIndexWithinEpoch,
                    ),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.input,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        32,
                    > as alloy_sol_types::SolType>::tokenize(ret),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: provideMerkleRootOfInputReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: provideMerkleRootOfInputReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `rotateSentry(address,address)` and selector `0xbf4e5230`.
```solidity
function rotateSentry(address currentSentry, address newSentry) external;
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct rotateSentryCall {
        #[allow(missing_docs)]
        pub currentSentry: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub newSentry: alloy::sol_types::private::Address,
    }
    ///Container type for the return parameters of the [`rotateSentry(address,address)`](rotateSentryCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct rotateSentryReturn {}
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Address,
                alloy::sol_types::private::Address,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<rotateSentryCall> for UnderlyingRustTuple<'_> {
                fn from(value: rotateSentryCall) -> Self {
                    (value.currentSentry, value.newSentry)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for rotateSentryCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        currentSentry: tuple.0,
                        newSentry: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<rotateSentryReturn> for UnderlyingRustTuple<'_> {
                fn from(value: rotateSentryReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for rotateSentryReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl rotateSentryReturn {
            fn _tokenize(
                &self,
            ) -> <rotateSentryCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for rotateSentryCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Address,
            );
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = rotateSentryReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "rotateSentry(address,address)";
            const SELECTOR: [u8; 4] = [191u8, 78u8, 82u8, 48u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.currentSentry,
                    ),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.newSentry,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                rotateSentryReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Into::into)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `stageTournamentResult(uint256,((bytes32,bytes32[]),(bytes32,bytes32[]),(bytes32,bytes32[])))` and selector `0xc1dd774d`.
```solidity
function stageTournamentResult(uint256 epochNumber, MachineValidityProof memory proof) external;
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct stageTournamentResultCall {
        #[allow(missing_docs)]
        pub epochNumber: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub proof: <MachineValidityProof as alloy::sol_types::SolType>::RustType,
    }
    ///Container type for the return parameters of the [`stageTournamentResult(uint256,((bytes32,bytes32[]),(bytes32,bytes32[]),(bytes32,bytes32[])))`](stageTournamentResultCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct stageTournamentResultReturn {}
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Uint<256>,
                MachineValidityProof,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::primitives::aliases::U256,
                <MachineValidityProof as alloy::sol_types::SolType>::RustType,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<stageTournamentResultCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: stageTournamentResultCall) -> Self {
                    (value.epochNumber, value.proof)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for stageTournamentResultCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        epochNumber: tuple.0,
                        proof: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<stageTournamentResultReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: stageTournamentResultReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for stageTournamentResultReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl stageTournamentResultReturn {
            fn _tokenize(
                &self,
            ) -> <stageTournamentResultCall as alloy_sol_types::SolCall>::ReturnToken<
                '_,
            > {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for stageTournamentResultCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Uint<256>,
                MachineValidityProof,
            );
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = stageTournamentResultReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "stageTournamentResult(uint256,((bytes32,bytes32[]),(bytes32,bytes32[]),(bytes32,bytes32[])))";
            const SELECTOR: [u8; 4] = [193u8, 221u8, 119u8, 77u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.epochNumber),
                    <MachineValidityProof as alloy_sol_types::SolType>::tokenize(
                        &self.proof,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                stageTournamentResultReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Into::into)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `submitSentryClaim(uint256,bytes32)` and selector `0x9dab5b26`.
```solidity
function submitSentryClaim(uint256 epochNumber, Machine.Hash postEpochMachineStateHash) external;
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct submitSentryClaimCall {
        #[allow(missing_docs)]
        pub epochNumber: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub postEpochMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
    }
    ///Container type for the return parameters of the [`submitSentryClaim(uint256,bytes32)`](submitSentryClaimCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct submitSentryClaimReturn {}
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Uint<256>,
                Machine::Hash,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::primitives::aliases::U256,
                <Machine::Hash as alloy::sol_types::SolType>::RustType,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<submitSentryClaimCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: submitSentryClaimCall) -> Self {
                    (value.epochNumber, value.postEpochMachineStateHash)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for submitSentryClaimCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        epochNumber: tuple.0,
                        postEpochMachineStateHash: tuple.1,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<submitSentryClaimReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: submitSentryClaimReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for submitSentryClaimReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl submitSentryClaimReturn {
            fn _tokenize(
                &self,
            ) -> <submitSentryClaimCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for submitSentryClaimCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::Uint<256>, Machine::Hash);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = submitSentryClaimReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "submitSentryClaim(uint256,bytes32)";
            const SELECTOR: [u8; 4] = [157u8, 171u8, 91u8, 38u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.epochNumber),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.postEpochMachineStateHash,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                submitSentryClaimReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Into::into)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `supportsInterface(bytes4)` and selector `0x01ffc9a7`.
```solidity
function supportsInterface(bytes4 interfaceId) external view returns (bool);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct supportsInterfaceCall {
        #[allow(missing_docs)]
        pub interfaceId: alloy::sol_types::private::FixedBytes<4>,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`supportsInterface(bytes4)`](supportsInterfaceCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct supportsInterfaceReturn {
        #[allow(missing_docs)]
        pub _0: bool,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::FixedBytes<4>,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (alloy::sol_types::private::FixedBytes<4>,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<supportsInterfaceCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: supportsInterfaceCall) -> Self {
                    (value.interfaceId,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for supportsInterfaceCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { interfaceId: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (bool,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<supportsInterfaceReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: supportsInterfaceReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for supportsInterfaceReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for supportsInterfaceCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::FixedBytes<4>,);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = bool;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "supportsInterface(bytes4)";
            const SELECTOR: [u8; 4] = [1u8, 255u8, 201u8, 167u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::FixedBytes<
                        4,
                    > as alloy_sol_types::SolType>::tokenize(&self.interfaceId),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: supportsInterfaceReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: supportsInterfaceReturn = r.into();
                        r._0
                    })
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `version()` and selector `0x54fd4d50`.
```solidity
function version() external pure returns (uint64 major, uint64 minor, uint64 patch, string memory preRelease, string memory buildMetadata);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct versionCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`version()`](versionCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct versionReturn {
        #[allow(missing_docs)]
        pub major: u64,
        #[allow(missing_docs)]
        pub minor: u64,
        #[allow(missing_docs)]
        pub patch: u64,
        #[allow(missing_docs)]
        pub preRelease: alloy::sol_types::private::String,
        #[allow(missing_docs)]
        pub buildMetadata: alloy::sol_types::private::String,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = ();
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = ();
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<versionCall> for UnderlyingRustTuple<'_> {
                fn from(value: versionCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for versionCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Uint<64>,
                alloy::sol_types::sol_data::Uint<64>,
                alloy::sol_types::sol_data::Uint<64>,
                alloy::sol_types::sol_data::String,
                alloy::sol_types::sol_data::String,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                u64,
                u64,
                u64,
                alloy::sol_types::private::String,
                alloy::sol_types::private::String,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<versionReturn> for UnderlyingRustTuple<'_> {
                fn from(value: versionReturn) -> Self {
                    (
                        value.major,
                        value.minor,
                        value.patch,
                        value.preRelease,
                        value.buildMetadata,
                    )
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for versionReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        major: tuple.0,
                        minor: tuple.1,
                        patch: tuple.2,
                        preRelease: tuple.3,
                        buildMetadata: tuple.4,
                    }
                }
            }
        }
        impl versionReturn {
            fn _tokenize(
                &self,
            ) -> <versionCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::tokenize(&self.major),
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::tokenize(&self.minor),
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::tokenize(&self.patch),
                    <alloy::sol_types::sol_data::String as alloy_sol_types::SolType>::tokenize(
                        &self.preRelease,
                    ),
                    <alloy::sol_types::sol_data::String as alloy_sol_types::SolType>::tokenize(
                        &self.buildMetadata,
                    ),
                )
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for versionCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = versionReturn;
            type ReturnTuple<'a> = (
                alloy::sol_types::sol_data::Uint<64>,
                alloy::sol_types::sol_data::Uint<64>,
                alloy::sol_types::sol_data::Uint<64>,
                alloy::sol_types::sol_data::String,
                alloy::sol_types::sol_data::String,
            );
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "version()";
            const SELECTOR: [u8; 4] = [84u8, 253u8, 77u8, 80u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                ()
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                versionReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(Into::into)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `wasInputFinalized(address,uint256,uint256)` and selector `0x2b73ad31`.
```solidity
function wasInputFinalized(address appContract, uint256 inputIndex, uint256) external view returns (bool);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct wasInputFinalizedCall {
        #[allow(missing_docs)]
        pub appContract: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub inputIndex: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub _2: alloy::sol_types::private::primitives::aliases::U256,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`wasInputFinalized(address,uint256,uint256)`](wasInputFinalizedCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct wasInputFinalizedReturn {
        #[allow(missing_docs)]
        pub _0: bool,
    }
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Uint<256>,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Address,
                alloy::sol_types::private::primitives::aliases::U256,
                alloy::sol_types::private::primitives::aliases::U256,
            );
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<wasInputFinalizedCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: wasInputFinalizedCall) -> Self {
                    (value.appContract, value.inputIndex, value._2)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for wasInputFinalizedCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        appContract: tuple.0,
                        inputIndex: tuple.1,
                        _2: tuple.2,
                    }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (bool,);
            #[cfg(test)]
            #[allow(dead_code, unreachable_patterns)]
            fn _type_assertion(
                _t: alloy_sol_types::private::AssertTypeEq<UnderlyingRustTuple>,
            ) {
                match _t {
                    alloy_sol_types::private::AssertTypeEq::<
                        <UnderlyingSolTuple as alloy_sol_types::SolType>::RustType,
                    >(_) => {}
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<wasInputFinalizedReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: wasInputFinalizedReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for wasInputFinalizedReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for wasInputFinalizedCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Uint<256>,
            );
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = bool;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "wasInputFinalized(address,uint256,uint256)";
            const SELECTOR: [u8; 4] = [43u8, 115u8, 173u8, 49u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.appContract,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.inputIndex),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self._2),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        ret,
                    ),
                )
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: wasInputFinalizedReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_validate(data)
                    .map(|r| {
                        let r: wasInputFinalizedReturn = r.into();
                        r._0
                    })
            }
        }
    };
    ///Container for all the [`DaveConsensus`](self) function calls.
    #[derive(Clone)]
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive()]
    pub enum DaveConsensusCalls {
        #[allow(missing_docs)]
        acceptStagedTournamentResult(acceptStagedTournamentResultCall),
        #[allow(missing_docs)]
        canAcceptStagedTournamentResult(canAcceptStagedTournamentResultCall),
        #[allow(missing_docs)]
        canStageTournamentResult(canStageTournamentResultCall),
        #[allow(missing_docs)]
        getApplicationContract(getApplicationContractCall),
        #[allow(missing_docs)]
        getClaimStagingPeriod(getClaimStagingPeriodCall),
        #[allow(missing_docs)]
        getCurrentSealedEpoch(getCurrentSealedEpochCall),
        #[allow(missing_docs)]
        getDeploymentBlockNumber(getDeploymentBlockNumberCall),
        #[allow(missing_docs)]
        getInputBox(getInputBoxCall),
        #[allow(missing_docs)]
        getLastFinalizedMachineMerkleRoot(getLastFinalizedMachineMerkleRootCall),
        #[allow(missing_docs)]
        getNumberOfSentries(getNumberOfSentriesCall),
        #[allow(missing_docs)]
        getSentryById(getSentryByIdCall),
        #[allow(missing_docs)]
        getSentryClaimCount(getSentryClaimCountCall),
        #[allow(missing_docs)]
        getSentryId(getSentryIdCall),
        #[allow(missing_docs)]
        getSentryManager(getSentryManagerCall),
        #[allow(missing_docs)]
        getTournamentFactory(getTournamentFactoryCall),
        #[allow(missing_docs)]
        hasSentryClaimedInEpoch(hasSentryClaimedInEpochCall),
        #[allow(missing_docs)]
        isOutputsMerkleRootValid(isOutputsMerkleRootValidCall),
        #[allow(missing_docs)]
        provideMerkleRootOfInput(provideMerkleRootOfInputCall),
        #[allow(missing_docs)]
        rotateSentry(rotateSentryCall),
        #[allow(missing_docs)]
        stageTournamentResult(stageTournamentResultCall),
        #[allow(missing_docs)]
        submitSentryClaim(submitSentryClaimCall),
        #[allow(missing_docs)]
        supportsInterface(supportsInterfaceCall),
        #[allow(missing_docs)]
        version(versionCall),
        #[allow(missing_docs)]
        wasInputFinalized(wasInputFinalizedCall),
    }
    impl DaveConsensusCalls {
        /// All the selectors of this enum.
        ///
        /// Note that the selectors might not be in the same order as the variants.
        /// No guarantees are made about the order of the selectors.
        ///
        /// Prefer using `SolInterface` methods instead.
        pub const SELECTORS: &'static [[u8; 4usize]] = &[
            [0u8, 170u8, 206u8, 154u8],
            [1u8, 255u8, 201u8, 167u8],
            [12u8, 47u8, 93u8, 124u8],
            [18u8, 57u8, 172u8, 217u8],
            [43u8, 115u8, 173u8, 49u8],
            [71u8, 211u8, 9u8, 247u8],
            [80u8, 200u8, 55u8, 141u8],
            [84u8, 253u8, 77u8, 80u8],
            [89u8, 43u8, 150u8, 196u8],
            [90u8, 201u8, 207u8, 191u8],
            [92u8, 38u8, 148u8, 253u8],
            [122u8, 150u8, 244u8, 128u8],
            [129u8, 58u8, 26u8, 175u8],
            [139u8, 182u8, 174u8, 22u8],
            [157u8, 171u8, 91u8, 38u8],
            [160u8, 76u8, 101u8, 100u8],
            [171u8, 54u8, 161u8, 46u8],
            [179u8, 161u8, 172u8, 216u8],
            [181u8, 88u8, 50u8, 198u8],
            [191u8, 78u8, 82u8, 48u8],
            [192u8, 80u8, 190u8, 0u8],
            [193u8, 221u8, 119u8, 77u8],
            [229u8, 204u8, 134u8, 100u8],
            [242u8, 240u8, 20u8, 61u8],
        ];
        /// The names of the variants in the same order as `SELECTORS`.
        pub const VARIANT_NAMES: &'static [&'static str] = &[
            ::core::stringify!(getInputBox),
            ::core::stringify!(supportsInterface),
            ::core::stringify!(getSentryManager),
            ::core::stringify!(getCurrentSealedEpoch),
            ::core::stringify!(wasInputFinalized),
            ::core::stringify!(getSentryClaimCount),
            ::core::stringify!(getSentryById),
            ::core::stringify!(version),
            ::core::stringify!(acceptStagedTournamentResult),
            ::core::stringify!(getLastFinalizedMachineMerkleRoot),
            ::core::stringify!(canStageTournamentResult),
            ::core::stringify!(provideMerkleRootOfInput),
            ::core::stringify!(getTournamentFactory),
            ::core::stringify!(getSentryId),
            ::core::stringify!(submitSentryClaim),
            ::core::stringify!(getClaimStagingPeriod),
            ::core::stringify!(canAcceptStagedTournamentResult),
            ::core::stringify!(getDeploymentBlockNumber),
            ::core::stringify!(hasSentryClaimedInEpoch),
            ::core::stringify!(rotateSentry),
            ::core::stringify!(getApplicationContract),
            ::core::stringify!(stageTournamentResult),
            ::core::stringify!(isOutputsMerkleRootValid),
            ::core::stringify!(getNumberOfSentries),
        ];
        /// The signatures in the same order as `SELECTORS`.
        pub const SIGNATURES: &'static [&'static str] = &[
            <getInputBoxCall as alloy_sol_types::SolCall>::SIGNATURE,
            <supportsInterfaceCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getSentryManagerCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getCurrentSealedEpochCall as alloy_sol_types::SolCall>::SIGNATURE,
            <wasInputFinalizedCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getSentryClaimCountCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getSentryByIdCall as alloy_sol_types::SolCall>::SIGNATURE,
            <versionCall as alloy_sol_types::SolCall>::SIGNATURE,
            <acceptStagedTournamentResultCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getLastFinalizedMachineMerkleRootCall as alloy_sol_types::SolCall>::SIGNATURE,
            <canStageTournamentResultCall as alloy_sol_types::SolCall>::SIGNATURE,
            <provideMerkleRootOfInputCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getTournamentFactoryCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getSentryIdCall as alloy_sol_types::SolCall>::SIGNATURE,
            <submitSentryClaimCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getClaimStagingPeriodCall as alloy_sol_types::SolCall>::SIGNATURE,
            <canAcceptStagedTournamentResultCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getDeploymentBlockNumberCall as alloy_sol_types::SolCall>::SIGNATURE,
            <hasSentryClaimedInEpochCall as alloy_sol_types::SolCall>::SIGNATURE,
            <rotateSentryCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getApplicationContractCall as alloy_sol_types::SolCall>::SIGNATURE,
            <stageTournamentResultCall as alloy_sol_types::SolCall>::SIGNATURE,
            <isOutputsMerkleRootValidCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getNumberOfSentriesCall as alloy_sol_types::SolCall>::SIGNATURE,
        ];
        /// Returns the signature for the given selector, if known.
        #[inline]
        pub fn signature_by_selector(
            selector: [u8; 4usize],
        ) -> ::core::option::Option<&'static str> {
            match Self::SELECTORS.binary_search(&selector) {
                ::core::result::Result::Ok(idx) => {
                    ::core::option::Option::Some(Self::SIGNATURES[idx])
                }
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            }
        }
        /// Returns the enum variant name for the given selector, if known.
        #[inline]
        pub fn name_by_selector(
            selector: [u8; 4usize],
        ) -> ::core::option::Option<&'static str> {
            let sig = Self::signature_by_selector(selector)?;
            sig.split_once('(').map(|(name, _)| name)
        }
    }
    #[automatically_derived]
    impl alloy_sol_types::SolInterface for DaveConsensusCalls {
        const NAME: &'static str = "DaveConsensusCalls";
        const MIN_DATA_LENGTH: usize = 0usize;
        const COUNT: usize = 24usize;
        #[inline]
        fn selector(&self) -> [u8; 4] {
            match self {
                Self::acceptStagedTournamentResult(_) => {
                    <acceptStagedTournamentResultCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::canAcceptStagedTournamentResult(_) => {
                    <canAcceptStagedTournamentResultCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::canStageTournamentResult(_) => {
                    <canStageTournamentResultCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getApplicationContract(_) => {
                    <getApplicationContractCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getClaimStagingPeriod(_) => {
                    <getClaimStagingPeriodCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getCurrentSealedEpoch(_) => {
                    <getCurrentSealedEpochCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getDeploymentBlockNumber(_) => {
                    <getDeploymentBlockNumberCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getInputBox(_) => {
                    <getInputBoxCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getLastFinalizedMachineMerkleRoot(_) => {
                    <getLastFinalizedMachineMerkleRootCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getNumberOfSentries(_) => {
                    <getNumberOfSentriesCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getSentryById(_) => {
                    <getSentryByIdCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getSentryClaimCount(_) => {
                    <getSentryClaimCountCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getSentryId(_) => {
                    <getSentryIdCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getSentryManager(_) => {
                    <getSentryManagerCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getTournamentFactory(_) => {
                    <getTournamentFactoryCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::hasSentryClaimedInEpoch(_) => {
                    <hasSentryClaimedInEpochCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::isOutputsMerkleRootValid(_) => {
                    <isOutputsMerkleRootValidCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::provideMerkleRootOfInput(_) => {
                    <provideMerkleRootOfInputCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::rotateSentry(_) => {
                    <rotateSentryCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::stageTournamentResult(_) => {
                    <stageTournamentResultCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::submitSentryClaim(_) => {
                    <submitSentryClaimCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::supportsInterface(_) => {
                    <supportsInterfaceCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::version(_) => <versionCall as alloy_sol_types::SolCall>::SELECTOR,
                Self::wasInputFinalized(_) => {
                    <wasInputFinalizedCall as alloy_sol_types::SolCall>::SELECTOR
                }
            }
        }
        #[inline]
        fn selector_at(i: usize) -> ::core::option::Option<[u8; 4]> {
            Self::SELECTORS.get(i).copied()
        }
        #[inline]
        fn valid_selector(selector: [u8; 4]) -> bool {
            Self::SELECTORS.binary_search(&selector).is_ok()
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw(
            selector: [u8; 4],
            data: &[u8],
        ) -> alloy_sol_types::Result<Self> {
            static DECODE_SHIMS: &[fn(
                &[u8],
            ) -> alloy_sol_types::Result<DaveConsensusCalls>] = &[
                {
                    fn getInputBox(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getInputBoxCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::getInputBox)
                    }
                    getInputBox
                },
                {
                    fn supportsInterface(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <supportsInterfaceCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::supportsInterface)
                    }
                    supportsInterface
                },
                {
                    fn getSentryManager(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getSentryManagerCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::getSentryManager)
                    }
                    getSentryManager
                },
                {
                    fn getCurrentSealedEpoch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getCurrentSealedEpochCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::getCurrentSealedEpoch)
                    }
                    getCurrentSealedEpoch
                },
                {
                    fn wasInputFinalized(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <wasInputFinalizedCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::wasInputFinalized)
                    }
                    wasInputFinalized
                },
                {
                    fn getSentryClaimCount(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getSentryClaimCountCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::getSentryClaimCount)
                    }
                    getSentryClaimCount
                },
                {
                    fn getSentryById(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getSentryByIdCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::getSentryById)
                    }
                    getSentryById
                },
                {
                    fn version(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <versionCall as alloy_sol_types::SolCall>::abi_decode_raw(data)
                            .map(DaveConsensusCalls::version)
                    }
                    version
                },
                {
                    fn acceptStagedTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <acceptStagedTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::acceptStagedTournamentResult)
                    }
                    acceptStagedTournamentResult
                },
                {
                    fn getLastFinalizedMachineMerkleRoot(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getLastFinalizedMachineMerkleRootCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::getLastFinalizedMachineMerkleRoot)
                    }
                    getLastFinalizedMachineMerkleRoot
                },
                {
                    fn canStageTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <canStageTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::canStageTournamentResult)
                    }
                    canStageTournamentResult
                },
                {
                    fn provideMerkleRootOfInput(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <provideMerkleRootOfInputCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::provideMerkleRootOfInput)
                    }
                    provideMerkleRootOfInput
                },
                {
                    fn getTournamentFactory(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getTournamentFactoryCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::getTournamentFactory)
                    }
                    getTournamentFactory
                },
                {
                    fn getSentryId(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getSentryIdCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::getSentryId)
                    }
                    getSentryId
                },
                {
                    fn submitSentryClaim(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <submitSentryClaimCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::submitSentryClaim)
                    }
                    submitSentryClaim
                },
                {
                    fn getClaimStagingPeriod(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getClaimStagingPeriodCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::getClaimStagingPeriod)
                    }
                    getClaimStagingPeriod
                },
                {
                    fn canAcceptStagedTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <canAcceptStagedTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::canAcceptStagedTournamentResult)
                    }
                    canAcceptStagedTournamentResult
                },
                {
                    fn getDeploymentBlockNumber(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getDeploymentBlockNumberCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::getDeploymentBlockNumber)
                    }
                    getDeploymentBlockNumber
                },
                {
                    fn hasSentryClaimedInEpoch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <hasSentryClaimedInEpochCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::hasSentryClaimedInEpoch)
                    }
                    hasSentryClaimedInEpoch
                },
                {
                    fn rotateSentry(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <rotateSentryCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::rotateSentry)
                    }
                    rotateSentry
                },
                {
                    fn getApplicationContract(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getApplicationContractCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::getApplicationContract)
                    }
                    getApplicationContract
                },
                {
                    fn stageTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <stageTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::stageTournamentResult)
                    }
                    stageTournamentResult
                },
                {
                    fn isOutputsMerkleRootValid(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <isOutputsMerkleRootValidCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::isOutputsMerkleRootValid)
                    }
                    isOutputsMerkleRootValid
                },
                {
                    fn getNumberOfSentries(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getNumberOfSentriesCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusCalls::getNumberOfSentries)
                    }
                    getNumberOfSentries
                },
            ];
            let Ok(idx) = Self::SELECTORS.binary_search(&selector) else {
                return Err(
                    alloy_sol_types::Error::unknown_selector(
                        <Self as alloy_sol_types::SolInterface>::NAME,
                        selector,
                    ),
                );
            };
            DECODE_SHIMS[idx](data)
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw_validate(
            selector: [u8; 4],
            data: &[u8],
        ) -> alloy_sol_types::Result<Self> {
            static DECODE_VALIDATE_SHIMS: &[fn(
                &[u8],
            ) -> alloy_sol_types::Result<DaveConsensusCalls>] = &[
                {
                    fn getInputBox(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getInputBoxCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::getInputBox)
                    }
                    getInputBox
                },
                {
                    fn supportsInterface(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <supportsInterfaceCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::supportsInterface)
                    }
                    supportsInterface
                },
                {
                    fn getSentryManager(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getSentryManagerCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::getSentryManager)
                    }
                    getSentryManager
                },
                {
                    fn getCurrentSealedEpoch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getCurrentSealedEpochCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::getCurrentSealedEpoch)
                    }
                    getCurrentSealedEpoch
                },
                {
                    fn wasInputFinalized(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <wasInputFinalizedCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::wasInputFinalized)
                    }
                    wasInputFinalized
                },
                {
                    fn getSentryClaimCount(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getSentryClaimCountCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::getSentryClaimCount)
                    }
                    getSentryClaimCount
                },
                {
                    fn getSentryById(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getSentryByIdCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::getSentryById)
                    }
                    getSentryById
                },
                {
                    fn version(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <versionCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::version)
                    }
                    version
                },
                {
                    fn acceptStagedTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <acceptStagedTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::acceptStagedTournamentResult)
                    }
                    acceptStagedTournamentResult
                },
                {
                    fn getLastFinalizedMachineMerkleRoot(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getLastFinalizedMachineMerkleRootCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::getLastFinalizedMachineMerkleRoot)
                    }
                    getLastFinalizedMachineMerkleRoot
                },
                {
                    fn canStageTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <canStageTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::canStageTournamentResult)
                    }
                    canStageTournamentResult
                },
                {
                    fn provideMerkleRootOfInput(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <provideMerkleRootOfInputCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::provideMerkleRootOfInput)
                    }
                    provideMerkleRootOfInput
                },
                {
                    fn getTournamentFactory(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getTournamentFactoryCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::getTournamentFactory)
                    }
                    getTournamentFactory
                },
                {
                    fn getSentryId(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getSentryIdCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::getSentryId)
                    }
                    getSentryId
                },
                {
                    fn submitSentryClaim(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <submitSentryClaimCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::submitSentryClaim)
                    }
                    submitSentryClaim
                },
                {
                    fn getClaimStagingPeriod(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getClaimStagingPeriodCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::getClaimStagingPeriod)
                    }
                    getClaimStagingPeriod
                },
                {
                    fn canAcceptStagedTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <canAcceptStagedTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::canAcceptStagedTournamentResult)
                    }
                    canAcceptStagedTournamentResult
                },
                {
                    fn getDeploymentBlockNumber(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getDeploymentBlockNumberCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::getDeploymentBlockNumber)
                    }
                    getDeploymentBlockNumber
                },
                {
                    fn hasSentryClaimedInEpoch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <hasSentryClaimedInEpochCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::hasSentryClaimedInEpoch)
                    }
                    hasSentryClaimedInEpoch
                },
                {
                    fn rotateSentry(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <rotateSentryCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::rotateSentry)
                    }
                    rotateSentry
                },
                {
                    fn getApplicationContract(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getApplicationContractCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::getApplicationContract)
                    }
                    getApplicationContract
                },
                {
                    fn stageTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <stageTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::stageTournamentResult)
                    }
                    stageTournamentResult
                },
                {
                    fn isOutputsMerkleRootValid(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <isOutputsMerkleRootValidCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::isOutputsMerkleRootValid)
                    }
                    isOutputsMerkleRootValid
                },
                {
                    fn getNumberOfSentries(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusCalls> {
                        <getNumberOfSentriesCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusCalls::getNumberOfSentries)
                    }
                    getNumberOfSentries
                },
            ];
            let Ok(idx) = Self::SELECTORS.binary_search(&selector) else {
                return Err(
                    alloy_sol_types::Error::unknown_selector(
                        <Self as alloy_sol_types::SolInterface>::NAME,
                        selector,
                    ),
                );
            };
            DECODE_VALIDATE_SHIMS[idx](data)
        }
        #[inline]
        fn abi_encoded_size(&self) -> usize {
            match self {
                Self::acceptStagedTournamentResult(inner) => {
                    <acceptStagedTournamentResultCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::canAcceptStagedTournamentResult(inner) => {
                    <canAcceptStagedTournamentResultCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::canStageTournamentResult(inner) => {
                    <canStageTournamentResultCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getApplicationContract(inner) => {
                    <getApplicationContractCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getClaimStagingPeriod(inner) => {
                    <getClaimStagingPeriodCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getCurrentSealedEpoch(inner) => {
                    <getCurrentSealedEpochCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getDeploymentBlockNumber(inner) => {
                    <getDeploymentBlockNumberCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getInputBox(inner) => {
                    <getInputBoxCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getLastFinalizedMachineMerkleRoot(inner) => {
                    <getLastFinalizedMachineMerkleRootCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getNumberOfSentries(inner) => {
                    <getNumberOfSentriesCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getSentryById(inner) => {
                    <getSentryByIdCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getSentryClaimCount(inner) => {
                    <getSentryClaimCountCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getSentryId(inner) => {
                    <getSentryIdCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getSentryManager(inner) => {
                    <getSentryManagerCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getTournamentFactory(inner) => {
                    <getTournamentFactoryCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::hasSentryClaimedInEpoch(inner) => {
                    <hasSentryClaimedInEpochCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::isOutputsMerkleRootValid(inner) => {
                    <isOutputsMerkleRootValidCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::provideMerkleRootOfInput(inner) => {
                    <provideMerkleRootOfInputCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::rotateSentry(inner) => {
                    <rotateSentryCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::stageTournamentResult(inner) => {
                    <stageTournamentResultCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::submitSentryClaim(inner) => {
                    <submitSentryClaimCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::supportsInterface(inner) => {
                    <supportsInterfaceCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::version(inner) => {
                    <versionCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::wasInputFinalized(inner) => {
                    <wasInputFinalizedCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
            }
        }
        #[inline]
        fn abi_encode_raw(&self, out: &mut alloy_sol_types::private::Vec<u8>) {
            match self {
                Self::acceptStagedTournamentResult(inner) => {
                    <acceptStagedTournamentResultCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::canAcceptStagedTournamentResult(inner) => {
                    <canAcceptStagedTournamentResultCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::canStageTournamentResult(inner) => {
                    <canStageTournamentResultCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getApplicationContract(inner) => {
                    <getApplicationContractCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getClaimStagingPeriod(inner) => {
                    <getClaimStagingPeriodCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getCurrentSealedEpoch(inner) => {
                    <getCurrentSealedEpochCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getDeploymentBlockNumber(inner) => {
                    <getDeploymentBlockNumberCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getInputBox(inner) => {
                    <getInputBoxCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getLastFinalizedMachineMerkleRoot(inner) => {
                    <getLastFinalizedMachineMerkleRootCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getNumberOfSentries(inner) => {
                    <getNumberOfSentriesCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getSentryById(inner) => {
                    <getSentryByIdCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getSentryClaimCount(inner) => {
                    <getSentryClaimCountCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getSentryId(inner) => {
                    <getSentryIdCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getSentryManager(inner) => {
                    <getSentryManagerCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getTournamentFactory(inner) => {
                    <getTournamentFactoryCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::hasSentryClaimedInEpoch(inner) => {
                    <hasSentryClaimedInEpochCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::isOutputsMerkleRootValid(inner) => {
                    <isOutputsMerkleRootValidCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::provideMerkleRootOfInput(inner) => {
                    <provideMerkleRootOfInputCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::rotateSentry(inner) => {
                    <rotateSentryCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::stageTournamentResult(inner) => {
                    <stageTournamentResultCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::submitSentryClaim(inner) => {
                    <submitSentryClaimCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::supportsInterface(inner) => {
                    <supportsInterfaceCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::version(inner) => {
                    <versionCall as alloy_sol_types::SolCall>::abi_encode_raw(inner, out)
                }
                Self::wasInputFinalized(inner) => {
                    <wasInputFinalizedCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
            }
        }
    }
    ///Container for all the [`DaveConsensus`](self) custom errors.
    #[derive(Clone)]
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub enum DaveConsensusErrors {
        #[allow(missing_docs)]
        ApplicationForeclosed(ApplicationForeclosed),
        #[allow(missing_docs)]
        ApplicationMismatch(ApplicationMismatch),
        #[allow(missing_docs)]
        ApplicationNotDeployed(ApplicationNotDeployed),
        #[allow(missing_docs)]
        ApplicationReverted(ApplicationReverted),
        #[allow(missing_docs)]
        CallerIsNotSentry(CallerIsNotSentry),
        #[allow(missing_docs)]
        CallerIsNotSentryManager(CallerIsNotSentryManager),
        #[allow(missing_docs)]
        CannotRotateNonSentry(CannotRotateNonSentry),
        #[allow(missing_docs)]
        ClaimStagingPeriodNotOverYet(ClaimStagingPeriodNotOverYet),
        #[allow(missing_docs)]
        DataBlockTooLarge(DataBlockTooLarge),
        #[allow(missing_docs)]
        DriveSmallerThanData(DriveSmallerThanData),
        #[allow(missing_docs)]
        DriveSmallerThanDataBlock(DriveSmallerThanDataBlock),
        #[allow(missing_docs)]
        DriveTooLarge(DriveTooLarge),
        #[allow(missing_docs)]
        DuplicatedSentryAddress(DuplicatedSentryAddress),
        #[allow(missing_docs)]
        IllformedApplicationReturnData(IllformedApplicationReturnData),
        #[allow(missing_docs)]
        IncorrectEpochNumber(IncorrectEpochNumber),
        #[allow(missing_docs)]
        InputBoxNotDeployed(InputBoxNotDeployed),
        #[allow(missing_docs)]
        InputHashMismatch(InputHashMismatch),
        #[allow(missing_docs)]
        InvalidMachineMerkleProof(InvalidMachineMerkleProof),
        #[allow(missing_docs)]
        InvalidNodeIndex(InvalidNodeIndex),
        #[allow(missing_docs)]
        InvalidPostEpochMachineHtifTohostRegister(
            InvalidPostEpochMachineHtifTohostRegister,
        ),
        #[allow(missing_docs)]
        InvalidPostEpochMachineIflagsYRegister(InvalidPostEpochMachineIflagsYRegister),
        #[allow(missing_docs)]
        InvalidSiblingsArrayLength(InvalidSiblingsArrayLength),
        #[allow(missing_docs)]
        SentryAlreadyClaimed(SentryAlreadyClaimed),
        #[allow(missing_docs)]
        TournamentFailedNoWinner(TournamentFailedNoWinner),
        #[allow(missing_docs)]
        TournamentNotFinishedYet(TournamentNotFinishedYet),
        #[allow(missing_docs)]
        TournamentResultAlreadyStaged(TournamentResultAlreadyStaged),
        #[allow(missing_docs)]
        TournamentResultNotStaged(TournamentResultNotStaged),
        #[allow(missing_docs)]
        UnexpectedFinalStackDepth(UnexpectedFinalStackDepth),
        #[allow(missing_docs)]
        ZeroSentryAddress(ZeroSentryAddress),
    }
    impl DaveConsensusErrors {
        /// All the selectors of this enum.
        ///
        /// Note that the selectors might not be in the same order as the variants.
        /// No guarantees are made about the order of the selectors.
        ///
        /// Prefer using `SolInterface` methods instead.
        pub const SELECTORS: &'static [[u8; 4usize]] = &[
            [1u8, 248u8, 158u8, 26u8],
            [9u8, 147u8, 89u8, 82u8],
            [26u8, 64u8, 230u8, 74u8],
            [57u8, 73u8, 53u8, 181u8],
            [60u8, 21u8, 192u8, 99u8],
            [61u8, 239u8, 206u8, 238u8],
            [67u8, 173u8, 204u8, 209u8],
            [69u8, 65u8, 99u8, 44u8],
            [74u8, 142u8, 132u8, 179u8],
            [95u8, 125u8, 3u8, 17u8],
            [105u8, 123u8, 139u8, 121u8],
            [107u8, 136u8, 182u8, 178u8],
            [112u8, 79u8, 89u8, 139u8],
            [119u8, 10u8, 46u8, 88u8],
            [126u8, 92u8, 198u8, 47u8],
            [126u8, 233u8, 107u8, 197u8],
            [127u8, 105u8, 166u8, 105u8],
            [128u8, 19u8, 209u8, 69u8],
            [134u8, 43u8, 122u8, 18u8],
            [136u8, 212u8, 61u8, 236u8],
            [137u8, 5u8, 179u8, 46u8],
            [142u8, 43u8, 130u8, 201u8],
            [144u8, 73u8, 80u8, 154u8],
            [165u8, 245u8, 93u8, 110u8],
            [179u8, 4u8, 94u8, 248u8],
            [199u8, 140u8, 92u8, 133u8],
            [217u8, 148u8, 61u8, 148u8],
            [217u8, 196u8, 191u8, 185u8],
            [234u8, 150u8, 153u8, 231u8],
        ];
        /// The names of the variants in the same order as `SELECTORS`.
        pub const VARIANT_NAMES: &'static [&'static str] = &[
            ::core::stringify!(ApplicationForeclosed),
            ::core::stringify!(IncorrectEpochNumber),
            ::core::stringify!(DriveTooLarge),
            ::core::stringify!(ZeroSentryAddress),
            ::core::stringify!(DuplicatedSentryAddress),
            ::core::stringify!(ApplicationMismatch),
            ::core::stringify!(InvalidMachineMerkleProof),
            ::core::stringify!(DriveSmallerThanData),
            ::core::stringify!(ApplicationNotDeployed),
            ::core::stringify!(UnexpectedFinalStackDepth),
            ::core::stringify!(InvalidNodeIndex),
            ::core::stringify!(CallerIsNotSentry),
            ::core::stringify!(CannotRotateNonSentry),
            ::core::stringify!(TournamentNotFinishedYet),
            ::core::stringify!(CallerIsNotSentryManager),
            ::core::stringify!(InvalidPostEpochMachineIflagsYRegister),
            ::core::stringify!(InvalidSiblingsArrayLength),
            ::core::stringify!(DataBlockTooLarge),
            ::core::stringify!(DriveSmallerThanDataBlock),
            ::core::stringify!(IllformedApplicationReturnData),
            ::core::stringify!(InvalidPostEpochMachineHtifTohostRegister),
            ::core::stringify!(SentryAlreadyClaimed),
            ::core::stringify!(TournamentResultNotStaged),
            ::core::stringify!(InputHashMismatch),
            ::core::stringify!(TournamentFailedNoWinner),
            ::core::stringify!(InputBoxNotDeployed),
            ::core::stringify!(ClaimStagingPeriodNotOverYet),
            ::core::stringify!(TournamentResultAlreadyStaged),
            ::core::stringify!(ApplicationReverted),
        ];
        /// The signatures in the same order as `SELECTORS`.
        pub const SIGNATURES: &'static [&'static str] = &[
            <ApplicationForeclosed as alloy_sol_types::SolError>::SIGNATURE,
            <IncorrectEpochNumber as alloy_sol_types::SolError>::SIGNATURE,
            <DriveTooLarge as alloy_sol_types::SolError>::SIGNATURE,
            <ZeroSentryAddress as alloy_sol_types::SolError>::SIGNATURE,
            <DuplicatedSentryAddress as alloy_sol_types::SolError>::SIGNATURE,
            <ApplicationMismatch as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidMachineMerkleProof as alloy_sol_types::SolError>::SIGNATURE,
            <DriveSmallerThanData as alloy_sol_types::SolError>::SIGNATURE,
            <ApplicationNotDeployed as alloy_sol_types::SolError>::SIGNATURE,
            <UnexpectedFinalStackDepth as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidNodeIndex as alloy_sol_types::SolError>::SIGNATURE,
            <CallerIsNotSentry as alloy_sol_types::SolError>::SIGNATURE,
            <CannotRotateNonSentry as alloy_sol_types::SolError>::SIGNATURE,
            <TournamentNotFinishedYet as alloy_sol_types::SolError>::SIGNATURE,
            <CallerIsNotSentryManager as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidPostEpochMachineIflagsYRegister as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidSiblingsArrayLength as alloy_sol_types::SolError>::SIGNATURE,
            <DataBlockTooLarge as alloy_sol_types::SolError>::SIGNATURE,
            <DriveSmallerThanDataBlock as alloy_sol_types::SolError>::SIGNATURE,
            <IllformedApplicationReturnData as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidPostEpochMachineHtifTohostRegister as alloy_sol_types::SolError>::SIGNATURE,
            <SentryAlreadyClaimed as alloy_sol_types::SolError>::SIGNATURE,
            <TournamentResultNotStaged as alloy_sol_types::SolError>::SIGNATURE,
            <InputHashMismatch as alloy_sol_types::SolError>::SIGNATURE,
            <TournamentFailedNoWinner as alloy_sol_types::SolError>::SIGNATURE,
            <InputBoxNotDeployed as alloy_sol_types::SolError>::SIGNATURE,
            <ClaimStagingPeriodNotOverYet as alloy_sol_types::SolError>::SIGNATURE,
            <TournamentResultAlreadyStaged as alloy_sol_types::SolError>::SIGNATURE,
            <ApplicationReverted as alloy_sol_types::SolError>::SIGNATURE,
        ];
        /// Returns the signature for the given selector, if known.
        #[inline]
        pub fn signature_by_selector(
            selector: [u8; 4usize],
        ) -> ::core::option::Option<&'static str> {
            match Self::SELECTORS.binary_search(&selector) {
                ::core::result::Result::Ok(idx) => {
                    ::core::option::Option::Some(Self::SIGNATURES[idx])
                }
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            }
        }
        /// Returns the enum variant name for the given selector, if known.
        #[inline]
        pub fn name_by_selector(
            selector: [u8; 4usize],
        ) -> ::core::option::Option<&'static str> {
            let sig = Self::signature_by_selector(selector)?;
            sig.split_once('(').map(|(name, _)| name)
        }
    }
    #[automatically_derived]
    impl alloy_sol_types::SolInterface for DaveConsensusErrors {
        const NAME: &'static str = "DaveConsensusErrors";
        const MIN_DATA_LENGTH: usize = 0usize;
        const COUNT: usize = 29usize;
        #[inline]
        fn selector(&self) -> [u8; 4] {
            match self {
                Self::ApplicationForeclosed(_) => {
                    <ApplicationForeclosed as alloy_sol_types::SolError>::SELECTOR
                }
                Self::ApplicationMismatch(_) => {
                    <ApplicationMismatch as alloy_sol_types::SolError>::SELECTOR
                }
                Self::ApplicationNotDeployed(_) => {
                    <ApplicationNotDeployed as alloy_sol_types::SolError>::SELECTOR
                }
                Self::ApplicationReverted(_) => {
                    <ApplicationReverted as alloy_sol_types::SolError>::SELECTOR
                }
                Self::CallerIsNotSentry(_) => {
                    <CallerIsNotSentry as alloy_sol_types::SolError>::SELECTOR
                }
                Self::CallerIsNotSentryManager(_) => {
                    <CallerIsNotSentryManager as alloy_sol_types::SolError>::SELECTOR
                }
                Self::CannotRotateNonSentry(_) => {
                    <CannotRotateNonSentry as alloy_sol_types::SolError>::SELECTOR
                }
                Self::ClaimStagingPeriodNotOverYet(_) => {
                    <ClaimStagingPeriodNotOverYet as alloy_sol_types::SolError>::SELECTOR
                }
                Self::DataBlockTooLarge(_) => {
                    <DataBlockTooLarge as alloy_sol_types::SolError>::SELECTOR
                }
                Self::DriveSmallerThanData(_) => {
                    <DriveSmallerThanData as alloy_sol_types::SolError>::SELECTOR
                }
                Self::DriveSmallerThanDataBlock(_) => {
                    <DriveSmallerThanDataBlock as alloy_sol_types::SolError>::SELECTOR
                }
                Self::DriveTooLarge(_) => {
                    <DriveTooLarge as alloy_sol_types::SolError>::SELECTOR
                }
                Self::DuplicatedSentryAddress(_) => {
                    <DuplicatedSentryAddress as alloy_sol_types::SolError>::SELECTOR
                }
                Self::IllformedApplicationReturnData(_) => {
                    <IllformedApplicationReturnData as alloy_sol_types::SolError>::SELECTOR
                }
                Self::IncorrectEpochNumber(_) => {
                    <IncorrectEpochNumber as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InputBoxNotDeployed(_) => {
                    <InputBoxNotDeployed as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InputHashMismatch(_) => {
                    <InputHashMismatch as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidMachineMerkleProof(_) => {
                    <InvalidMachineMerkleProof as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidNodeIndex(_) => {
                    <InvalidNodeIndex as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidPostEpochMachineHtifTohostRegister(_) => {
                    <InvalidPostEpochMachineHtifTohostRegister as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidPostEpochMachineIflagsYRegister(_) => {
                    <InvalidPostEpochMachineIflagsYRegister as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidSiblingsArrayLength(_) => {
                    <InvalidSiblingsArrayLength as alloy_sol_types::SolError>::SELECTOR
                }
                Self::SentryAlreadyClaimed(_) => {
                    <SentryAlreadyClaimed as alloy_sol_types::SolError>::SELECTOR
                }
                Self::TournamentFailedNoWinner(_) => {
                    <TournamentFailedNoWinner as alloy_sol_types::SolError>::SELECTOR
                }
                Self::TournamentNotFinishedYet(_) => {
                    <TournamentNotFinishedYet as alloy_sol_types::SolError>::SELECTOR
                }
                Self::TournamentResultAlreadyStaged(_) => {
                    <TournamentResultAlreadyStaged as alloy_sol_types::SolError>::SELECTOR
                }
                Self::TournamentResultNotStaged(_) => {
                    <TournamentResultNotStaged as alloy_sol_types::SolError>::SELECTOR
                }
                Self::UnexpectedFinalStackDepth(_) => {
                    <UnexpectedFinalStackDepth as alloy_sol_types::SolError>::SELECTOR
                }
                Self::ZeroSentryAddress(_) => {
                    <ZeroSentryAddress as alloy_sol_types::SolError>::SELECTOR
                }
            }
        }
        #[inline]
        fn selector_at(i: usize) -> ::core::option::Option<[u8; 4]> {
            Self::SELECTORS.get(i).copied()
        }
        #[inline]
        fn valid_selector(selector: [u8; 4]) -> bool {
            Self::SELECTORS.binary_search(&selector).is_ok()
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw(
            selector: [u8; 4],
            data: &[u8],
        ) -> alloy_sol_types::Result<Self> {
            static DECODE_SHIMS: &[fn(
                &[u8],
            ) -> alloy_sol_types::Result<DaveConsensusErrors>] = &[
                {
                    fn ApplicationForeclosed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <ApplicationForeclosed as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::ApplicationForeclosed)
                    }
                    ApplicationForeclosed
                },
                {
                    fn IncorrectEpochNumber(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <IncorrectEpochNumber as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::IncorrectEpochNumber)
                    }
                    IncorrectEpochNumber
                },
                {
                    fn DriveTooLarge(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <DriveTooLarge as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::DriveTooLarge)
                    }
                    DriveTooLarge
                },
                {
                    fn ZeroSentryAddress(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <ZeroSentryAddress as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::ZeroSentryAddress)
                    }
                    ZeroSentryAddress
                },
                {
                    fn DuplicatedSentryAddress(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <DuplicatedSentryAddress as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::DuplicatedSentryAddress)
                    }
                    DuplicatedSentryAddress
                },
                {
                    fn ApplicationMismatch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <ApplicationMismatch as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::ApplicationMismatch)
                    }
                    ApplicationMismatch
                },
                {
                    fn InvalidMachineMerkleProof(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InvalidMachineMerkleProof as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::InvalidMachineMerkleProof)
                    }
                    InvalidMachineMerkleProof
                },
                {
                    fn DriveSmallerThanData(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <DriveSmallerThanData as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::DriveSmallerThanData)
                    }
                    DriveSmallerThanData
                },
                {
                    fn ApplicationNotDeployed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <ApplicationNotDeployed as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::ApplicationNotDeployed)
                    }
                    ApplicationNotDeployed
                },
                {
                    fn UnexpectedFinalStackDepth(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <UnexpectedFinalStackDepth as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::UnexpectedFinalStackDepth)
                    }
                    UnexpectedFinalStackDepth
                },
                {
                    fn InvalidNodeIndex(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InvalidNodeIndex as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::InvalidNodeIndex)
                    }
                    InvalidNodeIndex
                },
                {
                    fn CallerIsNotSentry(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <CallerIsNotSentry as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::CallerIsNotSentry)
                    }
                    CallerIsNotSentry
                },
                {
                    fn CannotRotateNonSentry(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <CannotRotateNonSentry as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::CannotRotateNonSentry)
                    }
                    CannotRotateNonSentry
                },
                {
                    fn TournamentNotFinishedYet(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <TournamentNotFinishedYet as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::TournamentNotFinishedYet)
                    }
                    TournamentNotFinishedYet
                },
                {
                    fn CallerIsNotSentryManager(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <CallerIsNotSentryManager as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::CallerIsNotSentryManager)
                    }
                    CallerIsNotSentryManager
                },
                {
                    fn InvalidPostEpochMachineIflagsYRegister(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InvalidPostEpochMachineIflagsYRegister as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(
                                DaveConsensusErrors::InvalidPostEpochMachineIflagsYRegister,
                            )
                    }
                    InvalidPostEpochMachineIflagsYRegister
                },
                {
                    fn InvalidSiblingsArrayLength(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InvalidSiblingsArrayLength as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::InvalidSiblingsArrayLength)
                    }
                    InvalidSiblingsArrayLength
                },
                {
                    fn DataBlockTooLarge(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <DataBlockTooLarge as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::DataBlockTooLarge)
                    }
                    DataBlockTooLarge
                },
                {
                    fn DriveSmallerThanDataBlock(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <DriveSmallerThanDataBlock as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::DriveSmallerThanDataBlock)
                    }
                    DriveSmallerThanDataBlock
                },
                {
                    fn IllformedApplicationReturnData(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <IllformedApplicationReturnData as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::IllformedApplicationReturnData)
                    }
                    IllformedApplicationReturnData
                },
                {
                    fn InvalidPostEpochMachineHtifTohostRegister(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InvalidPostEpochMachineHtifTohostRegister as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(
                                DaveConsensusErrors::InvalidPostEpochMachineHtifTohostRegister,
                            )
                    }
                    InvalidPostEpochMachineHtifTohostRegister
                },
                {
                    fn SentryAlreadyClaimed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <SentryAlreadyClaimed as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::SentryAlreadyClaimed)
                    }
                    SentryAlreadyClaimed
                },
                {
                    fn TournamentResultNotStaged(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <TournamentResultNotStaged as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::TournamentResultNotStaged)
                    }
                    TournamentResultNotStaged
                },
                {
                    fn InputHashMismatch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InputHashMismatch as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::InputHashMismatch)
                    }
                    InputHashMismatch
                },
                {
                    fn TournamentFailedNoWinner(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <TournamentFailedNoWinner as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::TournamentFailedNoWinner)
                    }
                    TournamentFailedNoWinner
                },
                {
                    fn InputBoxNotDeployed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InputBoxNotDeployed as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::InputBoxNotDeployed)
                    }
                    InputBoxNotDeployed
                },
                {
                    fn ClaimStagingPeriodNotOverYet(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <ClaimStagingPeriodNotOverYet as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::ClaimStagingPeriodNotOverYet)
                    }
                    ClaimStagingPeriodNotOverYet
                },
                {
                    fn TournamentResultAlreadyStaged(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <TournamentResultAlreadyStaged as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::TournamentResultAlreadyStaged)
                    }
                    TournamentResultAlreadyStaged
                },
                {
                    fn ApplicationReverted(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <ApplicationReverted as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(DaveConsensusErrors::ApplicationReverted)
                    }
                    ApplicationReverted
                },
            ];
            let Ok(idx) = Self::SELECTORS.binary_search(&selector) else {
                return Err(
                    alloy_sol_types::Error::unknown_selector(
                        <Self as alloy_sol_types::SolInterface>::NAME,
                        selector,
                    ),
                );
            };
            DECODE_SHIMS[idx](data)
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw_validate(
            selector: [u8; 4],
            data: &[u8],
        ) -> alloy_sol_types::Result<Self> {
            static DECODE_VALIDATE_SHIMS: &[fn(
                &[u8],
            ) -> alloy_sol_types::Result<DaveConsensusErrors>] = &[
                {
                    fn ApplicationForeclosed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <ApplicationForeclosed as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::ApplicationForeclosed)
                    }
                    ApplicationForeclosed
                },
                {
                    fn IncorrectEpochNumber(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <IncorrectEpochNumber as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::IncorrectEpochNumber)
                    }
                    IncorrectEpochNumber
                },
                {
                    fn DriveTooLarge(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <DriveTooLarge as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::DriveTooLarge)
                    }
                    DriveTooLarge
                },
                {
                    fn ZeroSentryAddress(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <ZeroSentryAddress as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::ZeroSentryAddress)
                    }
                    ZeroSentryAddress
                },
                {
                    fn DuplicatedSentryAddress(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <DuplicatedSentryAddress as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::DuplicatedSentryAddress)
                    }
                    DuplicatedSentryAddress
                },
                {
                    fn ApplicationMismatch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <ApplicationMismatch as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::ApplicationMismatch)
                    }
                    ApplicationMismatch
                },
                {
                    fn InvalidMachineMerkleProof(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InvalidMachineMerkleProof as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::InvalidMachineMerkleProof)
                    }
                    InvalidMachineMerkleProof
                },
                {
                    fn DriveSmallerThanData(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <DriveSmallerThanData as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::DriveSmallerThanData)
                    }
                    DriveSmallerThanData
                },
                {
                    fn ApplicationNotDeployed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <ApplicationNotDeployed as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::ApplicationNotDeployed)
                    }
                    ApplicationNotDeployed
                },
                {
                    fn UnexpectedFinalStackDepth(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <UnexpectedFinalStackDepth as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::UnexpectedFinalStackDepth)
                    }
                    UnexpectedFinalStackDepth
                },
                {
                    fn InvalidNodeIndex(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InvalidNodeIndex as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::InvalidNodeIndex)
                    }
                    InvalidNodeIndex
                },
                {
                    fn CallerIsNotSentry(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <CallerIsNotSentry as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::CallerIsNotSentry)
                    }
                    CallerIsNotSentry
                },
                {
                    fn CannotRotateNonSentry(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <CannotRotateNonSentry as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::CannotRotateNonSentry)
                    }
                    CannotRotateNonSentry
                },
                {
                    fn TournamentNotFinishedYet(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <TournamentNotFinishedYet as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::TournamentNotFinishedYet)
                    }
                    TournamentNotFinishedYet
                },
                {
                    fn CallerIsNotSentryManager(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <CallerIsNotSentryManager as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::CallerIsNotSentryManager)
                    }
                    CallerIsNotSentryManager
                },
                {
                    fn InvalidPostEpochMachineIflagsYRegister(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InvalidPostEpochMachineIflagsYRegister as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(
                                DaveConsensusErrors::InvalidPostEpochMachineIflagsYRegister,
                            )
                    }
                    InvalidPostEpochMachineIflagsYRegister
                },
                {
                    fn InvalidSiblingsArrayLength(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InvalidSiblingsArrayLength as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::InvalidSiblingsArrayLength)
                    }
                    InvalidSiblingsArrayLength
                },
                {
                    fn DataBlockTooLarge(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <DataBlockTooLarge as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::DataBlockTooLarge)
                    }
                    DataBlockTooLarge
                },
                {
                    fn DriveSmallerThanDataBlock(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <DriveSmallerThanDataBlock as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::DriveSmallerThanDataBlock)
                    }
                    DriveSmallerThanDataBlock
                },
                {
                    fn IllformedApplicationReturnData(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <IllformedApplicationReturnData as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::IllformedApplicationReturnData)
                    }
                    IllformedApplicationReturnData
                },
                {
                    fn InvalidPostEpochMachineHtifTohostRegister(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InvalidPostEpochMachineHtifTohostRegister as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(
                                DaveConsensusErrors::InvalidPostEpochMachineHtifTohostRegister,
                            )
                    }
                    InvalidPostEpochMachineHtifTohostRegister
                },
                {
                    fn SentryAlreadyClaimed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <SentryAlreadyClaimed as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::SentryAlreadyClaimed)
                    }
                    SentryAlreadyClaimed
                },
                {
                    fn TournamentResultNotStaged(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <TournamentResultNotStaged as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::TournamentResultNotStaged)
                    }
                    TournamentResultNotStaged
                },
                {
                    fn InputHashMismatch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InputHashMismatch as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::InputHashMismatch)
                    }
                    InputHashMismatch
                },
                {
                    fn TournamentFailedNoWinner(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <TournamentFailedNoWinner as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::TournamentFailedNoWinner)
                    }
                    TournamentFailedNoWinner
                },
                {
                    fn InputBoxNotDeployed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <InputBoxNotDeployed as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::InputBoxNotDeployed)
                    }
                    InputBoxNotDeployed
                },
                {
                    fn ClaimStagingPeriodNotOverYet(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <ClaimStagingPeriodNotOverYet as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::ClaimStagingPeriodNotOverYet)
                    }
                    ClaimStagingPeriodNotOverYet
                },
                {
                    fn TournamentResultAlreadyStaged(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <TournamentResultAlreadyStaged as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::TournamentResultAlreadyStaged)
                    }
                    TournamentResultAlreadyStaged
                },
                {
                    fn ApplicationReverted(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<DaveConsensusErrors> {
                        <ApplicationReverted as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(DaveConsensusErrors::ApplicationReverted)
                    }
                    ApplicationReverted
                },
            ];
            let Ok(idx) = Self::SELECTORS.binary_search(&selector) else {
                return Err(
                    alloy_sol_types::Error::unknown_selector(
                        <Self as alloy_sol_types::SolInterface>::NAME,
                        selector,
                    ),
                );
            };
            DECODE_VALIDATE_SHIMS[idx](data)
        }
        #[inline]
        fn abi_encoded_size(&self) -> usize {
            match self {
                Self::ApplicationForeclosed(inner) => {
                    <ApplicationForeclosed as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::ApplicationMismatch(inner) => {
                    <ApplicationMismatch as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::ApplicationNotDeployed(inner) => {
                    <ApplicationNotDeployed as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::ApplicationReverted(inner) => {
                    <ApplicationReverted as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::CallerIsNotSentry(inner) => {
                    <CallerIsNotSentry as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::CallerIsNotSentryManager(inner) => {
                    <CallerIsNotSentryManager as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::CannotRotateNonSentry(inner) => {
                    <CannotRotateNonSentry as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::ClaimStagingPeriodNotOverYet(inner) => {
                    <ClaimStagingPeriodNotOverYet as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::DataBlockTooLarge(inner) => {
                    <DataBlockTooLarge as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::DriveSmallerThanData(inner) => {
                    <DriveSmallerThanData as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::DriveSmallerThanDataBlock(inner) => {
                    <DriveSmallerThanDataBlock as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::DriveTooLarge(inner) => {
                    <DriveTooLarge as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::DuplicatedSentryAddress(inner) => {
                    <DuplicatedSentryAddress as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::IllformedApplicationReturnData(inner) => {
                    <IllformedApplicationReturnData as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::IncorrectEpochNumber(inner) => {
                    <IncorrectEpochNumber as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::InputBoxNotDeployed(inner) => {
                    <InputBoxNotDeployed as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::InputHashMismatch(inner) => {
                    <InputHashMismatch as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::InvalidMachineMerkleProof(inner) => {
                    <InvalidMachineMerkleProof as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::InvalidNodeIndex(inner) => {
                    <InvalidNodeIndex as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::InvalidPostEpochMachineHtifTohostRegister(inner) => {
                    <InvalidPostEpochMachineHtifTohostRegister as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::InvalidPostEpochMachineIflagsYRegister(inner) => {
                    <InvalidPostEpochMachineIflagsYRegister as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::InvalidSiblingsArrayLength(inner) => {
                    <InvalidSiblingsArrayLength as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::SentryAlreadyClaimed(inner) => {
                    <SentryAlreadyClaimed as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::TournamentFailedNoWinner(inner) => {
                    <TournamentFailedNoWinner as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::TournamentNotFinishedYet(inner) => {
                    <TournamentNotFinishedYet as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::TournamentResultAlreadyStaged(inner) => {
                    <TournamentResultAlreadyStaged as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::TournamentResultNotStaged(inner) => {
                    <TournamentResultNotStaged as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::UnexpectedFinalStackDepth(inner) => {
                    <UnexpectedFinalStackDepth as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::ZeroSentryAddress(inner) => {
                    <ZeroSentryAddress as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
            }
        }
        #[inline]
        fn abi_encode_raw(&self, out: &mut alloy_sol_types::private::Vec<u8>) {
            match self {
                Self::ApplicationForeclosed(inner) => {
                    <ApplicationForeclosed as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::ApplicationMismatch(inner) => {
                    <ApplicationMismatch as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::ApplicationNotDeployed(inner) => {
                    <ApplicationNotDeployed as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::ApplicationReverted(inner) => {
                    <ApplicationReverted as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::CallerIsNotSentry(inner) => {
                    <CallerIsNotSentry as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::CallerIsNotSentryManager(inner) => {
                    <CallerIsNotSentryManager as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::CannotRotateNonSentry(inner) => {
                    <CannotRotateNonSentry as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::ClaimStagingPeriodNotOverYet(inner) => {
                    <ClaimStagingPeriodNotOverYet as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::DataBlockTooLarge(inner) => {
                    <DataBlockTooLarge as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::DriveSmallerThanData(inner) => {
                    <DriveSmallerThanData as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::DriveSmallerThanDataBlock(inner) => {
                    <DriveSmallerThanDataBlock as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::DriveTooLarge(inner) => {
                    <DriveTooLarge as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::DuplicatedSentryAddress(inner) => {
                    <DuplicatedSentryAddress as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::IllformedApplicationReturnData(inner) => {
                    <IllformedApplicationReturnData as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::IncorrectEpochNumber(inner) => {
                    <IncorrectEpochNumber as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::InputBoxNotDeployed(inner) => {
                    <InputBoxNotDeployed as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::InputHashMismatch(inner) => {
                    <InputHashMismatch as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::InvalidMachineMerkleProof(inner) => {
                    <InvalidMachineMerkleProof as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::InvalidNodeIndex(inner) => {
                    <InvalidNodeIndex as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::InvalidPostEpochMachineHtifTohostRegister(inner) => {
                    <InvalidPostEpochMachineHtifTohostRegister as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::InvalidPostEpochMachineIflagsYRegister(inner) => {
                    <InvalidPostEpochMachineIflagsYRegister as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::InvalidSiblingsArrayLength(inner) => {
                    <InvalidSiblingsArrayLength as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::SentryAlreadyClaimed(inner) => {
                    <SentryAlreadyClaimed as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::TournamentFailedNoWinner(inner) => {
                    <TournamentFailedNoWinner as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::TournamentNotFinishedYet(inner) => {
                    <TournamentNotFinishedYet as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::TournamentResultAlreadyStaged(inner) => {
                    <TournamentResultAlreadyStaged as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::TournamentResultNotStaged(inner) => {
                    <TournamentResultNotStaged as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::UnexpectedFinalStackDepth(inner) => {
                    <UnexpectedFinalStackDepth as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::ZeroSentryAddress(inner) => {
                    <ZeroSentryAddress as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
            }
        }
    }
    ///Container for all the [`DaveConsensus`](self) events.
    #[derive(Clone)]
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub enum DaveConsensusEvents {
        #[allow(missing_docs)]
        ConsensusCreation(ConsensusCreation),
        #[allow(missing_docs)]
        EpochSealed(EpochSealed),
        #[allow(missing_docs)]
        EpochStaged(EpochStaged),
        #[allow(missing_docs)]
        SentryClaim(SentryClaim),
        #[allow(missing_docs)]
        SentryRotation(SentryRotation),
    }
    impl DaveConsensusEvents {
        /// All the selectors of this enum.
        ///
        /// Note that the selectors might not be in the same order as the variants.
        /// No guarantees are made about the order of the selectors.
        ///
        /// Prefer using `SolInterface` methods instead.
        pub const SELECTORS: &'static [[u8; 32usize]] = &[
            [
                10u8, 36u8, 45u8, 166u8, 112u8, 111u8, 171u8, 30u8, 213u8, 44u8, 250u8,
                240u8, 71u8, 212u8, 147u8, 155u8, 140u8, 122u8, 202u8, 193u8, 254u8,
                143u8, 247u8, 93u8, 145u8, 23u8, 88u8, 173u8, 243u8, 69u8, 189u8, 218u8,
            ],
            [
                19u8, 189u8, 79u8, 223u8, 232u8, 216u8, 169u8, 108u8, 68u8, 225u8, 248u8,
                200u8, 153u8, 205u8, 232u8, 242u8, 174u8, 84u8, 156u8, 96u8, 180u8,
                118u8, 134u8, 49u8, 241u8, 168u8, 133u8, 65u8, 248u8, 91u8, 236u8, 98u8,
            ],
            [
                28u8, 87u8, 113u8, 55u8, 76u8, 126u8, 48u8, 215u8, 37u8, 70u8, 235u8,
                173u8, 162u8, 55u8, 56u8, 82u8, 184u8, 60u8, 146u8, 242u8, 228u8, 13u8,
                162u8, 232u8, 152u8, 127u8, 5u8, 159u8, 167u8, 50u8, 104u8, 45u8,
            ],
            [
                169u8, 29u8, 11u8, 104u8, 192u8, 10u8, 19u8, 37u8, 133u8, 204u8, 8u8,
                0u8, 123u8, 70u8, 255u8, 95u8, 10u8, 188u8, 98u8, 47u8, 82u8, 134u8,
                181u8, 112u8, 17u8, 73u8, 179u8, 55u8, 132u8, 118u8, 76u8, 237u8,
            ],
            [
                175u8, 104u8, 70u8, 62u8, 22u8, 203u8, 85u8, 149u8, 164u8, 66u8, 20u8,
                190u8, 168u8, 211u8, 102u8, 236u8, 247u8, 205u8, 52u8, 16u8, 38u8, 156u8,
                80u8, 249u8, 44u8, 16u8, 75u8, 80u8, 167u8, 130u8, 157u8, 170u8,
            ],
        ];
        /// The names of the variants in the same order as `SELECTORS`.
        pub const VARIANT_NAMES: &'static [&'static str] = &[
            ::core::stringify!(SentryClaim),
            ::core::stringify!(EpochStaged),
            ::core::stringify!(SentryRotation),
            ::core::stringify!(EpochSealed),
            ::core::stringify!(ConsensusCreation),
        ];
        /// The signatures in the same order as `SELECTORS`.
        pub const SIGNATURES: &'static [&'static str] = &[
            <SentryClaim as alloy_sol_types::SolEvent>::SIGNATURE,
            <EpochStaged as alloy_sol_types::SolEvent>::SIGNATURE,
            <SentryRotation as alloy_sol_types::SolEvent>::SIGNATURE,
            <EpochSealed as alloy_sol_types::SolEvent>::SIGNATURE,
            <ConsensusCreation as alloy_sol_types::SolEvent>::SIGNATURE,
        ];
        /// Returns the signature for the given selector, if known.
        #[inline]
        pub fn signature_by_selector(
            selector: [u8; 32usize],
        ) -> ::core::option::Option<&'static str> {
            match Self::SELECTORS.binary_search(&selector) {
                ::core::result::Result::Ok(idx) => {
                    ::core::option::Option::Some(Self::SIGNATURES[idx])
                }
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            }
        }
        /// Returns the enum variant name for the given selector, if known.
        #[inline]
        pub fn name_by_selector(
            selector: [u8; 32usize],
        ) -> ::core::option::Option<&'static str> {
            let sig = Self::signature_by_selector(selector)?;
            sig.split_once('(').map(|(name, _)| name)
        }
    }
    #[automatically_derived]
    impl alloy_sol_types::SolEventInterface for DaveConsensusEvents {
        const NAME: &'static str = "DaveConsensusEvents";
        const COUNT: usize = 5usize;
        fn decode_raw_log(
            topics: &[alloy_sol_types::Word],
            data: &[u8],
        ) -> alloy_sol_types::Result<Self> {
            match topics.first().copied() {
                Some(
                    <ConsensusCreation as alloy_sol_types::SolEvent>::SIGNATURE_HASH,
                ) => {
                    <ConsensusCreation as alloy_sol_types::SolEvent>::decode_raw_log(
                            topics,
                            data,
                        )
                        .map(Self::ConsensusCreation)
                }
                Some(<EpochSealed as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <EpochSealed as alloy_sol_types::SolEvent>::decode_raw_log(
                            topics,
                            data,
                        )
                        .map(Self::EpochSealed)
                }
                Some(<EpochStaged as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <EpochStaged as alloy_sol_types::SolEvent>::decode_raw_log(
                            topics,
                            data,
                        )
                        .map(Self::EpochStaged)
                }
                Some(<SentryClaim as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <SentryClaim as alloy_sol_types::SolEvent>::decode_raw_log(
                            topics,
                            data,
                        )
                        .map(Self::SentryClaim)
                }
                Some(<SentryRotation as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <SentryRotation as alloy_sol_types::SolEvent>::decode_raw_log(
                            topics,
                            data,
                        )
                        .map(Self::SentryRotation)
                }
                _ => {
                    alloy_sol_types::private::Err(alloy_sol_types::Error::InvalidLog {
                        name: <Self as alloy_sol_types::SolEventInterface>::NAME,
                        log: alloy_sol_types::private::Box::new(
                            alloy_sol_types::private::LogData::new_unchecked(
                                topics.to_vec(),
                                data.to_vec().into(),
                            ),
                        ),
                    })
                }
            }
        }
    }
    #[automatically_derived]
    impl alloy_sol_types::private::IntoLogData for DaveConsensusEvents {
        fn to_log_data(&self) -> alloy_sol_types::private::LogData {
            match self {
                Self::ConsensusCreation(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::EpochSealed(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::EpochStaged(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::SentryClaim(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::SentryRotation(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
            }
        }
        fn into_log_data(self) -> alloy_sol_types::private::LogData {
            match self {
                Self::ConsensusCreation(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::EpochSealed(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::EpochStaged(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::SentryClaim(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::SentryRotation(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
            }
        }
    }
    use alloy::contract as alloy_contract;
    /**Creates a new wrapper around an on-chain [`DaveConsensus`](self) contract instance.

See the [wrapper's documentation](`DaveConsensusInstance`) for more details.*/
    #[inline]
    pub const fn new<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(
        address: alloy_sol_types::private::Address,
        __provider: P,
    ) -> DaveConsensusInstance<P, N> {
        DaveConsensusInstance::<P, N>::new(address, __provider)
    }
    /**Deploys this contract using the given `provider` and constructor arguments, if any.

Returns a new instance of the contract, if the deployment was successful.

For more fine-grained control over the deployment process, use [`deploy_builder`] instead.*/
    #[inline]
    pub fn deploy<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(
        __provider: P,
        inputBox: alloy::sol_types::private::Address,
        appContract: alloy::sol_types::private::Address,
        tournamentFactory: alloy::sol_types::private::Address,
        initialMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        claimStagingPeriod: alloy::sol_types::private::primitives::aliases::U256,
        sentryManager: alloy::sol_types::private::Address,
        sentries: alloy::sol_types::private::Vec<alloy::sol_types::private::Address>,
    ) -> impl ::core::future::Future<
        Output = alloy_contract::Result<DaveConsensusInstance<P, N>>,
    > {
        DaveConsensusInstance::<
            P,
            N,
        >::deploy(
            __provider,
            inputBox,
            appContract,
            tournamentFactory,
            initialMachineStateHash,
            claimStagingPeriod,
            sentryManager,
            sentries,
        )
    }
    /**Creates a `RawCallBuilder` for deploying this contract using the given `provider`
and constructor arguments, if any.

This is a simple wrapper around creating a `RawCallBuilder` with the data set to
the bytecode concatenated with the constructor's ABI-encoded arguments.*/
    #[inline]
    pub fn deploy_builder<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(
        __provider: P,
        inputBox: alloy::sol_types::private::Address,
        appContract: alloy::sol_types::private::Address,
        tournamentFactory: alloy::sol_types::private::Address,
        initialMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        claimStagingPeriod: alloy::sol_types::private::primitives::aliases::U256,
        sentryManager: alloy::sol_types::private::Address,
        sentries: alloy::sol_types::private::Vec<alloy::sol_types::private::Address>,
    ) -> alloy_contract::RawCallBuilder<P, N> {
        DaveConsensusInstance::<
            P,
            N,
        >::deploy_builder(
            __provider,
            inputBox,
            appContract,
            tournamentFactory,
            initialMachineStateHash,
            claimStagingPeriod,
            sentryManager,
            sentries,
        )
    }
    /**A [`DaveConsensus`](self) instance.

Contains type-safe methods for interacting with an on-chain instance of the
[`DaveConsensus`](self) contract located at a given `address`, using a given
provider `P`.

If the contract bytecode is available (see the [`sol!`](alloy_sol_types::sol!)
documentation on how to provide it), the `deploy` and `deploy_builder` methods can
be used to deploy a new instance of the contract.

See the [module-level documentation](self) for all the available methods.*/
    #[derive(Clone)]
    pub struct DaveConsensusInstance<P, N = alloy_contract::private::Ethereum> {
        address: alloy_sol_types::private::Address,
        provider: P,
        _network: ::core::marker::PhantomData<N>,
    }
    #[automatically_derived]
    impl<P, N> ::core::fmt::Debug for DaveConsensusInstance<P, N> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            f.debug_tuple("DaveConsensusInstance").field(&self.address).finish()
        }
    }
    /// Instantiation and getters/setters.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > DaveConsensusInstance<P, N> {
        /**Creates a new wrapper around an on-chain [`DaveConsensus`](self) contract instance.

See the [wrapper's documentation](`DaveConsensusInstance`) for more details.*/
        #[inline]
        pub const fn new(
            address: alloy_sol_types::private::Address,
            __provider: P,
        ) -> Self {
            Self {
                address,
                provider: __provider,
                _network: ::core::marker::PhantomData,
            }
        }
        /**Deploys this contract using the given `provider` and constructor arguments, if any.

Returns a new instance of the contract, if the deployment was successful.

For more fine-grained control over the deployment process, use [`deploy_builder`] instead.*/
        #[inline]
        pub async fn deploy(
            __provider: P,
            inputBox: alloy::sol_types::private::Address,
            appContract: alloy::sol_types::private::Address,
            tournamentFactory: alloy::sol_types::private::Address,
            initialMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            claimStagingPeriod: alloy::sol_types::private::primitives::aliases::U256,
            sentryManager: alloy::sol_types::private::Address,
            sentries: alloy::sol_types::private::Vec<alloy::sol_types::private::Address>,
        ) -> alloy_contract::Result<DaveConsensusInstance<P, N>> {
            let call_builder = Self::deploy_builder(
                __provider,
                inputBox,
                appContract,
                tournamentFactory,
                initialMachineStateHash,
                claimStagingPeriod,
                sentryManager,
                sentries,
            );
            let contract_address = call_builder.deploy().await?;
            Ok(Self::new(contract_address, call_builder.provider))
        }
        /**Creates a `RawCallBuilder` for deploying this contract using the given `provider`
and constructor arguments, if any.

This is a simple wrapper around creating a `RawCallBuilder` with the data set to
the bytecode concatenated with the constructor's ABI-encoded arguments.*/
        #[inline]
        pub fn deploy_builder(
            __provider: P,
            inputBox: alloy::sol_types::private::Address,
            appContract: alloy::sol_types::private::Address,
            tournamentFactory: alloy::sol_types::private::Address,
            initialMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            claimStagingPeriod: alloy::sol_types::private::primitives::aliases::U256,
            sentryManager: alloy::sol_types::private::Address,
            sentries: alloy::sol_types::private::Vec<alloy::sol_types::private::Address>,
        ) -> alloy_contract::RawCallBuilder<P, N> {
            alloy_contract::RawCallBuilder::new_raw_deploy(
                __provider,
                [
                    &BYTECODE[..],
                    &alloy_sol_types::SolConstructor::abi_encode(
                        &constructorCall {
                            inputBox,
                            appContract,
                            tournamentFactory,
                            initialMachineStateHash,
                            claimStagingPeriod,
                            sentryManager,
                            sentries,
                        },
                    )[..],
                ]
                    .concat()
                    .into(),
            )
        }
        /// Returns a reference to the address.
        #[inline]
        pub const fn address(&self) -> &alloy_sol_types::private::Address {
            &self.address
        }
        /// Sets the address.
        #[inline]
        pub fn set_address(&mut self, address: alloy_sol_types::private::Address) {
            self.address = address;
        }
        /// Sets the address and returns `self`.
        pub fn at(mut self, address: alloy_sol_types::private::Address) -> Self {
            self.set_address(address);
            self
        }
        /// Returns a reference to the provider.
        #[inline]
        pub const fn provider(&self) -> &P {
            &self.provider
        }
    }
    impl<P: ::core::clone::Clone, N> DaveConsensusInstance<&P, N> {
        /// Clones the provider and returns a new instance with the cloned provider.
        #[inline]
        pub fn with_cloned_provider(self) -> DaveConsensusInstance<P, N> {
            DaveConsensusInstance {
                address: self.address,
                provider: ::core::clone::Clone::clone(&self.provider),
                _network: ::core::marker::PhantomData,
            }
        }
    }
    /// Function calls.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > DaveConsensusInstance<P, N> {
        /// Creates a new call builder using this contract instance's provider and address.
        ///
        /// Note that the call can be any function call, not just those defined in this
        /// contract. Prefer using the other methods for building type-safe contract calls.
        pub fn call_builder<C: alloy_sol_types::SolCall>(
            &self,
            call: &C,
        ) -> alloy_contract::SolCallBuilder<&P, C, N> {
            alloy_contract::SolCallBuilder::new_sol(&self.provider, &self.address, call)
        }
        ///Creates a new call builder for the [`acceptStagedTournamentResult`] function.
        pub fn acceptStagedTournamentResult(
            &self,
            epochNumber: alloy::sol_types::private::primitives::aliases::U256,
        ) -> alloy_contract::SolCallBuilder<&P, acceptStagedTournamentResultCall, N> {
            self.call_builder(
                &acceptStagedTournamentResultCall {
                    epochNumber,
                },
            )
        }
        ///Creates a new call builder for the [`canAcceptStagedTournamentResult`] function.
        pub fn canAcceptStagedTournamentResult(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, canAcceptStagedTournamentResultCall, N> {
            self.call_builder(&canAcceptStagedTournamentResultCall)
        }
        ///Creates a new call builder for the [`canStageTournamentResult`] function.
        pub fn canStageTournamentResult(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, canStageTournamentResultCall, N> {
            self.call_builder(&canStageTournamentResultCall)
        }
        ///Creates a new call builder for the [`getApplicationContract`] function.
        pub fn getApplicationContract(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getApplicationContractCall, N> {
            self.call_builder(&getApplicationContractCall)
        }
        ///Creates a new call builder for the [`getClaimStagingPeriod`] function.
        pub fn getClaimStagingPeriod(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getClaimStagingPeriodCall, N> {
            self.call_builder(&getClaimStagingPeriodCall)
        }
        ///Creates a new call builder for the [`getCurrentSealedEpoch`] function.
        pub fn getCurrentSealedEpoch(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getCurrentSealedEpochCall, N> {
            self.call_builder(&getCurrentSealedEpochCall)
        }
        ///Creates a new call builder for the [`getDeploymentBlockNumber`] function.
        pub fn getDeploymentBlockNumber(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getDeploymentBlockNumberCall, N> {
            self.call_builder(&getDeploymentBlockNumberCall)
        }
        ///Creates a new call builder for the [`getInputBox`] function.
        pub fn getInputBox(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getInputBoxCall, N> {
            self.call_builder(&getInputBoxCall)
        }
        ///Creates a new call builder for the [`getLastFinalizedMachineMerkleRoot`] function.
        pub fn getLastFinalizedMachineMerkleRoot(
            &self,
            appContract: alloy::sol_types::private::Address,
        ) -> alloy_contract::SolCallBuilder<
            &P,
            getLastFinalizedMachineMerkleRootCall,
            N,
        > {
            self.call_builder(
                &getLastFinalizedMachineMerkleRootCall {
                    appContract,
                },
            )
        }
        ///Creates a new call builder for the [`getNumberOfSentries`] function.
        pub fn getNumberOfSentries(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getNumberOfSentriesCall, N> {
            self.call_builder(&getNumberOfSentriesCall)
        }
        ///Creates a new call builder for the [`getSentryById`] function.
        pub fn getSentryById(
            &self,
            sentryId: alloy::sol_types::private::primitives::aliases::U256,
        ) -> alloy_contract::SolCallBuilder<&P, getSentryByIdCall, N> {
            self.call_builder(&getSentryByIdCall { sentryId })
        }
        ///Creates a new call builder for the [`getSentryClaimCount`] function.
        pub fn getSentryClaimCount(
            &self,
            epochNumber: alloy::sol_types::private::primitives::aliases::U256,
            postEpochMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        ) -> alloy_contract::SolCallBuilder<&P, getSentryClaimCountCall, N> {
            self.call_builder(
                &getSentryClaimCountCall {
                    epochNumber,
                    postEpochMachineStateHash,
                },
            )
        }
        ///Creates a new call builder for the [`getSentryId`] function.
        pub fn getSentryId(
            &self,
            sentry: alloy::sol_types::private::Address,
        ) -> alloy_contract::SolCallBuilder<&P, getSentryIdCall, N> {
            self.call_builder(&getSentryIdCall { sentry })
        }
        ///Creates a new call builder for the [`getSentryManager`] function.
        pub fn getSentryManager(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getSentryManagerCall, N> {
            self.call_builder(&getSentryManagerCall)
        }
        ///Creates a new call builder for the [`getTournamentFactory`] function.
        pub fn getTournamentFactory(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getTournamentFactoryCall, N> {
            self.call_builder(&getTournamentFactoryCall)
        }
        ///Creates a new call builder for the [`hasSentryClaimedInEpoch`] function.
        pub fn hasSentryClaimedInEpoch(
            &self,
            epochNumber: alloy::sol_types::private::primitives::aliases::U256,
            sentryId: alloy::sol_types::private::primitives::aliases::U256,
        ) -> alloy_contract::SolCallBuilder<&P, hasSentryClaimedInEpochCall, N> {
            self.call_builder(
                &hasSentryClaimedInEpochCall {
                    epochNumber,
                    sentryId,
                },
            )
        }
        ///Creates a new call builder for the [`isOutputsMerkleRootValid`] function.
        pub fn isOutputsMerkleRootValid(
            &self,
            appContract: alloy::sol_types::private::Address,
            outputsMerkleRoot: alloy::sol_types::private::FixedBytes<32>,
        ) -> alloy_contract::SolCallBuilder<&P, isOutputsMerkleRootValidCall, N> {
            self.call_builder(
                &isOutputsMerkleRootValidCall {
                    appContract,
                    outputsMerkleRoot,
                },
            )
        }
        ///Creates a new call builder for the [`provideMerkleRootOfInput`] function.
        pub fn provideMerkleRootOfInput(
            &self,
            inputIndexWithinEpoch: alloy::sol_types::private::primitives::aliases::U256,
            input: alloy::sol_types::private::Bytes,
        ) -> alloy_contract::SolCallBuilder<&P, provideMerkleRootOfInputCall, N> {
            self.call_builder(
                &provideMerkleRootOfInputCall {
                    inputIndexWithinEpoch,
                    input,
                },
            )
        }
        ///Creates a new call builder for the [`rotateSentry`] function.
        pub fn rotateSentry(
            &self,
            currentSentry: alloy::sol_types::private::Address,
            newSentry: alloy::sol_types::private::Address,
        ) -> alloy_contract::SolCallBuilder<&P, rotateSentryCall, N> {
            self.call_builder(
                &rotateSentryCall {
                    currentSentry,
                    newSentry,
                },
            )
        }
        ///Creates a new call builder for the [`stageTournamentResult`] function.
        pub fn stageTournamentResult(
            &self,
            epochNumber: alloy::sol_types::private::primitives::aliases::U256,
            proof: <MachineValidityProof as alloy::sol_types::SolType>::RustType,
        ) -> alloy_contract::SolCallBuilder<&P, stageTournamentResultCall, N> {
            self.call_builder(
                &stageTournamentResultCall {
                    epochNumber,
                    proof,
                },
            )
        }
        ///Creates a new call builder for the [`submitSentryClaim`] function.
        pub fn submitSentryClaim(
            &self,
            epochNumber: alloy::sol_types::private::primitives::aliases::U256,
            postEpochMachineStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        ) -> alloy_contract::SolCallBuilder<&P, submitSentryClaimCall, N> {
            self.call_builder(
                &submitSentryClaimCall {
                    epochNumber,
                    postEpochMachineStateHash,
                },
            )
        }
        ///Creates a new call builder for the [`supportsInterface`] function.
        pub fn supportsInterface(
            &self,
            interfaceId: alloy::sol_types::private::FixedBytes<4>,
        ) -> alloy_contract::SolCallBuilder<&P, supportsInterfaceCall, N> {
            self.call_builder(
                &supportsInterfaceCall {
                    interfaceId,
                },
            )
        }
        ///Creates a new call builder for the [`version`] function.
        pub fn version(&self) -> alloy_contract::SolCallBuilder<&P, versionCall, N> {
            self.call_builder(&versionCall)
        }
        ///Creates a new call builder for the [`wasInputFinalized`] function.
        pub fn wasInputFinalized(
            &self,
            appContract: alloy::sol_types::private::Address,
            inputIndex: alloy::sol_types::private::primitives::aliases::U256,
            _2: alloy::sol_types::private::primitives::aliases::U256,
        ) -> alloy_contract::SolCallBuilder<&P, wasInputFinalizedCall, N> {
            self.call_builder(
                &wasInputFinalizedCall {
                    appContract,
                    inputIndex,
                    _2,
                },
            )
        }
    }
    /// Event filters.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > DaveConsensusInstance<P, N> {
        /// Creates a new event filter using this contract instance's provider and address.
        ///
        /// Note that the type can be any event, not just those defined in this contract.
        /// Prefer using the other methods for building type-safe event filters.
        pub fn event_filter<E: alloy_sol_types::SolEvent>(
            &self,
        ) -> alloy_contract::Event<&P, E, N> {
            alloy_contract::Event::new_sol(&self.provider, &self.address)
        }
        ///Creates a new event filter for the [`ConsensusCreation`] event.
        pub fn ConsensusCreation_filter(
            &self,
        ) -> alloy_contract::Event<&P, ConsensusCreation, N> {
            self.event_filter::<ConsensusCreation>()
        }
        ///Creates a new event filter for the [`EpochSealed`] event.
        pub fn EpochSealed_filter(&self) -> alloy_contract::Event<&P, EpochSealed, N> {
            self.event_filter::<EpochSealed>()
        }
        ///Creates a new event filter for the [`EpochStaged`] event.
        pub fn EpochStaged_filter(&self) -> alloy_contract::Event<&P, EpochStaged, N> {
            self.event_filter::<EpochStaged>()
        }
        ///Creates a new event filter for the [`SentryClaim`] event.
        pub fn SentryClaim_filter(&self) -> alloy_contract::Event<&P, SentryClaim, N> {
            self.event_filter::<SentryClaim>()
        }
        ///Creates a new event filter for the [`SentryRotation`] event.
        pub fn SentryRotation_filter(
            &self,
        ) -> alloy_contract::Event<&P, SentryRotation, N> {
            self.event_filter::<SentryRotation>()
        }
    }
}
