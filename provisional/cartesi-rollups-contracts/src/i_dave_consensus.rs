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

interface IDaveConsensus {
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
    function version() external view returns (uint64 major, uint64 minor, uint64 patch, string memory preRelease, string memory buildMetadata);
    function wasInputFinalized(address appContract, uint256 inputIndex, uint256 blockNumber) external view returns (bool);
}
```

...which was generated by the following JSON ABI:
```json
[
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
    "stateMutability": "view"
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
        "name": "blockNumber",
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
pub mod IDaveConsensus {
    use super::*;
    use alloy::sol_types as alloy_sol_types;
    /// The creation / init bytecode of the contract.
    ///
    /// ```text
    ///0x
    /// ```
    #[rustfmt::skip]
    #[allow(clippy::all)]
    pub static BYTECODE: alloy_sol_types::private::Bytes = alloy_sol_types::private::Bytes::from_static(
        b"",
    );
    /// The runtime bytecode of the contract, as deployed on the network.
    ///
    /// ```text
    ///0x
    /// ```
    #[rustfmt::skip]
    #[allow(clippy::all)]
    pub static DEPLOYED_BYTECODE: alloy_sol_types::private::Bytes = alloy_sol_types::private::Bytes::from_static(
        b"",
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
function version() external view returns (uint64 major, uint64 minor, uint64 patch, string memory preRelease, string memory buildMetadata);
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
function wasInputFinalized(address appContract, uint256 inputIndex, uint256 blockNumber) external view returns (bool);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct wasInputFinalizedCall {
        #[allow(missing_docs)]
        pub appContract: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub inputIndex: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub blockNumber: alloy::sol_types::private::primitives::aliases::U256,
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
                    (value.appContract, value.inputIndex, value.blockNumber)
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
                        blockNumber: tuple.2,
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
                    > as alloy_sol_types::SolType>::tokenize(&self.blockNumber),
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
    ///Container for all the [`IDaveConsensus`](self) function calls.
    #[derive(Clone)]
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive()]
    pub enum IDaveConsensusCalls {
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
    impl IDaveConsensusCalls {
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
    impl alloy_sol_types::SolInterface for IDaveConsensusCalls {
        const NAME: &'static str = "IDaveConsensusCalls";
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
            ) -> alloy_sol_types::Result<IDaveConsensusCalls>] = &[
                {
                    fn getInputBox(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getInputBoxCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::getInputBox)
                    }
                    getInputBox
                },
                {
                    fn supportsInterface(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <supportsInterfaceCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::supportsInterface)
                    }
                    supportsInterface
                },
                {
                    fn getSentryManager(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getSentryManagerCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::getSentryManager)
                    }
                    getSentryManager
                },
                {
                    fn getCurrentSealedEpoch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getCurrentSealedEpochCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::getCurrentSealedEpoch)
                    }
                    getCurrentSealedEpoch
                },
                {
                    fn wasInputFinalized(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <wasInputFinalizedCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::wasInputFinalized)
                    }
                    wasInputFinalized
                },
                {
                    fn getSentryClaimCount(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getSentryClaimCountCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::getSentryClaimCount)
                    }
                    getSentryClaimCount
                },
                {
                    fn getSentryById(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getSentryByIdCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::getSentryById)
                    }
                    getSentryById
                },
                {
                    fn version(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <versionCall as alloy_sol_types::SolCall>::abi_decode_raw(data)
                            .map(IDaveConsensusCalls::version)
                    }
                    version
                },
                {
                    fn acceptStagedTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <acceptStagedTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::acceptStagedTournamentResult)
                    }
                    acceptStagedTournamentResult
                },
                {
                    fn getLastFinalizedMachineMerkleRoot(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getLastFinalizedMachineMerkleRootCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::getLastFinalizedMachineMerkleRoot)
                    }
                    getLastFinalizedMachineMerkleRoot
                },
                {
                    fn canStageTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <canStageTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::canStageTournamentResult)
                    }
                    canStageTournamentResult
                },
                {
                    fn provideMerkleRootOfInput(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <provideMerkleRootOfInputCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::provideMerkleRootOfInput)
                    }
                    provideMerkleRootOfInput
                },
                {
                    fn getTournamentFactory(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getTournamentFactoryCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::getTournamentFactory)
                    }
                    getTournamentFactory
                },
                {
                    fn getSentryId(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getSentryIdCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::getSentryId)
                    }
                    getSentryId
                },
                {
                    fn submitSentryClaim(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <submitSentryClaimCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::submitSentryClaim)
                    }
                    submitSentryClaim
                },
                {
                    fn getClaimStagingPeriod(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getClaimStagingPeriodCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::getClaimStagingPeriod)
                    }
                    getClaimStagingPeriod
                },
                {
                    fn canAcceptStagedTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <canAcceptStagedTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::canAcceptStagedTournamentResult)
                    }
                    canAcceptStagedTournamentResult
                },
                {
                    fn getDeploymentBlockNumber(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getDeploymentBlockNumberCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::getDeploymentBlockNumber)
                    }
                    getDeploymentBlockNumber
                },
                {
                    fn hasSentryClaimedInEpoch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <hasSentryClaimedInEpochCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::hasSentryClaimedInEpoch)
                    }
                    hasSentryClaimedInEpoch
                },
                {
                    fn rotateSentry(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <rotateSentryCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::rotateSentry)
                    }
                    rotateSentry
                },
                {
                    fn getApplicationContract(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getApplicationContractCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::getApplicationContract)
                    }
                    getApplicationContract
                },
                {
                    fn stageTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <stageTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::stageTournamentResult)
                    }
                    stageTournamentResult
                },
                {
                    fn isOutputsMerkleRootValid(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <isOutputsMerkleRootValidCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::isOutputsMerkleRootValid)
                    }
                    isOutputsMerkleRootValid
                },
                {
                    fn getNumberOfSentries(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getNumberOfSentriesCall as alloy_sol_types::SolCall>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusCalls::getNumberOfSentries)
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
            ) -> alloy_sol_types::Result<IDaveConsensusCalls>] = &[
                {
                    fn getInputBox(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getInputBoxCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::getInputBox)
                    }
                    getInputBox
                },
                {
                    fn supportsInterface(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <supportsInterfaceCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::supportsInterface)
                    }
                    supportsInterface
                },
                {
                    fn getSentryManager(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getSentryManagerCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::getSentryManager)
                    }
                    getSentryManager
                },
                {
                    fn getCurrentSealedEpoch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getCurrentSealedEpochCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::getCurrentSealedEpoch)
                    }
                    getCurrentSealedEpoch
                },
                {
                    fn wasInputFinalized(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <wasInputFinalizedCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::wasInputFinalized)
                    }
                    wasInputFinalized
                },
                {
                    fn getSentryClaimCount(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getSentryClaimCountCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::getSentryClaimCount)
                    }
                    getSentryClaimCount
                },
                {
                    fn getSentryById(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getSentryByIdCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::getSentryById)
                    }
                    getSentryById
                },
                {
                    fn version(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <versionCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::version)
                    }
                    version
                },
                {
                    fn acceptStagedTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <acceptStagedTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::acceptStagedTournamentResult)
                    }
                    acceptStagedTournamentResult
                },
                {
                    fn getLastFinalizedMachineMerkleRoot(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getLastFinalizedMachineMerkleRootCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::getLastFinalizedMachineMerkleRoot)
                    }
                    getLastFinalizedMachineMerkleRoot
                },
                {
                    fn canStageTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <canStageTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::canStageTournamentResult)
                    }
                    canStageTournamentResult
                },
                {
                    fn provideMerkleRootOfInput(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <provideMerkleRootOfInputCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::provideMerkleRootOfInput)
                    }
                    provideMerkleRootOfInput
                },
                {
                    fn getTournamentFactory(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getTournamentFactoryCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::getTournamentFactory)
                    }
                    getTournamentFactory
                },
                {
                    fn getSentryId(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getSentryIdCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::getSentryId)
                    }
                    getSentryId
                },
                {
                    fn submitSentryClaim(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <submitSentryClaimCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::submitSentryClaim)
                    }
                    submitSentryClaim
                },
                {
                    fn getClaimStagingPeriod(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getClaimStagingPeriodCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::getClaimStagingPeriod)
                    }
                    getClaimStagingPeriod
                },
                {
                    fn canAcceptStagedTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <canAcceptStagedTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::canAcceptStagedTournamentResult)
                    }
                    canAcceptStagedTournamentResult
                },
                {
                    fn getDeploymentBlockNumber(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getDeploymentBlockNumberCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::getDeploymentBlockNumber)
                    }
                    getDeploymentBlockNumber
                },
                {
                    fn hasSentryClaimedInEpoch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <hasSentryClaimedInEpochCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::hasSentryClaimedInEpoch)
                    }
                    hasSentryClaimedInEpoch
                },
                {
                    fn rotateSentry(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <rotateSentryCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::rotateSentry)
                    }
                    rotateSentry
                },
                {
                    fn getApplicationContract(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getApplicationContractCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::getApplicationContract)
                    }
                    getApplicationContract
                },
                {
                    fn stageTournamentResult(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <stageTournamentResultCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::stageTournamentResult)
                    }
                    stageTournamentResult
                },
                {
                    fn isOutputsMerkleRootValid(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <isOutputsMerkleRootValidCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::isOutputsMerkleRootValid)
                    }
                    isOutputsMerkleRootValid
                },
                {
                    fn getNumberOfSentries(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusCalls> {
                        <getNumberOfSentriesCall as alloy_sol_types::SolCall>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusCalls::getNumberOfSentries)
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
    ///Container for all the [`IDaveConsensus`](self) custom errors.
    #[derive(Clone)]
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub enum IDaveConsensusErrors {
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
    impl IDaveConsensusErrors {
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
    impl alloy_sol_types::SolInterface for IDaveConsensusErrors {
        const NAME: &'static str = "IDaveConsensusErrors";
        const MIN_DATA_LENGTH: usize = 0usize;
        const COUNT: usize = 28usize;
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
            ) -> alloy_sol_types::Result<IDaveConsensusErrors>] = &[
                {
                    fn ApplicationForeclosed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <ApplicationForeclosed as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::ApplicationForeclosed)
                    }
                    ApplicationForeclosed
                },
                {
                    fn IncorrectEpochNumber(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <IncorrectEpochNumber as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::IncorrectEpochNumber)
                    }
                    IncorrectEpochNumber
                },
                {
                    fn DriveTooLarge(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <DriveTooLarge as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::DriveTooLarge)
                    }
                    DriveTooLarge
                },
                {
                    fn ZeroSentryAddress(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <ZeroSentryAddress as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::ZeroSentryAddress)
                    }
                    ZeroSentryAddress
                },
                {
                    fn DuplicatedSentryAddress(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <DuplicatedSentryAddress as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::DuplicatedSentryAddress)
                    }
                    DuplicatedSentryAddress
                },
                {
                    fn ApplicationMismatch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <ApplicationMismatch as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::ApplicationMismatch)
                    }
                    ApplicationMismatch
                },
                {
                    fn InvalidMachineMerkleProof(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InvalidMachineMerkleProof as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::InvalidMachineMerkleProof)
                    }
                    InvalidMachineMerkleProof
                },
                {
                    fn DriveSmallerThanData(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <DriveSmallerThanData as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::DriveSmallerThanData)
                    }
                    DriveSmallerThanData
                },
                {
                    fn ApplicationNotDeployed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <ApplicationNotDeployed as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::ApplicationNotDeployed)
                    }
                    ApplicationNotDeployed
                },
                {
                    fn UnexpectedFinalStackDepth(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <UnexpectedFinalStackDepth as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::UnexpectedFinalStackDepth)
                    }
                    UnexpectedFinalStackDepth
                },
                {
                    fn InvalidNodeIndex(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InvalidNodeIndex as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::InvalidNodeIndex)
                    }
                    InvalidNodeIndex
                },
                {
                    fn CallerIsNotSentry(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <CallerIsNotSentry as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::CallerIsNotSentry)
                    }
                    CallerIsNotSentry
                },
                {
                    fn CannotRotateNonSentry(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <CannotRotateNonSentry as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::CannotRotateNonSentry)
                    }
                    CannotRotateNonSentry
                },
                {
                    fn TournamentNotFinishedYet(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <TournamentNotFinishedYet as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::TournamentNotFinishedYet)
                    }
                    TournamentNotFinishedYet
                },
                {
                    fn CallerIsNotSentryManager(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <CallerIsNotSentryManager as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::CallerIsNotSentryManager)
                    }
                    CallerIsNotSentryManager
                },
                {
                    fn InvalidPostEpochMachineIflagsYRegister(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InvalidPostEpochMachineIflagsYRegister as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(
                                IDaveConsensusErrors::InvalidPostEpochMachineIflagsYRegister,
                            )
                    }
                    InvalidPostEpochMachineIflagsYRegister
                },
                {
                    fn InvalidSiblingsArrayLength(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InvalidSiblingsArrayLength as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::InvalidSiblingsArrayLength)
                    }
                    InvalidSiblingsArrayLength
                },
                {
                    fn DataBlockTooLarge(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <DataBlockTooLarge as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::DataBlockTooLarge)
                    }
                    DataBlockTooLarge
                },
                {
                    fn DriveSmallerThanDataBlock(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <DriveSmallerThanDataBlock as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::DriveSmallerThanDataBlock)
                    }
                    DriveSmallerThanDataBlock
                },
                {
                    fn IllformedApplicationReturnData(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <IllformedApplicationReturnData as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::IllformedApplicationReturnData)
                    }
                    IllformedApplicationReturnData
                },
                {
                    fn InvalidPostEpochMachineHtifTohostRegister(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InvalidPostEpochMachineHtifTohostRegister as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(
                                IDaveConsensusErrors::InvalidPostEpochMachineHtifTohostRegister,
                            )
                    }
                    InvalidPostEpochMachineHtifTohostRegister
                },
                {
                    fn SentryAlreadyClaimed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <SentryAlreadyClaimed as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::SentryAlreadyClaimed)
                    }
                    SentryAlreadyClaimed
                },
                {
                    fn TournamentResultNotStaged(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <TournamentResultNotStaged as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::TournamentResultNotStaged)
                    }
                    TournamentResultNotStaged
                },
                {
                    fn InputHashMismatch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InputHashMismatch as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::InputHashMismatch)
                    }
                    InputHashMismatch
                },
                {
                    fn InputBoxNotDeployed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InputBoxNotDeployed as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::InputBoxNotDeployed)
                    }
                    InputBoxNotDeployed
                },
                {
                    fn ClaimStagingPeriodNotOverYet(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <ClaimStagingPeriodNotOverYet as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::ClaimStagingPeriodNotOverYet)
                    }
                    ClaimStagingPeriodNotOverYet
                },
                {
                    fn TournamentResultAlreadyStaged(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <TournamentResultAlreadyStaged as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::TournamentResultAlreadyStaged)
                    }
                    TournamentResultAlreadyStaged
                },
                {
                    fn ApplicationReverted(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <ApplicationReverted as alloy_sol_types::SolError>::abi_decode_raw(
                                data,
                            )
                            .map(IDaveConsensusErrors::ApplicationReverted)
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
            ) -> alloy_sol_types::Result<IDaveConsensusErrors>] = &[
                {
                    fn ApplicationForeclosed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <ApplicationForeclosed as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::ApplicationForeclosed)
                    }
                    ApplicationForeclosed
                },
                {
                    fn IncorrectEpochNumber(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <IncorrectEpochNumber as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::IncorrectEpochNumber)
                    }
                    IncorrectEpochNumber
                },
                {
                    fn DriveTooLarge(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <DriveTooLarge as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::DriveTooLarge)
                    }
                    DriveTooLarge
                },
                {
                    fn ZeroSentryAddress(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <ZeroSentryAddress as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::ZeroSentryAddress)
                    }
                    ZeroSentryAddress
                },
                {
                    fn DuplicatedSentryAddress(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <DuplicatedSentryAddress as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::DuplicatedSentryAddress)
                    }
                    DuplicatedSentryAddress
                },
                {
                    fn ApplicationMismatch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <ApplicationMismatch as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::ApplicationMismatch)
                    }
                    ApplicationMismatch
                },
                {
                    fn InvalidMachineMerkleProof(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InvalidMachineMerkleProof as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::InvalidMachineMerkleProof)
                    }
                    InvalidMachineMerkleProof
                },
                {
                    fn DriveSmallerThanData(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <DriveSmallerThanData as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::DriveSmallerThanData)
                    }
                    DriveSmallerThanData
                },
                {
                    fn ApplicationNotDeployed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <ApplicationNotDeployed as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::ApplicationNotDeployed)
                    }
                    ApplicationNotDeployed
                },
                {
                    fn UnexpectedFinalStackDepth(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <UnexpectedFinalStackDepth as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::UnexpectedFinalStackDepth)
                    }
                    UnexpectedFinalStackDepth
                },
                {
                    fn InvalidNodeIndex(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InvalidNodeIndex as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::InvalidNodeIndex)
                    }
                    InvalidNodeIndex
                },
                {
                    fn CallerIsNotSentry(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <CallerIsNotSentry as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::CallerIsNotSentry)
                    }
                    CallerIsNotSentry
                },
                {
                    fn CannotRotateNonSentry(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <CannotRotateNonSentry as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::CannotRotateNonSentry)
                    }
                    CannotRotateNonSentry
                },
                {
                    fn TournamentNotFinishedYet(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <TournamentNotFinishedYet as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::TournamentNotFinishedYet)
                    }
                    TournamentNotFinishedYet
                },
                {
                    fn CallerIsNotSentryManager(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <CallerIsNotSentryManager as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::CallerIsNotSentryManager)
                    }
                    CallerIsNotSentryManager
                },
                {
                    fn InvalidPostEpochMachineIflagsYRegister(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InvalidPostEpochMachineIflagsYRegister as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(
                                IDaveConsensusErrors::InvalidPostEpochMachineIflagsYRegister,
                            )
                    }
                    InvalidPostEpochMachineIflagsYRegister
                },
                {
                    fn InvalidSiblingsArrayLength(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InvalidSiblingsArrayLength as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::InvalidSiblingsArrayLength)
                    }
                    InvalidSiblingsArrayLength
                },
                {
                    fn DataBlockTooLarge(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <DataBlockTooLarge as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::DataBlockTooLarge)
                    }
                    DataBlockTooLarge
                },
                {
                    fn DriveSmallerThanDataBlock(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <DriveSmallerThanDataBlock as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::DriveSmallerThanDataBlock)
                    }
                    DriveSmallerThanDataBlock
                },
                {
                    fn IllformedApplicationReturnData(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <IllformedApplicationReturnData as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::IllformedApplicationReturnData)
                    }
                    IllformedApplicationReturnData
                },
                {
                    fn InvalidPostEpochMachineHtifTohostRegister(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InvalidPostEpochMachineHtifTohostRegister as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(
                                IDaveConsensusErrors::InvalidPostEpochMachineHtifTohostRegister,
                            )
                    }
                    InvalidPostEpochMachineHtifTohostRegister
                },
                {
                    fn SentryAlreadyClaimed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <SentryAlreadyClaimed as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::SentryAlreadyClaimed)
                    }
                    SentryAlreadyClaimed
                },
                {
                    fn TournamentResultNotStaged(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <TournamentResultNotStaged as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::TournamentResultNotStaged)
                    }
                    TournamentResultNotStaged
                },
                {
                    fn InputHashMismatch(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InputHashMismatch as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::InputHashMismatch)
                    }
                    InputHashMismatch
                },
                {
                    fn InputBoxNotDeployed(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <InputBoxNotDeployed as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::InputBoxNotDeployed)
                    }
                    InputBoxNotDeployed
                },
                {
                    fn ClaimStagingPeriodNotOverYet(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <ClaimStagingPeriodNotOverYet as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::ClaimStagingPeriodNotOverYet)
                    }
                    ClaimStagingPeriodNotOverYet
                },
                {
                    fn TournamentResultAlreadyStaged(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <TournamentResultAlreadyStaged as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::TournamentResultAlreadyStaged)
                    }
                    TournamentResultAlreadyStaged
                },
                {
                    fn ApplicationReverted(
                        data: &[u8],
                    ) -> alloy_sol_types::Result<IDaveConsensusErrors> {
                        <ApplicationReverted as alloy_sol_types::SolError>::abi_decode_raw_validate(
                                data,
                            )
                            .map(IDaveConsensusErrors::ApplicationReverted)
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
    ///Container for all the [`IDaveConsensus`](self) events.
    #[derive(Clone)]
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub enum IDaveConsensusEvents {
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
    impl IDaveConsensusEvents {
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
    impl alloy_sol_types::SolEventInterface for IDaveConsensusEvents {
        const NAME: &'static str = "IDaveConsensusEvents";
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
    impl alloy_sol_types::private::IntoLogData for IDaveConsensusEvents {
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
    /**Creates a new wrapper around an on-chain [`IDaveConsensus`](self) contract instance.

See the [wrapper's documentation](`IDaveConsensusInstance`) for more details.*/
    #[inline]
    pub const fn new<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(
        address: alloy_sol_types::private::Address,
        __provider: P,
    ) -> IDaveConsensusInstance<P, N> {
        IDaveConsensusInstance::<P, N>::new(address, __provider)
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
    ) -> impl ::core::future::Future<
        Output = alloy_contract::Result<IDaveConsensusInstance<P, N>>,
    > {
        IDaveConsensusInstance::<P, N>::deploy(__provider)
    }
    /**Creates a `RawCallBuilder` for deploying this contract using the given `provider`
and constructor arguments, if any.

This is a simple wrapper around creating a `RawCallBuilder` with the data set to
the bytecode concatenated with the constructor's ABI-encoded arguments.*/
    #[inline]
    pub fn deploy_builder<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(__provider: P) -> alloy_contract::RawCallBuilder<P, N> {
        IDaveConsensusInstance::<P, N>::deploy_builder(__provider)
    }
    /**A [`IDaveConsensus`](self) instance.

Contains type-safe methods for interacting with an on-chain instance of the
[`IDaveConsensus`](self) contract located at a given `address`, using a given
provider `P`.

If the contract bytecode is available (see the [`sol!`](alloy_sol_types::sol!)
documentation on how to provide it), the `deploy` and `deploy_builder` methods can
be used to deploy a new instance of the contract.

See the [module-level documentation](self) for all the available methods.*/
    #[derive(Clone)]
    pub struct IDaveConsensusInstance<P, N = alloy_contract::private::Ethereum> {
        address: alloy_sol_types::private::Address,
        provider: P,
        _network: ::core::marker::PhantomData<N>,
    }
    #[automatically_derived]
    impl<P, N> ::core::fmt::Debug for IDaveConsensusInstance<P, N> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            f.debug_tuple("IDaveConsensusInstance").field(&self.address).finish()
        }
    }
    /// Instantiation and getters/setters.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > IDaveConsensusInstance<P, N> {
        /**Creates a new wrapper around an on-chain [`IDaveConsensus`](self) contract instance.

See the [wrapper's documentation](`IDaveConsensusInstance`) for more details.*/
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
        ) -> alloy_contract::Result<IDaveConsensusInstance<P, N>> {
            let call_builder = Self::deploy_builder(__provider);
            let contract_address = call_builder.deploy().await?;
            Ok(Self::new(contract_address, call_builder.provider))
        }
        /**Creates a `RawCallBuilder` for deploying this contract using the given `provider`
and constructor arguments, if any.

This is a simple wrapper around creating a `RawCallBuilder` with the data set to
the bytecode concatenated with the constructor's ABI-encoded arguments.*/
        #[inline]
        pub fn deploy_builder(__provider: P) -> alloy_contract::RawCallBuilder<P, N> {
            alloy_contract::RawCallBuilder::new_raw_deploy(
                __provider,
                ::core::clone::Clone::clone(&BYTECODE),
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
    impl<P: ::core::clone::Clone, N> IDaveConsensusInstance<&P, N> {
        /// Clones the provider and returns a new instance with the cloned provider.
        #[inline]
        pub fn with_cloned_provider(self) -> IDaveConsensusInstance<P, N> {
            IDaveConsensusInstance {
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
    > IDaveConsensusInstance<P, N> {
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
            blockNumber: alloy::sol_types::private::primitives::aliases::U256,
        ) -> alloy_contract::SolCallBuilder<&P, wasInputFinalizedCall, N> {
            self.call_builder(
                &wasInputFinalizedCall {
                    appContract,
                    inputIndex,
                    blockNumber,
                },
            )
        }
    }
    /// Event filters.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > IDaveConsensusInstance<P, N> {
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
