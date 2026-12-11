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
            pub const NAME: &'static str = stringify!(Hash);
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
library Match {
    enum Phase { UNINITIALIZED, BISECTING, READY_TO_SEAL, SEALED }
    type IdHash is bytes32;
    struct Id { Tree.Node commitmentOne; Tree.Node commitmentTwo; }
}
```*/
#[allow(
    non_camel_case_types,
    non_snake_case,
    clippy::pub_underscore_fields,
    clippy::style,
    clippy::empty_structs_with_brackets
)]
pub mod Match {
    use super::*;
    use alloy::sol_types as alloy_sol_types;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
enum Phase { UNINITIALIZED, BISECTING, READY_TO_SEAL, SEALED }
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone, Copy)]
    #[repr(u8)]
    pub enum Phase {
        UNINITIALIZED,
        BISECTING,
        READY_TO_SEAL,
        SEALED,
        /// Invalid variant.
        ///
        /// This is only used when decoding an out-of-range `u8` value.
        #[doc(hidden)]
        #[serde(other)]
        __Invalid = u8::MAX,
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
        impl ::core::convert::From<Phase> for u8 {
            #[inline]
            fn from(v: Phase) -> Self {
                v as u8
            }
        }
        #[automatically_derived]
        impl ::core::convert::TryFrom<u8> for Phase {
            type Error = alloy_sol_types::Error;
            #[inline]
            fn try_from(value: u8) -> alloy_sol_types::Result<Self> {
                match value {
                    0u8 => ::core::result::Result::Ok(Self::UNINITIALIZED),
                    1u8 => ::core::result::Result::Ok(Self::BISECTING),
                    2u8 => ::core::result::Result::Ok(Self::READY_TO_SEAL),
                    3u8 => ::core::result::Result::Ok(Self::SEALED),
                    value => {
                        ::core::result::Result::Err(alloy_sol_types::Error::InvalidEnumValue {
                            name: "Phase",
                            value,
                            max: 3u8,
                        })
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for Phase {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Phase> for Phase {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'_> {
                alloy_sol_types::Word::with_last_byte(*self as u8).into()
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::eip712_data_word(&(*self as u8))
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                out.push(*self as u8);
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for Phase {
            type RustType = Phase;
            type Token<'a> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::SOL_NAME;
            const ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::type_check(token)?;
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(*token),
                    )
                    .map(::core::mem::drop)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(token),
                    )
                    .unwrap_or(Self::__Invalid)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for Phase {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(&(*rust as u8))
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &(*rust as u8),
                    out,
                );
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic(&(*rust as u8))
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolEnum for Phase {
            const COUNT: usize = 4usize;
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct IdHash(alloy::sol_types::private::FixedBytes<32>);
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<IdHash>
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
        impl IdHash {
            /// The Solidity type name.
            pub const NAME: &'static str = stringify!(IdHash);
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
        impl From<alloy::sol_types::private::FixedBytes<32>> for IdHash {
            fn from(value: alloy::sol_types::private::FixedBytes<32>) -> Self {
                Self::from_underlying(value)
            }
        }
        #[automatically_derived]
        impl From<IdHash> for alloy::sol_types::private::FixedBytes<32> {
            fn from(value: IdHash) -> Self {
                value.into_underlying()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for IdHash {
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
        impl alloy_sol_types::EventTopic for IdHash {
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
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**```solidity
struct Id { Tree.Node commitmentOne; Tree.Node commitmentTwo; }
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct Id {
        #[allow(missing_docs)]
        pub commitmentOne: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub commitmentTwo: <Tree::Node as alloy::sol_types::SolType>::RustType,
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
        type UnderlyingSolTuple<'a> = (Tree::Node, Tree::Node);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<Id> for UnderlyingRustTuple<'_> {
            fn from(value: Id) -> Self {
                (value.commitmentOne, value.commitmentTwo)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for Id {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    commitmentOne: tuple.0,
                    commitmentTwo: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for Id {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Self> for Id {
            #[inline]
            fn stv_to_tokens(&self) -> <Self as alloy_sol_types::SolType>::Token<'_> {
                (
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.commitmentOne,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.commitmentTwo,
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
        impl alloy_sol_types::SolType for Id {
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
        impl alloy_sol_types::SolStruct for Id {
            const NAME: &'static str = "Id";
            #[inline]
            fn eip712_root_type() -> alloy_sol_types::private::Cow<'static, str> {
                alloy_sol_types::private::Cow::Borrowed(
                    "Id(bytes32 commitmentOne,bytes32 commitmentTwo)",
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
                    <Tree::Node as alloy_sol_types::SolType>::eip712_data_word(
                            &self.commitmentOne,
                        )
                        .0,
                    <Tree::Node as alloy_sol_types::SolType>::eip712_data_word(
                            &self.commitmentTwo,
                        )
                        .0,
                ]
                    .concat()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for Id {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                0usize
                    + <Tree::Node as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.commitmentOne,
                    )
                    + <Tree::Node as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.commitmentTwo,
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
                <Tree::Node as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.commitmentOne,
                    out,
                );
                <Tree::Node as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.commitmentTwo,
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
    use alloy::contract as alloy_contract;
    /**Creates a new wrapper around an on-chain [`Match`](self) contract instance.

See the [wrapper's documentation](`MatchInstance`) for more details.*/
    #[inline]
    pub const fn new<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(address: alloy_sol_types::private::Address, __provider: P) -> MatchInstance<P, N> {
        MatchInstance::<P, N>::new(address, __provider)
    }
    /**A [`Match`](self) instance.

Contains type-safe methods for interacting with an on-chain instance of the
[`Match`](self) contract located at a given `address`, using a given
provider `P`.

If the contract bytecode is available (see the [`sol!`](alloy_sol_types::sol!)
documentation on how to provide it), the `deploy` and `deploy_builder` methods can
be used to deploy a new instance of the contract.

See the [module-level documentation](self) for all the available methods.*/
    #[derive(Clone)]
    pub struct MatchInstance<P, N = alloy_contract::private::Ethereum> {
        address: alloy_sol_types::private::Address,
        provider: P,
        _network: ::core::marker::PhantomData<N>,
    }
    #[automatically_derived]
    impl<P, N> ::core::fmt::Debug for MatchInstance<P, N> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            f.debug_tuple("MatchInstance").field(&self.address).finish()
        }
    }
    /// Instantiation and getters/setters.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > MatchInstance<P, N> {
        /**Creates a new wrapper around an on-chain [`Match`](self) contract instance.

See the [wrapper's documentation](`MatchInstance`) for more details.*/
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
    impl<P: ::core::clone::Clone, N> MatchInstance<&P, N> {
        /// Clones the provider and returns a new instance with the cloned provider.
        #[inline]
        pub fn with_cloned_provider(self) -> MatchInstance<P, N> {
            MatchInstance {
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
    > MatchInstance<P, N> {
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
    > MatchInstance<P, N> {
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
library Time {
    type Duration is uint64;
    type Instant is uint64;
}
```*/
#[allow(
    non_camel_case_types,
    non_snake_case,
    clippy::pub_underscore_fields,
    clippy::style,
    clippy::empty_structs_with_brackets
)]
pub mod Time {
    use super::*;
    use alloy::sol_types as alloy_sol_types;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct Duration(u64);
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Duration> for u64 {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy::sol_types::sol_data::Uint<
                64,
            > as alloy_sol_types::SolType>::Token<'_> {
                alloy_sol_types::private::SolTypeValue::<
                    alloy::sol_types::sol_data::Uint<64>,
                >::stv_to_tokens(self)
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::SolType>::tokenize(self)
                    .0
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::SolType>::abi_encode_packed_to(self, out)
            }
            #[inline]
            fn stv_abi_packed_encoded_size(&self) -> usize {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::SolType>::abi_encoded_size(self)
            }
        }
        impl Duration {
            /// The Solidity type name.
            pub const NAME: &'static str = stringify!(Duration);
            /// Convert from the underlying value type.
            #[inline]
            pub const fn from_underlying(value: u64) -> Self {
                Self(value)
            }
            /// Return the underlying value.
            #[inline]
            pub const fn into_underlying(self) -> u64 {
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
        impl From<u64> for Duration {
            fn from(value: u64) -> Self {
                Self::from_underlying(value)
            }
        }
        #[automatically_derived]
        impl From<Duration> for u64 {
            fn from(value: Duration) -> Self {
                value.into_underlying()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for Duration {
            type RustType = u64;
            type Token<'a> = <alloy::sol_types::sol_data::Uint<
                64,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = Self::NAME;
            const ENCODED_SIZE: Option<usize> = <alloy::sol_types::sol_data::Uint<
                64,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: Option<usize> = <alloy::sol_types::sol_data::Uint<
                64,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::SolType>::type_check(token)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::SolType>::detokenize(token)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for Duration {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(rust)
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(rust, out)
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::EventTopic>::encode_topic(rust)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct Instant(u64);
    const _: () = {
        use alloy::sol_types as alloy_sol_types;
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Instant> for u64 {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy::sol_types::sol_data::Uint<
                64,
            > as alloy_sol_types::SolType>::Token<'_> {
                alloy_sol_types::private::SolTypeValue::<
                    alloy::sol_types::sol_data::Uint<64>,
                >::stv_to_tokens(self)
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::SolType>::tokenize(self)
                    .0
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::SolType>::abi_encode_packed_to(self, out)
            }
            #[inline]
            fn stv_abi_packed_encoded_size(&self) -> usize {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::SolType>::abi_encoded_size(self)
            }
        }
        impl Instant {
            /// The Solidity type name.
            pub const NAME: &'static str = stringify!(Instant);
            /// Convert from the underlying value type.
            #[inline]
            pub const fn from_underlying(value: u64) -> Self {
                Self(value)
            }
            /// Return the underlying value.
            #[inline]
            pub const fn into_underlying(self) -> u64 {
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
        impl From<u64> for Instant {
            fn from(value: u64) -> Self {
                Self::from_underlying(value)
            }
        }
        #[automatically_derived]
        impl From<Instant> for u64 {
            fn from(value: Instant) -> Self {
                value.into_underlying()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for Instant {
            type RustType = u64;
            type Token<'a> = <alloy::sol_types::sol_data::Uint<
                64,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = Self::NAME;
            const ENCODED_SIZE: Option<usize> = <alloy::sol_types::sol_data::Uint<
                64,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: Option<usize> = <alloy::sol_types::sol_data::Uint<
                64,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::SolType>::type_check(token)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::SolType>::detokenize(token)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for Instant {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(rust)
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(rust, out)
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::EventTopic>::encode_topic(rust)
            }
        }
    };
    use alloy::contract as alloy_contract;
    /**Creates a new wrapper around an on-chain [`Time`](self) contract instance.

See the [wrapper's documentation](`TimeInstance`) for more details.*/
    #[inline]
    pub const fn new<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(address: alloy_sol_types::private::Address, __provider: P) -> TimeInstance<P, N> {
        TimeInstance::<P, N>::new(address, __provider)
    }
    /**A [`Time`](self) instance.

Contains type-safe methods for interacting with an on-chain instance of the
[`Time`](self) contract located at a given `address`, using a given
provider `P`.

If the contract bytecode is available (see the [`sol!`](alloy_sol_types::sol!)
documentation on how to provide it), the `deploy` and `deploy_builder` methods can
be used to deploy a new instance of the contract.

See the [module-level documentation](self) for all the available methods.*/
    #[derive(Clone)]
    pub struct TimeInstance<P, N = alloy_contract::private::Ethereum> {
        address: alloy_sol_types::private::Address,
        provider: P,
        _network: ::core::marker::PhantomData<N>,
    }
    #[automatically_derived]
    impl<P, N> ::core::fmt::Debug for TimeInstance<P, N> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            f.debug_tuple("TimeInstance").field(&self.address).finish()
        }
    }
    /// Instantiation and getters/setters.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > TimeInstance<P, N> {
        /**Creates a new wrapper around an on-chain [`Time`](self) contract instance.

See the [wrapper's documentation](`TimeInstance`) for more details.*/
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
    impl<P: ::core::clone::Clone, N> TimeInstance<&P, N> {
        /// Clones the provider and returns a new instance with the cloned provider.
        #[inline]
        pub fn with_cloned_provider(self) -> TimeInstance<P, N> {
            TimeInstance {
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
    > TimeInstance<P, N> {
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
    > TimeInstance<P, N> {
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
            pub const NAME: &'static str = stringify!(Node);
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

library Match {
    enum Phase { UNINITIALIZED, BISECTING, READY_TO_SEAL, SEALED }
    type IdHash is bytes32;
    struct Id {
        Tree.Node commitmentOne;
        Tree.Node commitmentTwo;
    }
}

library Time {
    type Duration is uint64;
    type Instant is uint64;
}

library Tree {
    type Node is bytes32;
}

interface ITournament {
    enum BondDisposition { TOURNAMENT_RUNNING, NO_WINNER, RECOVERABLE, RECOVERED }
    enum CommitmentSide { ONE, TWO }
    enum InnerTournamentDisposition { UNSETTLED, WINNER, ELIMINABLE }
    enum MatchDeletionReason { STEP, TIMEOUT, CHILD_TOURNAMENT }
    enum MatchTimeoutOutcome { NONE, ONE_WINS, TWO_WINS, ELIMINATE_BOTH }
    enum TournamentKind { LEAF, NON_LEAF }
    enum TournamentStanding { MATCHES_ACTIVE, AWAITING_CLOSURE, ROOT_WINNER, ROOT_FAILED, INNER_WINNER, INNER_ELIMINABLE_NO_WINNER, INNER_ELIMINABLE_WINNER_EXPIRED }
    enum WinnerCommitment { NONE, ONE, TWO }
    struct BisectingMatchView {
        Tree.Node revealingParent;
        Tree.Node waitingLeft;
        Tree.Node waitingRight;
        uint256 segmentStartPosition;
        uint256 segmentStartCycle;
        uint64 currentHeight;
        CommitmentSide responder;
    }
    struct CommitmentStandingView {
        bool joined;
        Machine.Hash finalState;
        address claimer;
        bool clockRunning;
        Time.Instant clockDeadline;
        Time.Duration clockAllowance;
    }
    struct InnerResultView {
        InnerTournamentDisposition disposition;
        Tree.Node parentCommitment;
        Time.Duration pausedAllowance;
    }
    struct ReadyToSealMatchView {
        Tree.Node revealingParent;
        Tree.Node waitingLeft;
        Tree.Node waitingRight;
        uint256 segmentStartPosition;
        uint256 segmentStartCycle;
        CommitmentSide responder;
    }
    struct SealedMatchView {
        Machine.Hash agreeState;
        uint256 divergencePosition;
        uint256 divergenceCycle;
        Machine.Hash finalStateOne;
        Machine.Hash finalStateTwo;
    }
    struct TournamentDescriptor {
        Machine.Hash initialHash;
        uint256 baseCycle;
        uint64 log2Stride;
        uint64 height;
        uint64 level;
        TournamentKind kind;
        Time.Instant startInstant;
        Time.Duration allowance;
    }
    struct TournamentStandingView {
        TournamentStanding standing;
        bool acceptsJoins;
        bool hasCandidate;
        Tree.Node candidate;
        Machine.Hash finalState;
        Tree.Node parentCommitment;
        Time.Instant finishedAt;
        Time.Instant winnerExpiresAt;
    }

    error CannotAdvanceTimedOutClock();
    error ChildTournamentCannotBeEliminated();
    error ChildTournamentMustBeEliminated();
    error ChildTournamentNotFinished();
    error ClockAlreadyInitialized();
    error CommitmentProofWrongSize(uint256 treeHeight, uint256 siblingsLength);
    error CommitmentStateMismatch(Tree.Node expected, Tree.Node computed);
    error IncorrectAgreeState(Machine.Hash initialState, Machine.Hash agreeState);
    error InsufficientBond();
    error InvalidChildrenNodes(Tree.Node expectedParent, Tree.Node leftChild, Tree.Node rightChild);
    error InvalidContestedFinalState(Machine.Hash contestedFinalStateOne, Machine.Hash contestedFinalStateTwo, Machine.Hash finalState);
    error MatchCannotBeAdvanced();
    error MatchCannotBeEliminatedByTimeout();
    error MatchCannotBeSealed();
    error MatchCannotBeWonByTimeout();
    error MatchDoesNotExist();
    error MatchIsNotSealed();
    error NoWinner();
    error ReentrancyDetected();
    error RequireLeafTournament();
    error RequireNonLeafTournament();
    error RequireNonRootTournament();
    error TournamentFailedNoWinner();
    error TournamentIsClosed();
    error TournamentIsFinished();
    error TournamentNotFinished();
    error WrongChildren(uint256 whichCommitment, Tree.Node commitmentRoot, Tree.Node left, Tree.Node right);
    error WrongFinalState(uint256 whichCommitment, Machine.Hash computedPostState, Machine.Hash committedPostState);
    error WrongNodesForStep();
    error WrongTournamentWinner(Tree.Node commitmentRoot, Tree.Node winner);

    event BondRecovered(Tree.Node indexed commitment, address indexed claimer, uint256 payment, uint256 burned);
    event CommitmentJoined(Tree.Node indexed commitment, Machine.Hash finalStateHash, address indexed submitter);
    event LeafMatchSealed(Match.IdHash indexed matchIdHash, Tree.Node one, Tree.Node two, Machine.Hash agreeState, uint256 divergencePosition, Machine.Hash finalStateOne, Machine.Hash finalStateTwo, Time.Instant deadlineOne, Time.Instant deadlineTwo, Time.Instant eliminableAt);
    event MatchAdvanced(Match.IdHash indexed matchIdHash, Tree.Node one, Tree.Node two, Tree.Node otherParent, Tree.Node leftNode, uint256 segmentStartPosition, uint64 currentHeight, Time.Instant responderDeadline, Time.Instant eliminableAt);
    event MatchCreated(Match.IdHash indexed matchIdHash, Tree.Node indexed one, Tree.Node indexed two, Tree.Node leftOfTwo, Time.Instant responderDeadline, Time.Instant eliminableAt);
    event MatchDeleted(Match.IdHash indexed matchIdHash, Tree.Node indexed one, Tree.Node indexed two, MatchDeletionReason reason, WinnerCommitment winnerCommitment);
    event NewInnerTournament(Match.IdHash indexed matchIdHash, address indexed childTournament, Tree.Node one, Tree.Node two, Machine.Hash contestedFinalStateOne, Machine.Hash contestedFinalStateTwo, TournamentDescriptor descriptor, uint256 bondValue);
    event PartialBondRefund(address indexed recipient, uint256 value, bool indexed success);
    event StandingChanged(uint256 matchCount, Tree.Node dangling, Tree.Node parentCommitment, Time.Instant resultAt, Time.Instant winnerExpiresAt);

    function advanceMatch(Match.Id memory matchId, Tree.Node leftNode, Tree.Node rightNode, Tree.Node newLeftNode, Tree.Node newRightNode) external;
    function bisectingMatch(Match.IdHash matchIdHash) external view returns (Match.Phase actualPhase, BisectingMatchView memory value);
    function bondRecovery() external view returns (BondDisposition disposition, address claimer, uint256 payment);
    function bondValue() external view returns (uint256);
    function classifyMatchTimeout(Match.Id memory matchId) external view returns (Match.Phase actualPhase, MatchTimeoutOutcome outcome, Time.Duration deferredCharge);
    function commitmentStanding(Tree.Node commitmentRoot) external view returns (CommitmentStandingView memory);
    function eliminateInnerTournament(address childTournament) external;
    function eliminateMatchByTimeout(Match.Id memory matchId) external;
    function getCommitmentJoinedCount() external view returns (uint256);
    function getLeafMatchSealedCount() external view returns (uint256);
    function getMatchAdvancedCount() external view returns (uint256);
    function getMatchCreatedCount() external view returns (uint256);
    function getMatchDeletedCount() external view returns (uint256);
    function getNewInnerTournamentCount() external view returns (uint256);
    function innerResult() external view returns (InnerResultView memory);
    function joinTournament(Machine.Hash finalState, bytes32[] memory proof, Tree.Node leftNode, Tree.Node rightNode) external payable;
    function readyToSealMatch(Match.IdHash matchIdHash) external view returns (Match.Phase actualPhase, ReadyToSealMatchView memory value);
    function sealInnerMatchAndCreateInnerTournament(Match.Id memory matchId, Tree.Node leftLeaf, Tree.Node rightLeaf, Machine.Hash agreeHash, bytes32[] memory agreeHashProof) external;
    function sealLeafMatch(Match.Id memory matchId, Tree.Node leftLeaf, Tree.Node rightLeaf, Machine.Hash agreeHash, bytes32[] memory agreeHashProof) external;
    function sealedMatch(Match.IdHash matchIdHash) external view returns (Match.Phase actualPhase, SealedMatchView memory value);
    function tournamentDescriptor() external view returns (TournamentDescriptor memory);
    function tournamentStanding() external view returns (TournamentStandingView memory);
    function tryRecoveringBond() external returns (bool);
    function winInnerTournament(address childTournament, Tree.Node leftNode, Tree.Node rightNode) external;
    function winLeafMatch(Match.Id memory matchId, Tree.Node leftNode, Tree.Node rightNode, bytes memory proofs) external;
    function winMatchByTimeout(Match.Id memory matchId, Tree.Node leftNode, Tree.Node rightNode) external;
}
```

...which was generated by the following JSON ABI:
```json
[
  {
    "type": "function",
    "name": "advanceMatch",
    "inputs": [
      {
        "name": "matchId",
        "type": "tuple",
        "internalType": "struct Match.Id",
        "components": [
          {
            "name": "commitmentOne",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "commitmentTwo",
            "type": "bytes32",
            "internalType": "Tree.Node"
          }
        ]
      },
      {
        "name": "leftNode",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "rightNode",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "newLeftNode",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "newRightNode",
        "type": "bytes32",
        "internalType": "Tree.Node"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "bisectingMatch",
    "inputs": [
      {
        "name": "matchIdHash",
        "type": "bytes32",
        "internalType": "Match.IdHash"
      }
    ],
    "outputs": [
      {
        "name": "actualPhase",
        "type": "uint8",
        "internalType": "enum Match.Phase"
      },
      {
        "name": "value",
        "type": "tuple",
        "internalType": "struct ITournament.BisectingMatchView",
        "components": [
          {
            "name": "revealingParent",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "waitingLeft",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "waitingRight",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "segmentStartPosition",
            "type": "uint256",
            "internalType": "uint256"
          },
          {
            "name": "segmentStartCycle",
            "type": "uint256",
            "internalType": "uint256"
          },
          {
            "name": "currentHeight",
            "type": "uint64",
            "internalType": "uint64"
          },
          {
            "name": "responder",
            "type": "uint8",
            "internalType": "enum ITournament.CommitmentSide"
          }
        ]
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "bondRecovery",
    "inputs": [],
    "outputs": [
      {
        "name": "disposition",
        "type": "uint8",
        "internalType": "enum ITournament.BondDisposition"
      },
      {
        "name": "claimer",
        "type": "address",
        "internalType": "address"
      },
      {
        "name": "payment",
        "type": "uint256",
        "internalType": "uint256"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "bondValue",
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
    "name": "classifyMatchTimeout",
    "inputs": [
      {
        "name": "matchId",
        "type": "tuple",
        "internalType": "struct Match.Id",
        "components": [
          {
            "name": "commitmentOne",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "commitmentTwo",
            "type": "bytes32",
            "internalType": "Tree.Node"
          }
        ]
      }
    ],
    "outputs": [
      {
        "name": "actualPhase",
        "type": "uint8",
        "internalType": "enum Match.Phase"
      },
      {
        "name": "outcome",
        "type": "uint8",
        "internalType": "enum ITournament.MatchTimeoutOutcome"
      },
      {
        "name": "deferredCharge",
        "type": "uint64",
        "internalType": "Time.Duration"
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "commitmentStanding",
    "inputs": [
      {
        "name": "commitmentRoot",
        "type": "bytes32",
        "internalType": "Tree.Node"
      }
    ],
    "outputs": [
      {
        "name": "",
        "type": "tuple",
        "internalType": "struct ITournament.CommitmentStandingView",
        "components": [
          {
            "name": "joined",
            "type": "bool",
            "internalType": "bool"
          },
          {
            "name": "finalState",
            "type": "bytes32",
            "internalType": "Machine.Hash"
          },
          {
            "name": "claimer",
            "type": "address",
            "internalType": "address"
          },
          {
            "name": "clockRunning",
            "type": "bool",
            "internalType": "bool"
          },
          {
            "name": "clockDeadline",
            "type": "uint64",
            "internalType": "Time.Instant"
          },
          {
            "name": "clockAllowance",
            "type": "uint64",
            "internalType": "Time.Duration"
          }
        ]
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "eliminateInnerTournament",
    "inputs": [
      {
        "name": "childTournament",
        "type": "address",
        "internalType": "contract ITournament"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "eliminateMatchByTimeout",
    "inputs": [
      {
        "name": "matchId",
        "type": "tuple",
        "internalType": "struct Match.Id",
        "components": [
          {
            "name": "commitmentOne",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "commitmentTwo",
            "type": "bytes32",
            "internalType": "Tree.Node"
          }
        ]
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "getCommitmentJoinedCount",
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
    "name": "getLeafMatchSealedCount",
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
    "name": "getMatchAdvancedCount",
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
    "name": "getMatchCreatedCount",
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
    "name": "getMatchDeletedCount",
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
    "name": "getNewInnerTournamentCount",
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
    "name": "innerResult",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "tuple",
        "internalType": "struct ITournament.InnerResultView",
        "components": [
          {
            "name": "disposition",
            "type": "uint8",
            "internalType": "enum ITournament.InnerTournamentDisposition"
          },
          {
            "name": "parentCommitment",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "pausedAllowance",
            "type": "uint64",
            "internalType": "Time.Duration"
          }
        ]
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "joinTournament",
    "inputs": [
      {
        "name": "finalState",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      },
      {
        "name": "proof",
        "type": "bytes32[]",
        "internalType": "bytes32[]"
      },
      {
        "name": "leftNode",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "rightNode",
        "type": "bytes32",
        "internalType": "Tree.Node"
      }
    ],
    "outputs": [],
    "stateMutability": "payable"
  },
  {
    "type": "function",
    "name": "readyToSealMatch",
    "inputs": [
      {
        "name": "matchIdHash",
        "type": "bytes32",
        "internalType": "Match.IdHash"
      }
    ],
    "outputs": [
      {
        "name": "actualPhase",
        "type": "uint8",
        "internalType": "enum Match.Phase"
      },
      {
        "name": "value",
        "type": "tuple",
        "internalType": "struct ITournament.ReadyToSealMatchView",
        "components": [
          {
            "name": "revealingParent",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "waitingLeft",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "waitingRight",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "segmentStartPosition",
            "type": "uint256",
            "internalType": "uint256"
          },
          {
            "name": "segmentStartCycle",
            "type": "uint256",
            "internalType": "uint256"
          },
          {
            "name": "responder",
            "type": "uint8",
            "internalType": "enum ITournament.CommitmentSide"
          }
        ]
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "sealInnerMatchAndCreateInnerTournament",
    "inputs": [
      {
        "name": "matchId",
        "type": "tuple",
        "internalType": "struct Match.Id",
        "components": [
          {
            "name": "commitmentOne",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "commitmentTwo",
            "type": "bytes32",
            "internalType": "Tree.Node"
          }
        ]
      },
      {
        "name": "leftLeaf",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "rightLeaf",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "agreeHash",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      },
      {
        "name": "agreeHashProof",
        "type": "bytes32[]",
        "internalType": "bytes32[]"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "sealLeafMatch",
    "inputs": [
      {
        "name": "matchId",
        "type": "tuple",
        "internalType": "struct Match.Id",
        "components": [
          {
            "name": "commitmentOne",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "commitmentTwo",
            "type": "bytes32",
            "internalType": "Tree.Node"
          }
        ]
      },
      {
        "name": "leftLeaf",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "rightLeaf",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "agreeHash",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      },
      {
        "name": "agreeHashProof",
        "type": "bytes32[]",
        "internalType": "bytes32[]"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "sealedMatch",
    "inputs": [
      {
        "name": "matchIdHash",
        "type": "bytes32",
        "internalType": "Match.IdHash"
      }
    ],
    "outputs": [
      {
        "name": "actualPhase",
        "type": "uint8",
        "internalType": "enum Match.Phase"
      },
      {
        "name": "value",
        "type": "tuple",
        "internalType": "struct ITournament.SealedMatchView",
        "components": [
          {
            "name": "agreeState",
            "type": "bytes32",
            "internalType": "Machine.Hash"
          },
          {
            "name": "divergencePosition",
            "type": "uint256",
            "internalType": "uint256"
          },
          {
            "name": "divergenceCycle",
            "type": "uint256",
            "internalType": "uint256"
          },
          {
            "name": "finalStateOne",
            "type": "bytes32",
            "internalType": "Machine.Hash"
          },
          {
            "name": "finalStateTwo",
            "type": "bytes32",
            "internalType": "Machine.Hash"
          }
        ]
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "tournamentDescriptor",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "tuple",
        "internalType": "struct ITournament.TournamentDescriptor",
        "components": [
          {
            "name": "initialHash",
            "type": "bytes32",
            "internalType": "Machine.Hash"
          },
          {
            "name": "baseCycle",
            "type": "uint256",
            "internalType": "uint256"
          },
          {
            "name": "log2Stride",
            "type": "uint64",
            "internalType": "uint64"
          },
          {
            "name": "height",
            "type": "uint64",
            "internalType": "uint64"
          },
          {
            "name": "level",
            "type": "uint64",
            "internalType": "uint64"
          },
          {
            "name": "kind",
            "type": "uint8",
            "internalType": "enum ITournament.TournamentKind"
          },
          {
            "name": "startInstant",
            "type": "uint64",
            "internalType": "Time.Instant"
          },
          {
            "name": "allowance",
            "type": "uint64",
            "internalType": "Time.Duration"
          }
        ]
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "tournamentStanding",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "tuple",
        "internalType": "struct ITournament.TournamentStandingView",
        "components": [
          {
            "name": "standing",
            "type": "uint8",
            "internalType": "enum ITournament.TournamentStanding"
          },
          {
            "name": "acceptsJoins",
            "type": "bool",
            "internalType": "bool"
          },
          {
            "name": "hasCandidate",
            "type": "bool",
            "internalType": "bool"
          },
          {
            "name": "candidate",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "finalState",
            "type": "bytes32",
            "internalType": "Machine.Hash"
          },
          {
            "name": "parentCommitment",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "finishedAt",
            "type": "uint64",
            "internalType": "Time.Instant"
          },
          {
            "name": "winnerExpiresAt",
            "type": "uint64",
            "internalType": "Time.Instant"
          }
        ]
      }
    ],
    "stateMutability": "view"
  },
  {
    "type": "function",
    "name": "tryRecoveringBond",
    "inputs": [],
    "outputs": [
      {
        "name": "",
        "type": "bool",
        "internalType": "bool"
      }
    ],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "winInnerTournament",
    "inputs": [
      {
        "name": "childTournament",
        "type": "address",
        "internalType": "contract ITournament"
      },
      {
        "name": "leftNode",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "rightNode",
        "type": "bytes32",
        "internalType": "Tree.Node"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "winLeafMatch",
    "inputs": [
      {
        "name": "matchId",
        "type": "tuple",
        "internalType": "struct Match.Id",
        "components": [
          {
            "name": "commitmentOne",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "commitmentTwo",
            "type": "bytes32",
            "internalType": "Tree.Node"
          }
        ]
      },
      {
        "name": "leftNode",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "rightNode",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "proofs",
        "type": "bytes",
        "internalType": "bytes"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "function",
    "name": "winMatchByTimeout",
    "inputs": [
      {
        "name": "matchId",
        "type": "tuple",
        "internalType": "struct Match.Id",
        "components": [
          {
            "name": "commitmentOne",
            "type": "bytes32",
            "internalType": "Tree.Node"
          },
          {
            "name": "commitmentTwo",
            "type": "bytes32",
            "internalType": "Tree.Node"
          }
        ]
      },
      {
        "name": "leftNode",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "rightNode",
        "type": "bytes32",
        "internalType": "Tree.Node"
      }
    ],
    "outputs": [],
    "stateMutability": "nonpayable"
  },
  {
    "type": "event",
    "name": "BondRecovered",
    "inputs": [
      {
        "name": "commitment",
        "type": "bytes32",
        "indexed": true,
        "internalType": "Tree.Node"
      },
      {
        "name": "claimer",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      },
      {
        "name": "payment",
        "type": "uint256",
        "indexed": false,
        "internalType": "uint256"
      },
      {
        "name": "burned",
        "type": "uint256",
        "indexed": false,
        "internalType": "uint256"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "CommitmentJoined",
    "inputs": [
      {
        "name": "commitment",
        "type": "bytes32",
        "indexed": true,
        "internalType": "Tree.Node"
      },
      {
        "name": "finalStateHash",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Machine.Hash"
      },
      {
        "name": "submitter",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "LeafMatchSealed",
    "inputs": [
      {
        "name": "matchIdHash",
        "type": "bytes32",
        "indexed": true,
        "internalType": "Match.IdHash"
      },
      {
        "name": "one",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Tree.Node"
      },
      {
        "name": "two",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Tree.Node"
      },
      {
        "name": "agreeState",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Machine.Hash"
      },
      {
        "name": "divergencePosition",
        "type": "uint256",
        "indexed": false,
        "internalType": "uint256"
      },
      {
        "name": "finalStateOne",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Machine.Hash"
      },
      {
        "name": "finalStateTwo",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Machine.Hash"
      },
      {
        "name": "deadlineOne",
        "type": "uint64",
        "indexed": false,
        "internalType": "Time.Instant"
      },
      {
        "name": "deadlineTwo",
        "type": "uint64",
        "indexed": false,
        "internalType": "Time.Instant"
      },
      {
        "name": "eliminableAt",
        "type": "uint64",
        "indexed": false,
        "internalType": "Time.Instant"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "MatchAdvanced",
    "inputs": [
      {
        "name": "matchIdHash",
        "type": "bytes32",
        "indexed": true,
        "internalType": "Match.IdHash"
      },
      {
        "name": "one",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Tree.Node"
      },
      {
        "name": "two",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Tree.Node"
      },
      {
        "name": "otherParent",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Tree.Node"
      },
      {
        "name": "leftNode",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Tree.Node"
      },
      {
        "name": "segmentStartPosition",
        "type": "uint256",
        "indexed": false,
        "internalType": "uint256"
      },
      {
        "name": "currentHeight",
        "type": "uint64",
        "indexed": false,
        "internalType": "uint64"
      },
      {
        "name": "responderDeadline",
        "type": "uint64",
        "indexed": false,
        "internalType": "Time.Instant"
      },
      {
        "name": "eliminableAt",
        "type": "uint64",
        "indexed": false,
        "internalType": "Time.Instant"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "MatchCreated",
    "inputs": [
      {
        "name": "matchIdHash",
        "type": "bytes32",
        "indexed": true,
        "internalType": "Match.IdHash"
      },
      {
        "name": "one",
        "type": "bytes32",
        "indexed": true,
        "internalType": "Tree.Node"
      },
      {
        "name": "two",
        "type": "bytes32",
        "indexed": true,
        "internalType": "Tree.Node"
      },
      {
        "name": "leftOfTwo",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Tree.Node"
      },
      {
        "name": "responderDeadline",
        "type": "uint64",
        "indexed": false,
        "internalType": "Time.Instant"
      },
      {
        "name": "eliminableAt",
        "type": "uint64",
        "indexed": false,
        "internalType": "Time.Instant"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "MatchDeleted",
    "inputs": [
      {
        "name": "matchIdHash",
        "type": "bytes32",
        "indexed": true,
        "internalType": "Match.IdHash"
      },
      {
        "name": "one",
        "type": "bytes32",
        "indexed": true,
        "internalType": "Tree.Node"
      },
      {
        "name": "two",
        "type": "bytes32",
        "indexed": true,
        "internalType": "Tree.Node"
      },
      {
        "name": "reason",
        "type": "uint8",
        "indexed": false,
        "internalType": "enum ITournament.MatchDeletionReason"
      },
      {
        "name": "winnerCommitment",
        "type": "uint8",
        "indexed": false,
        "internalType": "enum ITournament.WinnerCommitment"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "NewInnerTournament",
    "inputs": [
      {
        "name": "matchIdHash",
        "type": "bytes32",
        "indexed": true,
        "internalType": "Match.IdHash"
      },
      {
        "name": "childTournament",
        "type": "address",
        "indexed": true,
        "internalType": "contract ITournament"
      },
      {
        "name": "one",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Tree.Node"
      },
      {
        "name": "two",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Tree.Node"
      },
      {
        "name": "contestedFinalStateOne",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Machine.Hash"
      },
      {
        "name": "contestedFinalStateTwo",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Machine.Hash"
      },
      {
        "name": "descriptor",
        "type": "tuple",
        "indexed": false,
        "internalType": "struct ITournament.TournamentDescriptor",
        "components": [
          {
            "name": "initialHash",
            "type": "bytes32",
            "internalType": "Machine.Hash"
          },
          {
            "name": "baseCycle",
            "type": "uint256",
            "internalType": "uint256"
          },
          {
            "name": "log2Stride",
            "type": "uint64",
            "internalType": "uint64"
          },
          {
            "name": "height",
            "type": "uint64",
            "internalType": "uint64"
          },
          {
            "name": "level",
            "type": "uint64",
            "internalType": "uint64"
          },
          {
            "name": "kind",
            "type": "uint8",
            "internalType": "enum ITournament.TournamentKind"
          },
          {
            "name": "startInstant",
            "type": "uint64",
            "internalType": "Time.Instant"
          },
          {
            "name": "allowance",
            "type": "uint64",
            "internalType": "Time.Duration"
          }
        ]
      },
      {
        "name": "bondValue",
        "type": "uint256",
        "indexed": false,
        "internalType": "uint256"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "PartialBondRefund",
    "inputs": [
      {
        "name": "recipient",
        "type": "address",
        "indexed": true,
        "internalType": "address"
      },
      {
        "name": "value",
        "type": "uint256",
        "indexed": false,
        "internalType": "uint256"
      },
      {
        "name": "success",
        "type": "bool",
        "indexed": true,
        "internalType": "bool"
      }
    ],
    "anonymous": false
  },
  {
    "type": "event",
    "name": "StandingChanged",
    "inputs": [
      {
        "name": "matchCount",
        "type": "uint256",
        "indexed": false,
        "internalType": "uint256"
      },
      {
        "name": "dangling",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Tree.Node"
      },
      {
        "name": "parentCommitment",
        "type": "bytes32",
        "indexed": false,
        "internalType": "Tree.Node"
      },
      {
        "name": "resultAt",
        "type": "uint64",
        "indexed": false,
        "internalType": "Time.Instant"
      },
      {
        "name": "winnerExpiresAt",
        "type": "uint64",
        "indexed": false,
        "internalType": "Time.Instant"
      }
    ],
    "anonymous": false
  },
  {
    "type": "error",
    "name": "CannotAdvanceTimedOutClock",
    "inputs": []
  },
  {
    "type": "error",
    "name": "ChildTournamentCannotBeEliminated",
    "inputs": []
  },
  {
    "type": "error",
    "name": "ChildTournamentMustBeEliminated",
    "inputs": []
  },
  {
    "type": "error",
    "name": "ChildTournamentNotFinished",
    "inputs": []
  },
  {
    "type": "error",
    "name": "ClockAlreadyInitialized",
    "inputs": []
  },
  {
    "type": "error",
    "name": "CommitmentProofWrongSize",
    "inputs": [
      {
        "name": "treeHeight",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "siblingsLength",
        "type": "uint256",
        "internalType": "uint256"
      }
    ]
  },
  {
    "type": "error",
    "name": "CommitmentStateMismatch",
    "inputs": [
      {
        "name": "expected",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "computed",
        "type": "bytes32",
        "internalType": "Tree.Node"
      }
    ]
  },
  {
    "type": "error",
    "name": "IncorrectAgreeState",
    "inputs": [
      {
        "name": "initialState",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      },
      {
        "name": "agreeState",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      }
    ]
  },
  {
    "type": "error",
    "name": "InsufficientBond",
    "inputs": []
  },
  {
    "type": "error",
    "name": "InvalidChildrenNodes",
    "inputs": [
      {
        "name": "expectedParent",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "leftChild",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "rightChild",
        "type": "bytes32",
        "internalType": "Tree.Node"
      }
    ]
  },
  {
    "type": "error",
    "name": "InvalidContestedFinalState",
    "inputs": [
      {
        "name": "contestedFinalStateOne",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      },
      {
        "name": "contestedFinalStateTwo",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      },
      {
        "name": "finalState",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      }
    ]
  },
  {
    "type": "error",
    "name": "MatchCannotBeAdvanced",
    "inputs": []
  },
  {
    "type": "error",
    "name": "MatchCannotBeEliminatedByTimeout",
    "inputs": []
  },
  {
    "type": "error",
    "name": "MatchCannotBeSealed",
    "inputs": []
  },
  {
    "type": "error",
    "name": "MatchCannotBeWonByTimeout",
    "inputs": []
  },
  {
    "type": "error",
    "name": "MatchDoesNotExist",
    "inputs": []
  },
  {
    "type": "error",
    "name": "MatchIsNotSealed",
    "inputs": []
  },
  {
    "type": "error",
    "name": "NoWinner",
    "inputs": []
  },
  {
    "type": "error",
    "name": "ReentrancyDetected",
    "inputs": []
  },
  {
    "type": "error",
    "name": "RequireLeafTournament",
    "inputs": []
  },
  {
    "type": "error",
    "name": "RequireNonLeafTournament",
    "inputs": []
  },
  {
    "type": "error",
    "name": "RequireNonRootTournament",
    "inputs": []
  },
  {
    "type": "error",
    "name": "TournamentFailedNoWinner",
    "inputs": []
  },
  {
    "type": "error",
    "name": "TournamentIsClosed",
    "inputs": []
  },
  {
    "type": "error",
    "name": "TournamentIsFinished",
    "inputs": []
  },
  {
    "type": "error",
    "name": "TournamentNotFinished",
    "inputs": []
  },
  {
    "type": "error",
    "name": "WrongChildren",
    "inputs": [
      {
        "name": "whichCommitment",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "commitmentRoot",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "left",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "right",
        "type": "bytes32",
        "internalType": "Tree.Node"
      }
    ]
  },
  {
    "type": "error",
    "name": "WrongFinalState",
    "inputs": [
      {
        "name": "whichCommitment",
        "type": "uint256",
        "internalType": "uint256"
      },
      {
        "name": "computedPostState",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      },
      {
        "name": "committedPostState",
        "type": "bytes32",
        "internalType": "Machine.Hash"
      }
    ]
  },
  {
    "type": "error",
    "name": "WrongNodesForStep",
    "inputs": []
  },
  {
    "type": "error",
    "name": "WrongTournamentWinner",
    "inputs": [
      {
        "name": "commitmentRoot",
        "type": "bytes32",
        "internalType": "Tree.Node"
      },
      {
        "name": "winner",
        "type": "bytes32",
        "internalType": "Tree.Node"
      }
    ]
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
pub mod ITournament {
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
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
enum BondDisposition { TOURNAMENT_RUNNING, NO_WINNER, RECOVERABLE, RECOVERED }
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone, Copy)]
    #[repr(u8)]
    pub enum BondDisposition {
        TOURNAMENT_RUNNING,
        NO_WINNER,
        RECOVERABLE,
        RECOVERED,
        /// Invalid variant.
        ///
        /// This is only used when decoding an out-of-range `u8` value.
        #[doc(hidden)]
        #[serde(other)]
        __Invalid = u8::MAX,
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
        impl ::core::convert::From<BondDisposition> for u8 {
            #[inline]
            fn from(v: BondDisposition) -> Self {
                v as u8
            }
        }
        #[automatically_derived]
        impl ::core::convert::TryFrom<u8> for BondDisposition {
            type Error = alloy_sol_types::Error;
            #[inline]
            fn try_from(value: u8) -> alloy_sol_types::Result<Self> {
                match value {
                    0u8 => ::core::result::Result::Ok(Self::TOURNAMENT_RUNNING),
                    1u8 => ::core::result::Result::Ok(Self::NO_WINNER),
                    2u8 => ::core::result::Result::Ok(Self::RECOVERABLE),
                    3u8 => ::core::result::Result::Ok(Self::RECOVERED),
                    value => {
                        ::core::result::Result::Err(alloy_sol_types::Error::InvalidEnumValue {
                            name: "BondDisposition",
                            value,
                            max: 3u8,
                        })
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for BondDisposition {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<BondDisposition>
        for BondDisposition {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'_> {
                alloy_sol_types::Word::with_last_byte(*self as u8).into()
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::eip712_data_word(&(*self as u8))
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                out.push(*self as u8);
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for BondDisposition {
            type RustType = BondDisposition;
            type Token<'a> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::SOL_NAME;
            const ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::type_check(token)?;
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(*token),
                    )
                    .map(::core::mem::drop)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(token),
                    )
                    .unwrap_or(Self::__Invalid)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for BondDisposition {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(&(*rust as u8))
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &(*rust as u8),
                    out,
                );
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic(&(*rust as u8))
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolEnum for BondDisposition {
            const COUNT: usize = 4usize;
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
enum CommitmentSide { ONE, TWO }
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone, Copy)]
    #[repr(u8)]
    pub enum CommitmentSide {
        ONE,
        TWO,
        /// Invalid variant.
        ///
        /// This is only used when decoding an out-of-range `u8` value.
        #[doc(hidden)]
        #[serde(other)]
        __Invalid = u8::MAX,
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
        impl ::core::convert::From<CommitmentSide> for u8 {
            #[inline]
            fn from(v: CommitmentSide) -> Self {
                v as u8
            }
        }
        #[automatically_derived]
        impl ::core::convert::TryFrom<u8> for CommitmentSide {
            type Error = alloy_sol_types::Error;
            #[inline]
            fn try_from(value: u8) -> alloy_sol_types::Result<Self> {
                match value {
                    0u8 => ::core::result::Result::Ok(Self::ONE),
                    1u8 => ::core::result::Result::Ok(Self::TWO),
                    value => {
                        ::core::result::Result::Err(alloy_sol_types::Error::InvalidEnumValue {
                            name: "CommitmentSide",
                            value,
                            max: 1u8,
                        })
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for CommitmentSide {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<CommitmentSide> for CommitmentSide {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'_> {
                alloy_sol_types::Word::with_last_byte(*self as u8).into()
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::eip712_data_word(&(*self as u8))
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                out.push(*self as u8);
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for CommitmentSide {
            type RustType = CommitmentSide;
            type Token<'a> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::SOL_NAME;
            const ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::type_check(token)?;
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(*token),
                    )
                    .map(::core::mem::drop)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(token),
                    )
                    .unwrap_or(Self::__Invalid)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for CommitmentSide {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(&(*rust as u8))
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &(*rust as u8),
                    out,
                );
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic(&(*rust as u8))
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolEnum for CommitmentSide {
            const COUNT: usize = 2usize;
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
enum InnerTournamentDisposition { UNSETTLED, WINNER, ELIMINABLE }
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone, Copy)]
    #[repr(u8)]
    pub enum InnerTournamentDisposition {
        UNSETTLED,
        WINNER,
        ELIMINABLE,
        /// Invalid variant.
        ///
        /// This is only used when decoding an out-of-range `u8` value.
        #[doc(hidden)]
        #[serde(other)]
        __Invalid = u8::MAX,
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
        impl ::core::convert::From<InnerTournamentDisposition> for u8 {
            #[inline]
            fn from(v: InnerTournamentDisposition) -> Self {
                v as u8
            }
        }
        #[automatically_derived]
        impl ::core::convert::TryFrom<u8> for InnerTournamentDisposition {
            type Error = alloy_sol_types::Error;
            #[inline]
            fn try_from(value: u8) -> alloy_sol_types::Result<Self> {
                match value {
                    0u8 => ::core::result::Result::Ok(Self::UNSETTLED),
                    1u8 => ::core::result::Result::Ok(Self::WINNER),
                    2u8 => ::core::result::Result::Ok(Self::ELIMINABLE),
                    value => {
                        ::core::result::Result::Err(alloy_sol_types::Error::InvalidEnumValue {
                            name: "InnerTournamentDisposition",
                            value,
                            max: 2u8,
                        })
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for InnerTournamentDisposition {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<InnerTournamentDisposition>
        for InnerTournamentDisposition {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'_> {
                alloy_sol_types::Word::with_last_byte(*self as u8).into()
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::eip712_data_word(&(*self as u8))
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                out.push(*self as u8);
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for InnerTournamentDisposition {
            type RustType = InnerTournamentDisposition;
            type Token<'a> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::SOL_NAME;
            const ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::type_check(token)?;
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(*token),
                    )
                    .map(::core::mem::drop)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(token),
                    )
                    .unwrap_or(Self::__Invalid)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for InnerTournamentDisposition {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(&(*rust as u8))
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &(*rust as u8),
                    out,
                );
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic(&(*rust as u8))
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolEnum for InnerTournamentDisposition {
            const COUNT: usize = 3usize;
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
enum MatchDeletionReason { STEP, TIMEOUT, CHILD_TOURNAMENT }
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone, Copy)]
    #[repr(u8)]
    pub enum MatchDeletionReason {
        STEP,
        TIMEOUT,
        CHILD_TOURNAMENT,
        /// Invalid variant.
        ///
        /// This is only used when decoding an out-of-range `u8` value.
        #[doc(hidden)]
        #[serde(other)]
        __Invalid = u8::MAX,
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
        impl ::core::convert::From<MatchDeletionReason> for u8 {
            #[inline]
            fn from(v: MatchDeletionReason) -> Self {
                v as u8
            }
        }
        #[automatically_derived]
        impl ::core::convert::TryFrom<u8> for MatchDeletionReason {
            type Error = alloy_sol_types::Error;
            #[inline]
            fn try_from(value: u8) -> alloy_sol_types::Result<Self> {
                match value {
                    0u8 => ::core::result::Result::Ok(Self::STEP),
                    1u8 => ::core::result::Result::Ok(Self::TIMEOUT),
                    2u8 => ::core::result::Result::Ok(Self::CHILD_TOURNAMENT),
                    value => {
                        ::core::result::Result::Err(alloy_sol_types::Error::InvalidEnumValue {
                            name: "MatchDeletionReason",
                            value,
                            max: 2u8,
                        })
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for MatchDeletionReason {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<MatchDeletionReason>
        for MatchDeletionReason {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'_> {
                alloy_sol_types::Word::with_last_byte(*self as u8).into()
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::eip712_data_word(&(*self as u8))
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                out.push(*self as u8);
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for MatchDeletionReason {
            type RustType = MatchDeletionReason;
            type Token<'a> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::SOL_NAME;
            const ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::type_check(token)?;
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(*token),
                    )
                    .map(::core::mem::drop)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(token),
                    )
                    .unwrap_or(Self::__Invalid)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for MatchDeletionReason {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(&(*rust as u8))
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &(*rust as u8),
                    out,
                );
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic(&(*rust as u8))
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolEnum for MatchDeletionReason {
            const COUNT: usize = 3usize;
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
enum MatchTimeoutOutcome { NONE, ONE_WINS, TWO_WINS, ELIMINATE_BOTH }
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone, Copy)]
    #[repr(u8)]
    pub enum MatchTimeoutOutcome {
        NONE,
        ONE_WINS,
        TWO_WINS,
        ELIMINATE_BOTH,
        /// Invalid variant.
        ///
        /// This is only used when decoding an out-of-range `u8` value.
        #[doc(hidden)]
        #[serde(other)]
        __Invalid = u8::MAX,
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
        impl ::core::convert::From<MatchTimeoutOutcome> for u8 {
            #[inline]
            fn from(v: MatchTimeoutOutcome) -> Self {
                v as u8
            }
        }
        #[automatically_derived]
        impl ::core::convert::TryFrom<u8> for MatchTimeoutOutcome {
            type Error = alloy_sol_types::Error;
            #[inline]
            fn try_from(value: u8) -> alloy_sol_types::Result<Self> {
                match value {
                    0u8 => ::core::result::Result::Ok(Self::NONE),
                    1u8 => ::core::result::Result::Ok(Self::ONE_WINS),
                    2u8 => ::core::result::Result::Ok(Self::TWO_WINS),
                    3u8 => ::core::result::Result::Ok(Self::ELIMINATE_BOTH),
                    value => {
                        ::core::result::Result::Err(alloy_sol_types::Error::InvalidEnumValue {
                            name: "MatchTimeoutOutcome",
                            value,
                            max: 3u8,
                        })
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for MatchTimeoutOutcome {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<MatchTimeoutOutcome>
        for MatchTimeoutOutcome {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'_> {
                alloy_sol_types::Word::with_last_byte(*self as u8).into()
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::eip712_data_word(&(*self as u8))
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                out.push(*self as u8);
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for MatchTimeoutOutcome {
            type RustType = MatchTimeoutOutcome;
            type Token<'a> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::SOL_NAME;
            const ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::type_check(token)?;
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(*token),
                    )
                    .map(::core::mem::drop)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(token),
                    )
                    .unwrap_or(Self::__Invalid)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for MatchTimeoutOutcome {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(&(*rust as u8))
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &(*rust as u8),
                    out,
                );
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic(&(*rust as u8))
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolEnum for MatchTimeoutOutcome {
            const COUNT: usize = 4usize;
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
enum TournamentKind { LEAF, NON_LEAF }
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone, Copy)]
    #[repr(u8)]
    pub enum TournamentKind {
        LEAF,
        NON_LEAF,
        /// Invalid variant.
        ///
        /// This is only used when decoding an out-of-range `u8` value.
        #[doc(hidden)]
        #[serde(other)]
        __Invalid = u8::MAX,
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
        impl ::core::convert::From<TournamentKind> for u8 {
            #[inline]
            fn from(v: TournamentKind) -> Self {
                v as u8
            }
        }
        #[automatically_derived]
        impl ::core::convert::TryFrom<u8> for TournamentKind {
            type Error = alloy_sol_types::Error;
            #[inline]
            fn try_from(value: u8) -> alloy_sol_types::Result<Self> {
                match value {
                    0u8 => ::core::result::Result::Ok(Self::LEAF),
                    1u8 => ::core::result::Result::Ok(Self::NON_LEAF),
                    value => {
                        ::core::result::Result::Err(alloy_sol_types::Error::InvalidEnumValue {
                            name: "TournamentKind",
                            value,
                            max: 1u8,
                        })
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for TournamentKind {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<TournamentKind> for TournamentKind {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'_> {
                alloy_sol_types::Word::with_last_byte(*self as u8).into()
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::eip712_data_word(&(*self as u8))
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                out.push(*self as u8);
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for TournamentKind {
            type RustType = TournamentKind;
            type Token<'a> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::SOL_NAME;
            const ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::type_check(token)?;
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(*token),
                    )
                    .map(::core::mem::drop)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(token),
                    )
                    .unwrap_or(Self::__Invalid)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for TournamentKind {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(&(*rust as u8))
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &(*rust as u8),
                    out,
                );
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic(&(*rust as u8))
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolEnum for TournamentKind {
            const COUNT: usize = 2usize;
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
enum TournamentStanding { MATCHES_ACTIVE, AWAITING_CLOSURE, ROOT_WINNER, ROOT_FAILED, INNER_WINNER, INNER_ELIMINABLE_NO_WINNER, INNER_ELIMINABLE_WINNER_EXPIRED }
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone, Copy)]
    #[repr(u8)]
    pub enum TournamentStanding {
        MATCHES_ACTIVE,
        AWAITING_CLOSURE,
        ROOT_WINNER,
        ROOT_FAILED,
        INNER_WINNER,
        INNER_ELIMINABLE_NO_WINNER,
        INNER_ELIMINABLE_WINNER_EXPIRED,
        /// Invalid variant.
        ///
        /// This is only used when decoding an out-of-range `u8` value.
        #[doc(hidden)]
        #[serde(other)]
        __Invalid = u8::MAX,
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
        impl ::core::convert::From<TournamentStanding> for u8 {
            #[inline]
            fn from(v: TournamentStanding) -> Self {
                v as u8
            }
        }
        #[automatically_derived]
        impl ::core::convert::TryFrom<u8> for TournamentStanding {
            type Error = alloy_sol_types::Error;
            #[inline]
            fn try_from(value: u8) -> alloy_sol_types::Result<Self> {
                match value {
                    0u8 => ::core::result::Result::Ok(Self::MATCHES_ACTIVE),
                    1u8 => ::core::result::Result::Ok(Self::AWAITING_CLOSURE),
                    2u8 => ::core::result::Result::Ok(Self::ROOT_WINNER),
                    3u8 => ::core::result::Result::Ok(Self::ROOT_FAILED),
                    4u8 => ::core::result::Result::Ok(Self::INNER_WINNER),
                    5u8 => ::core::result::Result::Ok(Self::INNER_ELIMINABLE_NO_WINNER),
                    6u8 => {
                        ::core::result::Result::Ok(Self::INNER_ELIMINABLE_WINNER_EXPIRED)
                    }
                    value => {
                        ::core::result::Result::Err(alloy_sol_types::Error::InvalidEnumValue {
                            name: "TournamentStanding",
                            value,
                            max: 6u8,
                        })
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for TournamentStanding {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<TournamentStanding>
        for TournamentStanding {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'_> {
                alloy_sol_types::Word::with_last_byte(*self as u8).into()
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::eip712_data_word(&(*self as u8))
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                out.push(*self as u8);
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for TournamentStanding {
            type RustType = TournamentStanding;
            type Token<'a> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::SOL_NAME;
            const ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::type_check(token)?;
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(*token),
                    )
                    .map(::core::mem::drop)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(token),
                    )
                    .unwrap_or(Self::__Invalid)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for TournamentStanding {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(&(*rust as u8))
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &(*rust as u8),
                    out,
                );
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic(&(*rust as u8))
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolEnum for TournamentStanding {
            const COUNT: usize = 7usize;
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
enum WinnerCommitment { NONE, ONE, TWO }
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone, Copy)]
    #[repr(u8)]
    pub enum WinnerCommitment {
        NONE,
        ONE,
        TWO,
        /// Invalid variant.
        ///
        /// This is only used when decoding an out-of-range `u8` value.
        #[doc(hidden)]
        #[serde(other)]
        __Invalid = u8::MAX,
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
        impl ::core::convert::From<WinnerCommitment> for u8 {
            #[inline]
            fn from(v: WinnerCommitment) -> Self {
                v as u8
            }
        }
        #[automatically_derived]
        impl ::core::convert::TryFrom<u8> for WinnerCommitment {
            type Error = alloy_sol_types::Error;
            #[inline]
            fn try_from(value: u8) -> alloy_sol_types::Result<Self> {
                match value {
                    0u8 => ::core::result::Result::Ok(Self::NONE),
                    1u8 => ::core::result::Result::Ok(Self::ONE),
                    2u8 => ::core::result::Result::Ok(Self::TWO),
                    value => {
                        ::core::result::Result::Err(alloy_sol_types::Error::InvalidEnumValue {
                            name: "WinnerCommitment",
                            value,
                            max: 2u8,
                        })
                    }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for WinnerCommitment {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<WinnerCommitment>
        for WinnerCommitment {
            #[inline]
            fn stv_to_tokens(
                &self,
            ) -> <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'_> {
                alloy_sol_types::Word::with_last_byte(*self as u8).into()
            }
            #[inline]
            fn stv_eip712_data_word(&self) -> alloy_sol_types::Word {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::eip712_data_word(&(*self as u8))
            }
            #[inline]
            fn stv_abi_encode_packed_to(
                &self,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                out.push(*self as u8);
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolType for WinnerCommitment {
            type RustType = WinnerCommitment;
            type Token<'a> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SOL_NAME: &'static str = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::SOL_NAME;
            const ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::ENCODED_SIZE;
            const PACKED_ENCODED_SIZE: ::core::option::Option<usize> = <alloy_sol_types::sol_data::Uint<
                8,
            > as alloy_sol_types::SolType>::PACKED_ENCODED_SIZE;
            #[inline]
            fn valid_token(token: &Self::Token<'_>) -> bool {
                Self::type_check(token).is_ok()
            }
            #[inline]
            fn type_check(token: &Self::Token<'_>) -> alloy_sol_types::Result<()> {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::SolType>::type_check(token)?;
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(*token),
                    )
                    .map(::core::mem::drop)
            }
            #[inline]
            fn detokenize(token: Self::Token<'_>) -> Self::RustType {
                <Self as ::core::convert::TryFrom<
                    u8,
                >>::try_from(
                        <alloy_sol_types::sol_data::Uint<
                            8,
                        > as alloy_sol_types::SolType>::detokenize(token),
                    )
                    .unwrap_or(Self::__Invalid)
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for WinnerCommitment {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::topic_preimage_length(&(*rust as u8))
            }
            #[inline]
            fn encode_topic_preimage(
                rust: &Self::RustType,
                out: &mut alloy_sol_types::private::Vec<u8>,
            ) {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &(*rust as u8),
                    out,
                );
            }
            #[inline]
            fn encode_topic(
                rust: &Self::RustType,
            ) -> alloy_sol_types::abi::token::WordToken {
                <alloy_sol_types::sol_data::Uint<
                    8,
                > as alloy_sol_types::EventTopic>::encode_topic(&(*rust as u8))
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolEnum for WinnerCommitment {
            const COUNT: usize = 3usize;
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
struct BisectingMatchView { Tree.Node revealingParent; Tree.Node waitingLeft; Tree.Node waitingRight; uint256 segmentStartPosition; uint256 segmentStartCycle; uint64 currentHeight; CommitmentSide responder; }
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct BisectingMatchView {
        #[allow(missing_docs)]
        pub revealingParent: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub waitingLeft: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub waitingRight: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub segmentStartPosition: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub segmentStartCycle: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub currentHeight: u64,
        #[allow(missing_docs)]
        pub responder: <CommitmentSide as alloy::sol_types::SolType>::RustType,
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
            Tree::Node,
            Tree::Node,
            Tree::Node,
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Uint<64>,
            CommitmentSide,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            alloy::sol_types::private::primitives::aliases::U256,
            alloy::sol_types::private::primitives::aliases::U256,
            u64,
            <CommitmentSide as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<BisectingMatchView> for UnderlyingRustTuple<'_> {
            fn from(value: BisectingMatchView) -> Self {
                (
                    value.revealingParent,
                    value.waitingLeft,
                    value.waitingRight,
                    value.segmentStartPosition,
                    value.segmentStartCycle,
                    value.currentHeight,
                    value.responder,
                )
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for BisectingMatchView {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    revealingParent: tuple.0,
                    waitingLeft: tuple.1,
                    waitingRight: tuple.2,
                    segmentStartPosition: tuple.3,
                    segmentStartCycle: tuple.4,
                    currentHeight: tuple.5,
                    responder: tuple.6,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for BisectingMatchView {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Self> for BisectingMatchView {
            #[inline]
            fn stv_to_tokens(&self) -> <Self as alloy_sol_types::SolType>::Token<'_> {
                (
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.revealingParent,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.waitingLeft,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.waitingRight,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.segmentStartPosition),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.segmentStartCycle),
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::tokenize(&self.currentHeight),
                    <CommitmentSide as alloy_sol_types::SolType>::tokenize(
                        &self.responder,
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
        impl alloy_sol_types::SolType for BisectingMatchView {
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
        impl alloy_sol_types::SolStruct for BisectingMatchView {
            const NAME: &'static str = "BisectingMatchView";
            #[inline]
            fn eip712_root_type() -> alloy_sol_types::private::Cow<'static, str> {
                alloy_sol_types::private::Cow::Borrowed(
                    "BisectingMatchView(bytes32 revealingParent,bytes32 waitingLeft,bytes32 waitingRight,uint256 segmentStartPosition,uint256 segmentStartCycle,uint64 currentHeight,uint8 responder)",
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
                    <Tree::Node as alloy_sol_types::SolType>::eip712_data_word(
                            &self.revealingParent,
                        )
                        .0,
                    <Tree::Node as alloy_sol_types::SolType>::eip712_data_word(
                            &self.waitingLeft,
                        )
                        .0,
                    <Tree::Node as alloy_sol_types::SolType>::eip712_data_word(
                            &self.waitingRight,
                        )
                        .0,
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::eip712_data_word(
                            &self.segmentStartPosition,
                        )
                        .0,
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::eip712_data_word(
                            &self.segmentStartCycle,
                        )
                        .0,
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::eip712_data_word(&self.currentHeight)
                        .0,
                    <CommitmentSide as alloy_sol_types::SolType>::eip712_data_word(
                            &self.responder,
                        )
                        .0,
                ]
                    .concat()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for BisectingMatchView {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                0usize
                    + <Tree::Node as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.revealingParent,
                    )
                    + <Tree::Node as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.waitingLeft,
                    )
                    + <Tree::Node as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.waitingRight,
                    )
                    + <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.segmentStartPosition,
                    )
                    + <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.segmentStartCycle,
                    )
                    + <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.currentHeight,
                    )
                    + <CommitmentSide as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.responder,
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
                <Tree::Node as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.revealingParent,
                    out,
                );
                <Tree::Node as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.waitingLeft,
                    out,
                );
                <Tree::Node as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.waitingRight,
                    out,
                );
                <alloy::sol_types::sol_data::Uint<
                    256,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.segmentStartPosition,
                    out,
                );
                <alloy::sol_types::sol_data::Uint<
                    256,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.segmentStartCycle,
                    out,
                );
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.currentHeight,
                    out,
                );
                <CommitmentSide as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.responder,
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
struct CommitmentStandingView { bool joined; Machine.Hash finalState; address claimer; bool clockRunning; Time.Instant clockDeadline; Time.Duration clockAllowance; }
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct CommitmentStandingView {
        #[allow(missing_docs)]
        pub joined: bool,
        #[allow(missing_docs)]
        pub finalState: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub claimer: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub clockRunning: bool,
        #[allow(missing_docs)]
        pub clockDeadline: <Time::Instant as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub clockAllowance: <Time::Duration as alloy::sol_types::SolType>::RustType,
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
            alloy::sol_types::sol_data::Bool,
            Machine::Hash,
            alloy::sol_types::sol_data::Address,
            alloy::sol_types::sol_data::Bool,
            Time::Instant,
            Time::Duration,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            bool,
            <Machine::Hash as alloy::sol_types::SolType>::RustType,
            alloy::sol_types::private::Address,
            bool,
            <Time::Instant as alloy::sol_types::SolType>::RustType,
            <Time::Duration as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<CommitmentStandingView> for UnderlyingRustTuple<'_> {
            fn from(value: CommitmentStandingView) -> Self {
                (
                    value.joined,
                    value.finalState,
                    value.claimer,
                    value.clockRunning,
                    value.clockDeadline,
                    value.clockAllowance,
                )
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for CommitmentStandingView {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    joined: tuple.0,
                    finalState: tuple.1,
                    claimer: tuple.2,
                    clockRunning: tuple.3,
                    clockDeadline: tuple.4,
                    clockAllowance: tuple.5,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for CommitmentStandingView {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Self> for CommitmentStandingView {
            #[inline]
            fn stv_to_tokens(&self) -> <Self as alloy_sol_types::SolType>::Token<'_> {
                (
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.joined,
                    ),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.finalState,
                    ),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.claimer,
                    ),
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.clockRunning,
                    ),
                    <Time::Instant as alloy_sol_types::SolType>::tokenize(
                        &self.clockDeadline,
                    ),
                    <Time::Duration as alloy_sol_types::SolType>::tokenize(
                        &self.clockAllowance,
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
        impl alloy_sol_types::SolType for CommitmentStandingView {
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
        impl alloy_sol_types::SolStruct for CommitmentStandingView {
            const NAME: &'static str = "CommitmentStandingView";
            #[inline]
            fn eip712_root_type() -> alloy_sol_types::private::Cow<'static, str> {
                alloy_sol_types::private::Cow::Borrowed(
                    "CommitmentStandingView(bool joined,bytes32 finalState,address claimer,bool clockRunning,uint64 clockDeadline,uint64 clockAllowance)",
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
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::eip712_data_word(
                            &self.joined,
                        )
                        .0,
                    <Machine::Hash as alloy_sol_types::SolType>::eip712_data_word(
                            &self.finalState,
                        )
                        .0,
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::eip712_data_word(
                            &self.claimer,
                        )
                        .0,
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::eip712_data_word(
                            &self.clockRunning,
                        )
                        .0,
                    <Time::Instant as alloy_sol_types::SolType>::eip712_data_word(
                            &self.clockDeadline,
                        )
                        .0,
                    <Time::Duration as alloy_sol_types::SolType>::eip712_data_word(
                            &self.clockAllowance,
                        )
                        .0,
                ]
                    .concat()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for CommitmentStandingView {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                0usize
                    + <alloy::sol_types::sol_data::Bool as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.joined,
                    )
                    + <Machine::Hash as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.finalState,
                    )
                    + <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.claimer,
                    )
                    + <alloy::sol_types::sol_data::Bool as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.clockRunning,
                    )
                    + <Time::Instant as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.clockDeadline,
                    )
                    + <Time::Duration as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.clockAllowance,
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
                <alloy::sol_types::sol_data::Bool as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.joined,
                    out,
                );
                <Machine::Hash as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.finalState,
                    out,
                );
                <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.claimer,
                    out,
                );
                <alloy::sol_types::sol_data::Bool as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.clockRunning,
                    out,
                );
                <Time::Instant as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.clockDeadline,
                    out,
                );
                <Time::Duration as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.clockAllowance,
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
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
struct InnerResultView { InnerTournamentDisposition disposition; Tree.Node parentCommitment; Time.Duration pausedAllowance; }
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InnerResultView {
        #[allow(missing_docs)]
        pub disposition: <InnerTournamentDisposition as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub parentCommitment: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub pausedAllowance: <Time::Duration as alloy::sol_types::SolType>::RustType,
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
            InnerTournamentDisposition,
            Tree::Node,
            Time::Duration,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            <InnerTournamentDisposition as alloy::sol_types::SolType>::RustType,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Time::Duration as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<InnerResultView> for UnderlyingRustTuple<'_> {
            fn from(value: InnerResultView) -> Self {
                (value.disposition, value.parentCommitment, value.pausedAllowance)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InnerResultView {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    disposition: tuple.0,
                    parentCommitment: tuple.1,
                    pausedAllowance: tuple.2,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for InnerResultView {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Self> for InnerResultView {
            #[inline]
            fn stv_to_tokens(&self) -> <Self as alloy_sol_types::SolType>::Token<'_> {
                (
                    <InnerTournamentDisposition as alloy_sol_types::SolType>::tokenize(
                        &self.disposition,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.parentCommitment,
                    ),
                    <Time::Duration as alloy_sol_types::SolType>::tokenize(
                        &self.pausedAllowance,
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
        impl alloy_sol_types::SolType for InnerResultView {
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
        impl alloy_sol_types::SolStruct for InnerResultView {
            const NAME: &'static str = "InnerResultView";
            #[inline]
            fn eip712_root_type() -> alloy_sol_types::private::Cow<'static, str> {
                alloy_sol_types::private::Cow::Borrowed(
                    "InnerResultView(uint8 disposition,bytes32 parentCommitment,uint64 pausedAllowance)",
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
                    <InnerTournamentDisposition as alloy_sol_types::SolType>::eip712_data_word(
                            &self.disposition,
                        )
                        .0,
                    <Tree::Node as alloy_sol_types::SolType>::eip712_data_word(
                            &self.parentCommitment,
                        )
                        .0,
                    <Time::Duration as alloy_sol_types::SolType>::eip712_data_word(
                            &self.pausedAllowance,
                        )
                        .0,
                ]
                    .concat()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for InnerResultView {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                0usize
                    + <InnerTournamentDisposition as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.disposition,
                    )
                    + <Tree::Node as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.parentCommitment,
                    )
                    + <Time::Duration as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.pausedAllowance,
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
                <InnerTournamentDisposition as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.disposition,
                    out,
                );
                <Tree::Node as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.parentCommitment,
                    out,
                );
                <Time::Duration as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.pausedAllowance,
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
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
struct ReadyToSealMatchView { Tree.Node revealingParent; Tree.Node waitingLeft; Tree.Node waitingRight; uint256 segmentStartPosition; uint256 segmentStartCycle; CommitmentSide responder; }
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ReadyToSealMatchView {
        #[allow(missing_docs)]
        pub revealingParent: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub waitingLeft: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub waitingRight: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub segmentStartPosition: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub segmentStartCycle: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub responder: <CommitmentSide as alloy::sol_types::SolType>::RustType,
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
            Tree::Node,
            Tree::Node,
            Tree::Node,
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Uint<256>,
            CommitmentSide,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            alloy::sol_types::private::primitives::aliases::U256,
            alloy::sol_types::private::primitives::aliases::U256,
            <CommitmentSide as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<ReadyToSealMatchView> for UnderlyingRustTuple<'_> {
            fn from(value: ReadyToSealMatchView) -> Self {
                (
                    value.revealingParent,
                    value.waitingLeft,
                    value.waitingRight,
                    value.segmentStartPosition,
                    value.segmentStartCycle,
                    value.responder,
                )
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for ReadyToSealMatchView {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    revealingParent: tuple.0,
                    waitingLeft: tuple.1,
                    waitingRight: tuple.2,
                    segmentStartPosition: tuple.3,
                    segmentStartCycle: tuple.4,
                    responder: tuple.5,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for ReadyToSealMatchView {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Self> for ReadyToSealMatchView {
            #[inline]
            fn stv_to_tokens(&self) -> <Self as alloy_sol_types::SolType>::Token<'_> {
                (
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.revealingParent,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.waitingLeft,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.waitingRight,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.segmentStartPosition),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.segmentStartCycle),
                    <CommitmentSide as alloy_sol_types::SolType>::tokenize(
                        &self.responder,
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
        impl alloy_sol_types::SolType for ReadyToSealMatchView {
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
        impl alloy_sol_types::SolStruct for ReadyToSealMatchView {
            const NAME: &'static str = "ReadyToSealMatchView";
            #[inline]
            fn eip712_root_type() -> alloy_sol_types::private::Cow<'static, str> {
                alloy_sol_types::private::Cow::Borrowed(
                    "ReadyToSealMatchView(bytes32 revealingParent,bytes32 waitingLeft,bytes32 waitingRight,uint256 segmentStartPosition,uint256 segmentStartCycle,uint8 responder)",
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
                    <Tree::Node as alloy_sol_types::SolType>::eip712_data_word(
                            &self.revealingParent,
                        )
                        .0,
                    <Tree::Node as alloy_sol_types::SolType>::eip712_data_word(
                            &self.waitingLeft,
                        )
                        .0,
                    <Tree::Node as alloy_sol_types::SolType>::eip712_data_word(
                            &self.waitingRight,
                        )
                        .0,
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::eip712_data_word(
                            &self.segmentStartPosition,
                        )
                        .0,
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::eip712_data_word(
                            &self.segmentStartCycle,
                        )
                        .0,
                    <CommitmentSide as alloy_sol_types::SolType>::eip712_data_word(
                            &self.responder,
                        )
                        .0,
                ]
                    .concat()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for ReadyToSealMatchView {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                0usize
                    + <Tree::Node as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.revealingParent,
                    )
                    + <Tree::Node as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.waitingLeft,
                    )
                    + <Tree::Node as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.waitingRight,
                    )
                    + <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.segmentStartPosition,
                    )
                    + <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.segmentStartCycle,
                    )
                    + <CommitmentSide as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.responder,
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
                <Tree::Node as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.revealingParent,
                    out,
                );
                <Tree::Node as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.waitingLeft,
                    out,
                );
                <Tree::Node as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.waitingRight,
                    out,
                );
                <alloy::sol_types::sol_data::Uint<
                    256,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.segmentStartPosition,
                    out,
                );
                <alloy::sol_types::sol_data::Uint<
                    256,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.segmentStartCycle,
                    out,
                );
                <CommitmentSide as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.responder,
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
struct SealedMatchView { Machine.Hash agreeState; uint256 divergencePosition; uint256 divergenceCycle; Machine.Hash finalStateOne; Machine.Hash finalStateTwo; }
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct SealedMatchView {
        #[allow(missing_docs)]
        pub agreeState: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub divergencePosition: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub divergenceCycle: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub finalStateOne: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub finalStateTwo: <Machine::Hash as alloy::sol_types::SolType>::RustType,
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
            Machine::Hash,
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Uint<256>,
            Machine::Hash,
            Machine::Hash,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            <Machine::Hash as alloy::sol_types::SolType>::RustType,
            alloy::sol_types::private::primitives::aliases::U256,
            alloy::sol_types::private::primitives::aliases::U256,
            <Machine::Hash as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<SealedMatchView> for UnderlyingRustTuple<'_> {
            fn from(value: SealedMatchView) -> Self {
                (
                    value.agreeState,
                    value.divergencePosition,
                    value.divergenceCycle,
                    value.finalStateOne,
                    value.finalStateTwo,
                )
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for SealedMatchView {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    agreeState: tuple.0,
                    divergencePosition: tuple.1,
                    divergenceCycle: tuple.2,
                    finalStateOne: tuple.3,
                    finalStateTwo: tuple.4,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for SealedMatchView {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Self> for SealedMatchView {
            #[inline]
            fn stv_to_tokens(&self) -> <Self as alloy_sol_types::SolType>::Token<'_> {
                (
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.agreeState,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.divergencePosition),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.divergenceCycle),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.finalStateOne,
                    ),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.finalStateTwo,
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
        impl alloy_sol_types::SolType for SealedMatchView {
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
        impl alloy_sol_types::SolStruct for SealedMatchView {
            const NAME: &'static str = "SealedMatchView";
            #[inline]
            fn eip712_root_type() -> alloy_sol_types::private::Cow<'static, str> {
                alloy_sol_types::private::Cow::Borrowed(
                    "SealedMatchView(bytes32 agreeState,uint256 divergencePosition,uint256 divergenceCycle,bytes32 finalStateOne,bytes32 finalStateTwo)",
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
                    <Machine::Hash as alloy_sol_types::SolType>::eip712_data_word(
                            &self.agreeState,
                        )
                        .0,
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::eip712_data_word(
                            &self.divergencePosition,
                        )
                        .0,
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::eip712_data_word(
                            &self.divergenceCycle,
                        )
                        .0,
                    <Machine::Hash as alloy_sol_types::SolType>::eip712_data_word(
                            &self.finalStateOne,
                        )
                        .0,
                    <Machine::Hash as alloy_sol_types::SolType>::eip712_data_word(
                            &self.finalStateTwo,
                        )
                        .0,
                ]
                    .concat()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for SealedMatchView {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                0usize
                    + <Machine::Hash as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.agreeState,
                    )
                    + <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.divergencePosition,
                    )
                    + <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.divergenceCycle,
                    )
                    + <Machine::Hash as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.finalStateOne,
                    )
                    + <Machine::Hash as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.finalStateTwo,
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
                <Machine::Hash as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.agreeState,
                    out,
                );
                <alloy::sol_types::sol_data::Uint<
                    256,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.divergencePosition,
                    out,
                );
                <alloy::sol_types::sol_data::Uint<
                    256,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.divergenceCycle,
                    out,
                );
                <Machine::Hash as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.finalStateOne,
                    out,
                );
                <Machine::Hash as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.finalStateTwo,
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
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
struct TournamentDescriptor { Machine.Hash initialHash; uint256 baseCycle; uint64 log2Stride; uint64 height; uint64 level; TournamentKind kind; Time.Instant startInstant; Time.Duration allowance; }
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct TournamentDescriptor {
        #[allow(missing_docs)]
        pub initialHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub baseCycle: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub log2Stride: u64,
        #[allow(missing_docs)]
        pub height: u64,
        #[allow(missing_docs)]
        pub level: u64,
        #[allow(missing_docs)]
        pub kind: <TournamentKind as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub startInstant: <Time::Instant as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub allowance: <Time::Duration as alloy::sol_types::SolType>::RustType,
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
            Machine::Hash,
            alloy::sol_types::sol_data::Uint<256>,
            alloy::sol_types::sol_data::Uint<64>,
            alloy::sol_types::sol_data::Uint<64>,
            alloy::sol_types::sol_data::Uint<64>,
            TournamentKind,
            Time::Instant,
            Time::Duration,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            <Machine::Hash as alloy::sol_types::SolType>::RustType,
            alloy::sol_types::private::primitives::aliases::U256,
            u64,
            u64,
            u64,
            <TournamentKind as alloy::sol_types::SolType>::RustType,
            <Time::Instant as alloy::sol_types::SolType>::RustType,
            <Time::Duration as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<TournamentDescriptor> for UnderlyingRustTuple<'_> {
            fn from(value: TournamentDescriptor) -> Self {
                (
                    value.initialHash,
                    value.baseCycle,
                    value.log2Stride,
                    value.height,
                    value.level,
                    value.kind,
                    value.startInstant,
                    value.allowance,
                )
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for TournamentDescriptor {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    initialHash: tuple.0,
                    baseCycle: tuple.1,
                    log2Stride: tuple.2,
                    height: tuple.3,
                    level: tuple.4,
                    kind: tuple.5,
                    startInstant: tuple.6,
                    allowance: tuple.7,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for TournamentDescriptor {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Self> for TournamentDescriptor {
            #[inline]
            fn stv_to_tokens(&self) -> <Self as alloy_sol_types::SolType>::Token<'_> {
                (
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.initialHash,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.baseCycle),
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::tokenize(&self.log2Stride),
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::tokenize(&self.height),
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::tokenize(&self.level),
                    <TournamentKind as alloy_sol_types::SolType>::tokenize(&self.kind),
                    <Time::Instant as alloy_sol_types::SolType>::tokenize(
                        &self.startInstant,
                    ),
                    <Time::Duration as alloy_sol_types::SolType>::tokenize(
                        &self.allowance,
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
        impl alloy_sol_types::SolType for TournamentDescriptor {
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
        impl alloy_sol_types::SolStruct for TournamentDescriptor {
            const NAME: &'static str = "TournamentDescriptor";
            #[inline]
            fn eip712_root_type() -> alloy_sol_types::private::Cow<'static, str> {
                alloy_sol_types::private::Cow::Borrowed(
                    "TournamentDescriptor(bytes32 initialHash,uint256 baseCycle,uint64 log2Stride,uint64 height,uint64 level,uint8 kind,uint64 startInstant,uint64 allowance)",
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
                    <Machine::Hash as alloy_sol_types::SolType>::eip712_data_word(
                            &self.initialHash,
                        )
                        .0,
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::eip712_data_word(&self.baseCycle)
                        .0,
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::eip712_data_word(&self.log2Stride)
                        .0,
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::eip712_data_word(&self.height)
                        .0,
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::eip712_data_word(&self.level)
                        .0,
                    <TournamentKind as alloy_sol_types::SolType>::eip712_data_word(
                            &self.kind,
                        )
                        .0,
                    <Time::Instant as alloy_sol_types::SolType>::eip712_data_word(
                            &self.startInstant,
                        )
                        .0,
                    <Time::Duration as alloy_sol_types::SolType>::eip712_data_word(
                            &self.allowance,
                        )
                        .0,
                ]
                    .concat()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for TournamentDescriptor {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                0usize
                    + <Machine::Hash as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.initialHash,
                    )
                    + <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.baseCycle,
                    )
                    + <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.log2Stride,
                    )
                    + <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.height,
                    )
                    + <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::EventTopic>::topic_preimage_length(&rust.level)
                    + <TournamentKind as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.kind,
                    )
                    + <Time::Instant as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.startInstant,
                    )
                    + <Time::Duration as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.allowance,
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
                <Machine::Hash as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.initialHash,
                    out,
                );
                <alloy::sol_types::sol_data::Uint<
                    256,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.baseCycle,
                    out,
                );
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.log2Stride,
                    out,
                );
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.height,
                    out,
                );
                <alloy::sol_types::sol_data::Uint<
                    64,
                > as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.level,
                    out,
                );
                <TournamentKind as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.kind,
                    out,
                );
                <Time::Instant as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.startInstant,
                    out,
                );
                <Time::Duration as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.allowance,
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
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**```solidity
struct TournamentStandingView { TournamentStanding standing; bool acceptsJoins; bool hasCandidate; Tree.Node candidate; Machine.Hash finalState; Tree.Node parentCommitment; Time.Instant finishedAt; Time.Instant winnerExpiresAt; }
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct TournamentStandingView {
        #[allow(missing_docs)]
        pub standing: <TournamentStanding as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub acceptsJoins: bool,
        #[allow(missing_docs)]
        pub hasCandidate: bool,
        #[allow(missing_docs)]
        pub candidate: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub finalState: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub parentCommitment: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub finishedAt: <Time::Instant as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub winnerExpiresAt: <Time::Instant as alloy::sol_types::SolType>::RustType,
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
            TournamentStanding,
            alloy::sol_types::sol_data::Bool,
            alloy::sol_types::sol_data::Bool,
            Tree::Node,
            Machine::Hash,
            Tree::Node,
            Time::Instant,
            Time::Instant,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            <TournamentStanding as alloy::sol_types::SolType>::RustType,
            bool,
            bool,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Machine::Hash as alloy::sol_types::SolType>::RustType,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Time::Instant as alloy::sol_types::SolType>::RustType,
            <Time::Instant as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<TournamentStandingView> for UnderlyingRustTuple<'_> {
            fn from(value: TournamentStandingView) -> Self {
                (
                    value.standing,
                    value.acceptsJoins,
                    value.hasCandidate,
                    value.candidate,
                    value.finalState,
                    value.parentCommitment,
                    value.finishedAt,
                    value.winnerExpiresAt,
                )
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for TournamentStandingView {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    standing: tuple.0,
                    acceptsJoins: tuple.1,
                    hasCandidate: tuple.2,
                    candidate: tuple.3,
                    finalState: tuple.4,
                    parentCommitment: tuple.5,
                    finishedAt: tuple.6,
                    winnerExpiresAt: tuple.7,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolValue for TournamentStandingView {
            type SolType = Self;
        }
        #[automatically_derived]
        impl alloy_sol_types::private::SolTypeValue<Self> for TournamentStandingView {
            #[inline]
            fn stv_to_tokens(&self) -> <Self as alloy_sol_types::SolType>::Token<'_> {
                (
                    <TournamentStanding as alloy_sol_types::SolType>::tokenize(
                        &self.standing,
                    ),
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.acceptsJoins,
                    ),
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::tokenize(
                        &self.hasCandidate,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.candidate),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.finalState,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.parentCommitment,
                    ),
                    <Time::Instant as alloy_sol_types::SolType>::tokenize(
                        &self.finishedAt,
                    ),
                    <Time::Instant as alloy_sol_types::SolType>::tokenize(
                        &self.winnerExpiresAt,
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
        impl alloy_sol_types::SolType for TournamentStandingView {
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
        impl alloy_sol_types::SolStruct for TournamentStandingView {
            const NAME: &'static str = "TournamentStandingView";
            #[inline]
            fn eip712_root_type() -> alloy_sol_types::private::Cow<'static, str> {
                alloy_sol_types::private::Cow::Borrowed(
                    "TournamentStandingView(uint8 standing,bool acceptsJoins,bool hasCandidate,bytes32 candidate,bytes32 finalState,bytes32 parentCommitment,uint64 finishedAt,uint64 winnerExpiresAt)",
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
                    <TournamentStanding as alloy_sol_types::SolType>::eip712_data_word(
                            &self.standing,
                        )
                        .0,
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::eip712_data_word(
                            &self.acceptsJoins,
                        )
                        .0,
                    <alloy::sol_types::sol_data::Bool as alloy_sol_types::SolType>::eip712_data_word(
                            &self.hasCandidate,
                        )
                        .0,
                    <Tree::Node as alloy_sol_types::SolType>::eip712_data_word(
                            &self.candidate,
                        )
                        .0,
                    <Machine::Hash as alloy_sol_types::SolType>::eip712_data_word(
                            &self.finalState,
                        )
                        .0,
                    <Tree::Node as alloy_sol_types::SolType>::eip712_data_word(
                            &self.parentCommitment,
                        )
                        .0,
                    <Time::Instant as alloy_sol_types::SolType>::eip712_data_word(
                            &self.finishedAt,
                        )
                        .0,
                    <Time::Instant as alloy_sol_types::SolType>::eip712_data_word(
                            &self.winnerExpiresAt,
                        )
                        .0,
                ]
                    .concat()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::EventTopic for TournamentStandingView {
            #[inline]
            fn topic_preimage_length(rust: &Self::RustType) -> usize {
                0usize
                    + <TournamentStanding as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.standing,
                    )
                    + <alloy::sol_types::sol_data::Bool as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.acceptsJoins,
                    )
                    + <alloy::sol_types::sol_data::Bool as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.hasCandidate,
                    )
                    + <Tree::Node as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.candidate,
                    )
                    + <Machine::Hash as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.finalState,
                    )
                    + <Tree::Node as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.parentCommitment,
                    )
                    + <Time::Instant as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.finishedAt,
                    )
                    + <Time::Instant as alloy_sol_types::EventTopic>::topic_preimage_length(
                        &rust.winnerExpiresAt,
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
                <TournamentStanding as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.standing,
                    out,
                );
                <alloy::sol_types::sol_data::Bool as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.acceptsJoins,
                    out,
                );
                <alloy::sol_types::sol_data::Bool as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.hasCandidate,
                    out,
                );
                <Tree::Node as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.candidate,
                    out,
                );
                <Machine::Hash as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.finalState,
                    out,
                );
                <Tree::Node as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.parentCommitment,
                    out,
                );
                <Time::Instant as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.finishedAt,
                    out,
                );
                <Time::Instant as alloy_sol_types::EventTopic>::encode_topic_preimage(
                    &rust.winnerExpiresAt,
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
    /**Custom error with signature `CannotAdvanceTimedOutClock()` and selector `0x95390eff`.
```solidity
error CannotAdvanceTimedOutClock();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct CannotAdvanceTimedOutClock;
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
        impl ::core::convert::From<CannotAdvanceTimedOutClock>
        for UnderlyingRustTuple<'_> {
            fn from(value: CannotAdvanceTimedOutClock) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for CannotAdvanceTimedOutClock {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for CannotAdvanceTimedOutClock {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "CannotAdvanceTimedOutClock()";
            const SELECTOR: [u8; 4] = [149u8, 57u8, 14u8, 255u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `ChildTournamentCannotBeEliminated()` and selector `0x91083090`.
```solidity
error ChildTournamentCannotBeEliminated();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ChildTournamentCannotBeEliminated;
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
        impl ::core::convert::From<ChildTournamentCannotBeEliminated>
        for UnderlyingRustTuple<'_> {
            fn from(value: ChildTournamentCannotBeEliminated) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for ChildTournamentCannotBeEliminated {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for ChildTournamentCannotBeEliminated {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ChildTournamentCannotBeEliminated()";
            const SELECTOR: [u8; 4] = [145u8, 8u8, 48u8, 144u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `ChildTournamentMustBeEliminated()` and selector `0x9f09e157`.
```solidity
error ChildTournamentMustBeEliminated();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ChildTournamentMustBeEliminated;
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
        impl ::core::convert::From<ChildTournamentMustBeEliminated>
        for UnderlyingRustTuple<'_> {
            fn from(value: ChildTournamentMustBeEliminated) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for ChildTournamentMustBeEliminated {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for ChildTournamentMustBeEliminated {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ChildTournamentMustBeEliminated()";
            const SELECTOR: [u8; 4] = [159u8, 9u8, 225u8, 87u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `ChildTournamentNotFinished()` and selector `0xde0be8c2`.
```solidity
error ChildTournamentNotFinished();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ChildTournamentNotFinished;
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
        impl ::core::convert::From<ChildTournamentNotFinished>
        for UnderlyingRustTuple<'_> {
            fn from(value: ChildTournamentNotFinished) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for ChildTournamentNotFinished {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for ChildTournamentNotFinished {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ChildTournamentNotFinished()";
            const SELECTOR: [u8; 4] = [222u8, 11u8, 232u8, 194u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `ClockAlreadyInitialized()` and selector `0x0ef47687`.
```solidity
error ClockAlreadyInitialized();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ClockAlreadyInitialized;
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
        impl ::core::convert::From<ClockAlreadyInitialized> for UnderlyingRustTuple<'_> {
            fn from(value: ClockAlreadyInitialized) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for ClockAlreadyInitialized {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for ClockAlreadyInitialized {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ClockAlreadyInitialized()";
            const SELECTOR: [u8; 4] = [14u8, 244u8, 118u8, 135u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `CommitmentProofWrongSize(uint256,uint256)` and selector `0xc5ba0ac3`.
```solidity
error CommitmentProofWrongSize(uint256 treeHeight, uint256 siblingsLength);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct CommitmentProofWrongSize {
        #[allow(missing_docs)]
        pub treeHeight: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub siblingsLength: alloy::sol_types::private::primitives::aliases::U256,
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
        impl ::core::convert::From<CommitmentProofWrongSize>
        for UnderlyingRustTuple<'_> {
            fn from(value: CommitmentProofWrongSize) -> Self {
                (value.treeHeight, value.siblingsLength)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for CommitmentProofWrongSize {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    treeHeight: tuple.0,
                    siblingsLength: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for CommitmentProofWrongSize {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "CommitmentProofWrongSize(uint256,uint256)";
            const SELECTOR: [u8; 4] = [197u8, 186u8, 10u8, 195u8];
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
                    > as alloy_sol_types::SolType>::tokenize(&self.treeHeight),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.siblingsLength),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `CommitmentStateMismatch(bytes32,bytes32)` and selector `0xe96c3a65`.
```solidity
error CommitmentStateMismatch(Tree.Node expected, Tree.Node computed);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct CommitmentStateMismatch {
        #[allow(missing_docs)]
        pub expected: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub computed: <Tree::Node as alloy::sol_types::SolType>::RustType,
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
        type UnderlyingSolTuple<'a> = (Tree::Node, Tree::Node);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<CommitmentStateMismatch> for UnderlyingRustTuple<'_> {
            fn from(value: CommitmentStateMismatch) -> Self {
                (value.expected, value.computed)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for CommitmentStateMismatch {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    expected: tuple.0,
                    computed: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for CommitmentStateMismatch {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "CommitmentStateMismatch(bytes32,bytes32)";
            const SELECTOR: [u8; 4] = [233u8, 108u8, 58u8, 101u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.expected),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.computed),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `IncorrectAgreeState(bytes32,bytes32)` and selector `0x773af801`.
```solidity
error IncorrectAgreeState(Machine.Hash initialState, Machine.Hash agreeState);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct IncorrectAgreeState {
        #[allow(missing_docs)]
        pub initialState: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub agreeState: <Machine::Hash as alloy::sol_types::SolType>::RustType,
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
        type UnderlyingSolTuple<'a> = (Machine::Hash, Machine::Hash);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            <Machine::Hash as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<IncorrectAgreeState> for UnderlyingRustTuple<'_> {
            fn from(value: IncorrectAgreeState) -> Self {
                (value.initialState, value.agreeState)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for IncorrectAgreeState {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    initialState: tuple.0,
                    agreeState: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for IncorrectAgreeState {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "IncorrectAgreeState(bytes32,bytes32)";
            const SELECTOR: [u8; 4] = [119u8, 58u8, 248u8, 1u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.initialState,
                    ),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.agreeState,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `InsufficientBond()` and selector `0xe92c469f`.
```solidity
error InsufficientBond();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InsufficientBond;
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
        impl ::core::convert::From<InsufficientBond> for UnderlyingRustTuple<'_> {
            fn from(value: InsufficientBond) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InsufficientBond {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InsufficientBond {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InsufficientBond()";
            const SELECTOR: [u8; 4] = [233u8, 44u8, 70u8, 159u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `InvalidChildrenNodes(bytes32,bytes32,bytes32)` and selector `0x65ef509a`.
```solidity
error InvalidChildrenNodes(Tree.Node expectedParent, Tree.Node leftChild, Tree.Node rightChild);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidChildrenNodes {
        #[allow(missing_docs)]
        pub expectedParent: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub leftChild: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub rightChild: <Tree::Node as alloy::sol_types::SolType>::RustType,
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
        type UnderlyingSolTuple<'a> = (Tree::Node, Tree::Node, Tree::Node);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<InvalidChildrenNodes> for UnderlyingRustTuple<'_> {
            fn from(value: InvalidChildrenNodes) -> Self {
                (value.expectedParent, value.leftChild, value.rightChild)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for InvalidChildrenNodes {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    expectedParent: tuple.0,
                    leftChild: tuple.1,
                    rightChild: tuple.2,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidChildrenNodes {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidChildrenNodes(bytes32,bytes32,bytes32)";
            const SELECTOR: [u8; 4] = [101u8, 239u8, 80u8, 154u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.expectedParent,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.leftChild),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.rightChild),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `InvalidContestedFinalState(bytes32,bytes32,bytes32)` and selector `0xca5aceb3`.
```solidity
error InvalidContestedFinalState(Machine.Hash contestedFinalStateOne, Machine.Hash contestedFinalStateTwo, Machine.Hash finalState);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct InvalidContestedFinalState {
        #[allow(missing_docs)]
        pub contestedFinalStateOne: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub contestedFinalStateTwo: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub finalState: <Machine::Hash as alloy::sol_types::SolType>::RustType,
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
        type UnderlyingSolTuple<'a> = (Machine::Hash, Machine::Hash, Machine::Hash);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            <Machine::Hash as alloy::sol_types::SolType>::RustType,
            <Machine::Hash as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<InvalidContestedFinalState>
        for UnderlyingRustTuple<'_> {
            fn from(value: InvalidContestedFinalState) -> Self {
                (
                    value.contestedFinalStateOne,
                    value.contestedFinalStateTwo,
                    value.finalState,
                )
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for InvalidContestedFinalState {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    contestedFinalStateOne: tuple.0,
                    contestedFinalStateTwo: tuple.1,
                    finalState: tuple.2,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for InvalidContestedFinalState {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "InvalidContestedFinalState(bytes32,bytes32,bytes32)";
            const SELECTOR: [u8; 4] = [202u8, 90u8, 206u8, 179u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.contestedFinalStateOne,
                    ),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.contestedFinalStateTwo,
                    ),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.finalState,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `MatchCannotBeAdvanced()` and selector `0x9a7efb8b`.
```solidity
error MatchCannotBeAdvanced();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct MatchCannotBeAdvanced;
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
        impl ::core::convert::From<MatchCannotBeAdvanced> for UnderlyingRustTuple<'_> {
            fn from(value: MatchCannotBeAdvanced) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for MatchCannotBeAdvanced {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for MatchCannotBeAdvanced {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "MatchCannotBeAdvanced()";
            const SELECTOR: [u8; 4] = [154u8, 126u8, 251u8, 139u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `MatchCannotBeEliminatedByTimeout()` and selector `0x4defad29`.
```solidity
error MatchCannotBeEliminatedByTimeout();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct MatchCannotBeEliminatedByTimeout;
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
        impl ::core::convert::From<MatchCannotBeEliminatedByTimeout>
        for UnderlyingRustTuple<'_> {
            fn from(value: MatchCannotBeEliminatedByTimeout) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for MatchCannotBeEliminatedByTimeout {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for MatchCannotBeEliminatedByTimeout {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "MatchCannotBeEliminatedByTimeout()";
            const SELECTOR: [u8; 4] = [77u8, 239u8, 173u8, 41u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `MatchCannotBeSealed()` and selector `0x58cccff4`.
```solidity
error MatchCannotBeSealed();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct MatchCannotBeSealed;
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
        impl ::core::convert::From<MatchCannotBeSealed> for UnderlyingRustTuple<'_> {
            fn from(value: MatchCannotBeSealed) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for MatchCannotBeSealed {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for MatchCannotBeSealed {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "MatchCannotBeSealed()";
            const SELECTOR: [u8; 4] = [88u8, 204u8, 207u8, 244u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `MatchCannotBeWonByTimeout()` and selector `0x645b4c0f`.
```solidity
error MatchCannotBeWonByTimeout();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct MatchCannotBeWonByTimeout;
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
        impl ::core::convert::From<MatchCannotBeWonByTimeout>
        for UnderlyingRustTuple<'_> {
            fn from(value: MatchCannotBeWonByTimeout) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for MatchCannotBeWonByTimeout {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for MatchCannotBeWonByTimeout {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "MatchCannotBeWonByTimeout()";
            const SELECTOR: [u8; 4] = [100u8, 91u8, 76u8, 15u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `MatchDoesNotExist()` and selector `0x59e93a5f`.
```solidity
error MatchDoesNotExist();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct MatchDoesNotExist;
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
        impl ::core::convert::From<MatchDoesNotExist> for UnderlyingRustTuple<'_> {
            fn from(value: MatchDoesNotExist) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for MatchDoesNotExist {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for MatchDoesNotExist {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "MatchDoesNotExist()";
            const SELECTOR: [u8; 4] = [89u8, 233u8, 58u8, 95u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `MatchIsNotSealed()` and selector `0xbc278c2b`.
```solidity
error MatchIsNotSealed();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct MatchIsNotSealed;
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
        impl ::core::convert::From<MatchIsNotSealed> for UnderlyingRustTuple<'_> {
            fn from(value: MatchIsNotSealed) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for MatchIsNotSealed {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for MatchIsNotSealed {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "MatchIsNotSealed()";
            const SELECTOR: [u8; 4] = [188u8, 39u8, 140u8, 43u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `NoWinner()` and selector `0x8b9ae95f`.
```solidity
error NoWinner();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct NoWinner;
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
        impl ::core::convert::From<NoWinner> for UnderlyingRustTuple<'_> {
            fn from(value: NoWinner) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for NoWinner {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for NoWinner {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "NoWinner()";
            const SELECTOR: [u8; 4] = [139u8, 154u8, 233u8, 95u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `ReentrancyDetected()` and selector `0xc5f2be51`.
```solidity
error ReentrancyDetected();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct ReentrancyDetected;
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
        impl ::core::convert::From<ReentrancyDetected> for UnderlyingRustTuple<'_> {
            fn from(value: ReentrancyDetected) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for ReentrancyDetected {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for ReentrancyDetected {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "ReentrancyDetected()";
            const SELECTOR: [u8; 4] = [197u8, 242u8, 190u8, 81u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `RequireLeafTournament()` and selector `0x68158260`.
```solidity
error RequireLeafTournament();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct RequireLeafTournament;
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
        impl ::core::convert::From<RequireLeafTournament> for UnderlyingRustTuple<'_> {
            fn from(value: RequireLeafTournament) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for RequireLeafTournament {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for RequireLeafTournament {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "RequireLeafTournament()";
            const SELECTOR: [u8; 4] = [104u8, 21u8, 130u8, 96u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `RequireNonLeafTournament()` and selector `0x6740166f`.
```solidity
error RequireNonLeafTournament();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct RequireNonLeafTournament;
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
        impl ::core::convert::From<RequireNonLeafTournament>
        for UnderlyingRustTuple<'_> {
            fn from(value: RequireNonLeafTournament) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for RequireNonLeafTournament {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for RequireNonLeafTournament {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "RequireNonLeafTournament()";
            const SELECTOR: [u8; 4] = [103u8, 64u8, 22u8, 111u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `RequireNonRootTournament()` and selector `0x15b136bb`.
```solidity
error RequireNonRootTournament();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct RequireNonRootTournament;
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
        impl ::core::convert::From<RequireNonRootTournament>
        for UnderlyingRustTuple<'_> {
            fn from(value: RequireNonRootTournament) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>>
        for RequireNonRootTournament {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for RequireNonRootTournament {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "RequireNonRootTournament()";
            const SELECTOR: [u8; 4] = [21u8, 177u8, 54u8, 187u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `TournamentIsClosed()` and selector `0xac57beef`.
```solidity
error TournamentIsClosed();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct TournamentIsClosed;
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
        impl ::core::convert::From<TournamentIsClosed> for UnderlyingRustTuple<'_> {
            fn from(value: TournamentIsClosed) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for TournamentIsClosed {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for TournamentIsClosed {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "TournamentIsClosed()";
            const SELECTOR: [u8; 4] = [172u8, 87u8, 190u8, 239u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `TournamentIsFinished()` and selector `0x95ddf153`.
```solidity
error TournamentIsFinished();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct TournamentIsFinished;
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
        impl ::core::convert::From<TournamentIsFinished> for UnderlyingRustTuple<'_> {
            fn from(value: TournamentIsFinished) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for TournamentIsFinished {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for TournamentIsFinished {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "TournamentIsFinished()";
            const SELECTOR: [u8; 4] = [149u8, 221u8, 241u8, 83u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `TournamentNotFinished()` and selector `0x4abfd704`.
```solidity
error TournamentNotFinished();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct TournamentNotFinished;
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
        impl ::core::convert::From<TournamentNotFinished> for UnderlyingRustTuple<'_> {
            fn from(value: TournamentNotFinished) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for TournamentNotFinished {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for TournamentNotFinished {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "TournamentNotFinished()";
            const SELECTOR: [u8; 4] = [74u8, 191u8, 215u8, 4u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `WrongChildren(uint256,bytes32,bytes32,bytes32)` and selector `0x75af4da6`.
```solidity
error WrongChildren(uint256 whichCommitment, Tree.Node commitmentRoot, Tree.Node left, Tree.Node right);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct WrongChildren {
        #[allow(missing_docs)]
        pub whichCommitment: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub commitmentRoot: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub left: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub right: <Tree::Node as alloy::sol_types::SolType>::RustType,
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
            Tree::Node,
            Tree::Node,
            Tree::Node,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::primitives::aliases::U256,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<WrongChildren> for UnderlyingRustTuple<'_> {
            fn from(value: WrongChildren) -> Self {
                (value.whichCommitment, value.commitmentRoot, value.left, value.right)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for WrongChildren {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    whichCommitment: tuple.0,
                    commitmentRoot: tuple.1,
                    left: tuple.2,
                    right: tuple.3,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for WrongChildren {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "WrongChildren(uint256,bytes32,bytes32,bytes32)";
            const SELECTOR: [u8; 4] = [117u8, 175u8, 77u8, 166u8];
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
                    > as alloy_sol_types::SolType>::tokenize(&self.whichCommitment),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.commitmentRoot,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.left),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.right),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `WrongFinalState(uint256,bytes32,bytes32)` and selector `0xdc7f407a`.
```solidity
error WrongFinalState(uint256 whichCommitment, Machine.Hash computedPostState, Machine.Hash committedPostState);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct WrongFinalState {
        #[allow(missing_docs)]
        pub whichCommitment: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub computedPostState: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub committedPostState: <Machine::Hash as alloy::sol_types::SolType>::RustType,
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
            Machine::Hash,
            Machine::Hash,
        );
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            alloy::sol_types::private::primitives::aliases::U256,
            <Machine::Hash as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<WrongFinalState> for UnderlyingRustTuple<'_> {
            fn from(value: WrongFinalState) -> Self {
                (
                    value.whichCommitment,
                    value.computedPostState,
                    value.committedPostState,
                )
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for WrongFinalState {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    whichCommitment: tuple.0,
                    computedPostState: tuple.1,
                    committedPostState: tuple.2,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for WrongFinalState {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "WrongFinalState(uint256,bytes32,bytes32)";
            const SELECTOR: [u8; 4] = [220u8, 127u8, 64u8, 122u8];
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
                    > as alloy_sol_types::SolType>::tokenize(&self.whichCommitment),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.computedPostState,
                    ),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.committedPostState,
                    ),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `WrongNodesForStep()` and selector `0x19c030e8`.
```solidity
error WrongNodesForStep();
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct WrongNodesForStep;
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
        impl ::core::convert::From<WrongNodesForStep> for UnderlyingRustTuple<'_> {
            fn from(value: WrongNodesForStep) -> Self {
                ()
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for WrongNodesForStep {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for WrongNodesForStep {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "WrongNodesForStep()";
            const SELECTOR: [u8; 4] = [25u8, 192u8, 48u8, 232u8];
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
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Custom error with signature `WrongTournamentWinner(bytes32,bytes32)` and selector `0xd74cbd1f`.
```solidity
error WrongTournamentWinner(Tree.Node commitmentRoot, Tree.Node winner);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct WrongTournamentWinner {
        #[allow(missing_docs)]
        pub commitmentRoot: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub winner: <Tree::Node as alloy::sol_types::SolType>::RustType,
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
        type UnderlyingSolTuple<'a> = (Tree::Node, Tree::Node);
        #[doc(hidden)]
        type UnderlyingRustTuple<'a> = (
            <Tree::Node as alloy::sol_types::SolType>::RustType,
            <Tree::Node as alloy::sol_types::SolType>::RustType,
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
        impl ::core::convert::From<WrongTournamentWinner> for UnderlyingRustTuple<'_> {
            fn from(value: WrongTournamentWinner) -> Self {
                (value.commitmentRoot, value.winner)
            }
        }
        #[automatically_derived]
        #[doc(hidden)]
        impl ::core::convert::From<UnderlyingRustTuple<'_>> for WrongTournamentWinner {
            fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                Self {
                    commitmentRoot: tuple.0,
                    winner: tuple.1,
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolError for WrongTournamentWinner {
            type Parameters<'a> = UnderlyingSolTuple<'a>;
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "WrongTournamentWinner(bytes32,bytes32)";
            const SELECTOR: [u8; 4] = [215u8, 76u8, 189u8, 31u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.commitmentRoot,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.winner),
                )
            }
            #[inline]
            fn abi_decode_raw_validate(data: &[u8]) -> alloy_sol_types::Result<Self> {
                Self::abi_decode_raw_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `BondRecovered(bytes32,address,uint256,uint256)` and selector `0x11bda32901e3e37ab2859f6a8b7b525ecd2b67c579f173700ad8642346cabf4e`.
```solidity
event BondRecovered(Tree.Node indexed commitment, address indexed claimer, uint256 payment, uint256 burned);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct BondRecovered {
        #[allow(missing_docs)]
        pub commitment: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub claimer: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub payment: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub burned: alloy::sol_types::private::primitives::aliases::U256,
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
        impl alloy_sol_types::SolEvent for BondRecovered {
            type DataTuple<'a> = (
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Uint<256>,
            );
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                Tree::Node,
                alloy::sol_types::sol_data::Address,
            );
            const SIGNATURE: &'static str = "BondRecovered(bytes32,address,uint256,uint256)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                17u8, 189u8, 163u8, 41u8, 1u8, 227u8, 227u8, 122u8, 178u8, 133u8, 159u8,
                106u8, 139u8, 123u8, 82u8, 94u8, 205u8, 43u8, 103u8, 197u8, 121u8, 241u8,
                115u8, 112u8, 10u8, 216u8, 100u8, 35u8, 70u8, 202u8, 191u8, 78u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    commitment: topics.1,
                    claimer: topics.2,
                    payment: data.0,
                    burned: data.1,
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
                    > as alloy_sol_types::SolType>::tokenize(&self.payment),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.burned),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (
                    Self::SIGNATURE_HASH.into(),
                    self.commitment.clone(),
                    self.claimer.clone(),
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
                out[1usize] = <Tree::Node as alloy_sol_types::EventTopic>::encode_topic(
                    &self.commitment,
                );
                out[2usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.claimer,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for BondRecovered {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&BondRecovered> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &BondRecovered) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `CommitmentJoined(bytes32,bytes32,address)` and selector `0xf8e98e9201e0caf973fa5520838a058bd8a819e0a8f5dd1fa08c3e550d4b9872`.
```solidity
event CommitmentJoined(Tree.Node indexed commitment, Machine.Hash finalStateHash, address indexed submitter);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct CommitmentJoined {
        #[allow(missing_docs)]
        pub commitment: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub finalStateHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub submitter: alloy::sol_types::private::Address,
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
        impl alloy_sol_types::SolEvent for CommitmentJoined {
            type DataTuple<'a> = (Machine::Hash,);
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                Tree::Node,
                alloy::sol_types::sol_data::Address,
            );
            const SIGNATURE: &'static str = "CommitmentJoined(bytes32,bytes32,address)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                248u8, 233u8, 142u8, 146u8, 1u8, 224u8, 202u8, 249u8, 115u8, 250u8, 85u8,
                32u8, 131u8, 138u8, 5u8, 139u8, 216u8, 168u8, 25u8, 224u8, 168u8, 245u8,
                221u8, 31u8, 160u8, 140u8, 62u8, 85u8, 13u8, 75u8, 152u8, 114u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    commitment: topics.1,
                    finalStateHash: data.0,
                    submitter: topics.2,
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
                        &self.finalStateHash,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (
                    Self::SIGNATURE_HASH.into(),
                    self.commitment.clone(),
                    self.submitter.clone(),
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
                out[1usize] = <Tree::Node as alloy_sol_types::EventTopic>::encode_topic(
                    &self.commitment,
                );
                out[2usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.submitter,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for CommitmentJoined {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&CommitmentJoined> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &CommitmentJoined) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `LeafMatchSealed(bytes32,bytes32,bytes32,bytes32,uint256,bytes32,bytes32,uint64,uint64,uint64)` and selector `0x71fadc30cf69447f432880db37c552ec27366ea80468707d257a8e86c0d10efb`.
```solidity
event LeafMatchSealed(Match.IdHash indexed matchIdHash, Tree.Node one, Tree.Node two, Machine.Hash agreeState, uint256 divergencePosition, Machine.Hash finalStateOne, Machine.Hash finalStateTwo, Time.Instant deadlineOne, Time.Instant deadlineTwo, Time.Instant eliminableAt);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct LeafMatchSealed {
        #[allow(missing_docs)]
        pub matchIdHash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub one: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub two: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub agreeState: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub divergencePosition: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub finalStateOne: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub finalStateTwo: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub deadlineOne: <Time::Instant as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub deadlineTwo: <Time::Instant as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub eliminableAt: <Time::Instant as alloy::sol_types::SolType>::RustType,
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
        impl alloy_sol_types::SolEvent for LeafMatchSealed {
            type DataTuple<'a> = (
                Tree::Node,
                Tree::Node,
                Machine::Hash,
                alloy::sol_types::sol_data::Uint<256>,
                Machine::Hash,
                Machine::Hash,
                Time::Instant,
                Time::Instant,
                Time::Instant,
            );
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (alloy_sol_types::sol_data::FixedBytes<32>, Match::IdHash);
            const SIGNATURE: &'static str = "LeafMatchSealed(bytes32,bytes32,bytes32,bytes32,uint256,bytes32,bytes32,uint64,uint64,uint64)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                113u8, 250u8, 220u8, 48u8, 207u8, 105u8, 68u8, 127u8, 67u8, 40u8, 128u8,
                219u8, 55u8, 197u8, 82u8, 236u8, 39u8, 54u8, 110u8, 168u8, 4u8, 104u8,
                112u8, 125u8, 37u8, 122u8, 142u8, 134u8, 192u8, 209u8, 14u8, 251u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    matchIdHash: topics.1,
                    one: data.0,
                    two: data.1,
                    agreeState: data.2,
                    divergencePosition: data.3,
                    finalStateOne: data.4,
                    finalStateTwo: data.5,
                    deadlineOne: data.6,
                    deadlineTwo: data.7,
                    eliminableAt: data.8,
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
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.one),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.two),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.agreeState,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.divergencePosition),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.finalStateOne,
                    ),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.finalStateTwo,
                    ),
                    <Time::Instant as alloy_sol_types::SolType>::tokenize(
                        &self.deadlineOne,
                    ),
                    <Time::Instant as alloy_sol_types::SolType>::tokenize(
                        &self.deadlineTwo,
                    ),
                    <Time::Instant as alloy_sol_types::SolType>::tokenize(
                        &self.eliminableAt,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (Self::SIGNATURE_HASH.into(), self.matchIdHash.clone())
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
                out[1usize] = <Match::IdHash as alloy_sol_types::EventTopic>::encode_topic(
                    &self.matchIdHash,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for LeafMatchSealed {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&LeafMatchSealed> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &LeafMatchSealed) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `MatchAdvanced(bytes32,bytes32,bytes32,bytes32,bytes32,uint256,uint64,uint64,uint64)` and selector `0x7f64b1b1c9315d0c13cf8aab2cec06ca48d1e7bccd4b409bb8cd0774647bc67e`.
```solidity
event MatchAdvanced(Match.IdHash indexed matchIdHash, Tree.Node one, Tree.Node two, Tree.Node otherParent, Tree.Node leftNode, uint256 segmentStartPosition, uint64 currentHeight, Time.Instant responderDeadline, Time.Instant eliminableAt);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct MatchAdvanced {
        #[allow(missing_docs)]
        pub matchIdHash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub one: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub two: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub otherParent: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub leftNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub segmentStartPosition: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub currentHeight: u64,
        #[allow(missing_docs)]
        pub responderDeadline: <Time::Instant as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub eliminableAt: <Time::Instant as alloy::sol_types::SolType>::RustType,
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
        impl alloy_sol_types::SolEvent for MatchAdvanced {
            type DataTuple<'a> = (
                Tree::Node,
                Tree::Node,
                Tree::Node,
                Tree::Node,
                alloy::sol_types::sol_data::Uint<256>,
                alloy::sol_types::sol_data::Uint<64>,
                Time::Instant,
                Time::Instant,
            );
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (alloy_sol_types::sol_data::FixedBytes<32>, Match::IdHash);
            const SIGNATURE: &'static str = "MatchAdvanced(bytes32,bytes32,bytes32,bytes32,bytes32,uint256,uint64,uint64,uint64)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                127u8, 100u8, 177u8, 177u8, 201u8, 49u8, 93u8, 12u8, 19u8, 207u8, 138u8,
                171u8, 44u8, 236u8, 6u8, 202u8, 72u8, 209u8, 231u8, 188u8, 205u8, 75u8,
                64u8, 155u8, 184u8, 205u8, 7u8, 116u8, 100u8, 123u8, 198u8, 126u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    matchIdHash: topics.1,
                    one: data.0,
                    two: data.1,
                    otherParent: data.2,
                    leftNode: data.3,
                    segmentStartPosition: data.4,
                    currentHeight: data.5,
                    responderDeadline: data.6,
                    eliminableAt: data.7,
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
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.one),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.two),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.otherParent,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.leftNode),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.segmentStartPosition),
                    <alloy::sol_types::sol_data::Uint<
                        64,
                    > as alloy_sol_types::SolType>::tokenize(&self.currentHeight),
                    <Time::Instant as alloy_sol_types::SolType>::tokenize(
                        &self.responderDeadline,
                    ),
                    <Time::Instant as alloy_sol_types::SolType>::tokenize(
                        &self.eliminableAt,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (Self::SIGNATURE_HASH.into(), self.matchIdHash.clone())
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
                out[1usize] = <Match::IdHash as alloy_sol_types::EventTopic>::encode_topic(
                    &self.matchIdHash,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for MatchAdvanced {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&MatchAdvanced> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &MatchAdvanced) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `MatchCreated(bytes32,bytes32,bytes32,bytes32,uint64,uint64)` and selector `0xb98467806859c2b452dbfe60905ffe650a4ac0bada72cbe887f71bdb014f8d7f`.
```solidity
event MatchCreated(Match.IdHash indexed matchIdHash, Tree.Node indexed one, Tree.Node indexed two, Tree.Node leftOfTwo, Time.Instant responderDeadline, Time.Instant eliminableAt);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct MatchCreated {
        #[allow(missing_docs)]
        pub matchIdHash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub one: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub two: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub leftOfTwo: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub responderDeadline: <Time::Instant as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub eliminableAt: <Time::Instant as alloy::sol_types::SolType>::RustType,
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
        impl alloy_sol_types::SolEvent for MatchCreated {
            type DataTuple<'a> = (Tree::Node, Time::Instant, Time::Instant);
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                Match::IdHash,
                Tree::Node,
                Tree::Node,
            );
            const SIGNATURE: &'static str = "MatchCreated(bytes32,bytes32,bytes32,bytes32,uint64,uint64)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                185u8, 132u8, 103u8, 128u8, 104u8, 89u8, 194u8, 180u8, 82u8, 219u8,
                254u8, 96u8, 144u8, 95u8, 254u8, 101u8, 10u8, 74u8, 192u8, 186u8, 218u8,
                114u8, 203u8, 232u8, 135u8, 247u8, 27u8, 219u8, 1u8, 79u8, 141u8, 127u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    matchIdHash: topics.1,
                    one: topics.2,
                    two: topics.3,
                    leftOfTwo: data.0,
                    responderDeadline: data.1,
                    eliminableAt: data.2,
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
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.leftOfTwo),
                    <Time::Instant as alloy_sol_types::SolType>::tokenize(
                        &self.responderDeadline,
                    ),
                    <Time::Instant as alloy_sol_types::SolType>::tokenize(
                        &self.eliminableAt,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (
                    Self::SIGNATURE_HASH.into(),
                    self.matchIdHash.clone(),
                    self.one.clone(),
                    self.two.clone(),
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
                out[1usize] = <Match::IdHash as alloy_sol_types::EventTopic>::encode_topic(
                    &self.matchIdHash,
                );
                out[2usize] = <Tree::Node as alloy_sol_types::EventTopic>::encode_topic(
                    &self.one,
                );
                out[3usize] = <Tree::Node as alloy_sol_types::EventTopic>::encode_topic(
                    &self.two,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for MatchCreated {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&MatchCreated> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &MatchCreated) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**Event with signature `MatchDeleted(bytes32,bytes32,bytes32,uint8,uint8)` and selector `0x1d3ae066e466a0203dcc05b06daeba9922750bcf99aa7837a92123fca1287406`.
```solidity
event MatchDeleted(Match.IdHash indexed matchIdHash, Tree.Node indexed one, Tree.Node indexed two, MatchDeletionReason reason, WinnerCommitment winnerCommitment);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct MatchDeleted {
        #[allow(missing_docs)]
        pub matchIdHash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub one: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub two: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub reason: <MatchDeletionReason as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub winnerCommitment: <WinnerCommitment as alloy::sol_types::SolType>::RustType,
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
        impl alloy_sol_types::SolEvent for MatchDeleted {
            type DataTuple<'a> = (MatchDeletionReason, WinnerCommitment);
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                Match::IdHash,
                Tree::Node,
                Tree::Node,
            );
            const SIGNATURE: &'static str = "MatchDeleted(bytes32,bytes32,bytes32,uint8,uint8)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                29u8, 58u8, 224u8, 102u8, 228u8, 102u8, 160u8, 32u8, 61u8, 204u8, 5u8,
                176u8, 109u8, 174u8, 186u8, 153u8, 34u8, 117u8, 11u8, 207u8, 153u8,
                170u8, 120u8, 55u8, 169u8, 33u8, 35u8, 252u8, 161u8, 40u8, 116u8, 6u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    matchIdHash: topics.1,
                    one: topics.2,
                    two: topics.3,
                    reason: data.0,
                    winnerCommitment: data.1,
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
                    <MatchDeletionReason as alloy_sol_types::SolType>::tokenize(
                        &self.reason,
                    ),
                    <WinnerCommitment as alloy_sol_types::SolType>::tokenize(
                        &self.winnerCommitment,
                    ),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (
                    Self::SIGNATURE_HASH.into(),
                    self.matchIdHash.clone(),
                    self.one.clone(),
                    self.two.clone(),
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
                out[1usize] = <Match::IdHash as alloy_sol_types::EventTopic>::encode_topic(
                    &self.matchIdHash,
                );
                out[2usize] = <Tree::Node as alloy_sol_types::EventTopic>::encode_topic(
                    &self.one,
                );
                out[3usize] = <Tree::Node as alloy_sol_types::EventTopic>::encode_topic(
                    &self.two,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for MatchDeleted {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&MatchDeleted> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &MatchDeleted) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    /**Event with signature `NewInnerTournament(bytes32,address,bytes32,bytes32,bytes32,bytes32,(bytes32,uint256,uint64,uint64,uint64,uint8,uint64,uint64),uint256)` and selector `0x8ac9fa8a2f66ec2f1841fa997537ff3b5b13f0e6b4a276c5ce7c8c28764e2466`.
```solidity
event NewInnerTournament(Match.IdHash indexed matchIdHash, address indexed childTournament, Tree.Node one, Tree.Node two, Machine.Hash contestedFinalStateOne, Machine.Hash contestedFinalStateTwo, TournamentDescriptor descriptor, uint256 bondValue);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct NewInnerTournament {
        #[allow(missing_docs)]
        pub matchIdHash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub childTournament: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub one: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub two: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub contestedFinalStateOne: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub contestedFinalStateTwo: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub descriptor: <TournamentDescriptor as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub bondValue: alloy::sol_types::private::primitives::aliases::U256,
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
        impl alloy_sol_types::SolEvent for NewInnerTournament {
            type DataTuple<'a> = (
                Tree::Node,
                Tree::Node,
                Machine::Hash,
                Machine::Hash,
                TournamentDescriptor,
                alloy::sol_types::sol_data::Uint<256>,
            );
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                Match::IdHash,
                alloy::sol_types::sol_data::Address,
            );
            const SIGNATURE: &'static str = "NewInnerTournament(bytes32,address,bytes32,bytes32,bytes32,bytes32,(bytes32,uint256,uint64,uint64,uint64,uint8,uint64,uint64),uint256)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                138u8, 201u8, 250u8, 138u8, 47u8, 102u8, 236u8, 47u8, 24u8, 65u8, 250u8,
                153u8, 117u8, 55u8, 255u8, 59u8, 91u8, 19u8, 240u8, 230u8, 180u8, 162u8,
                118u8, 197u8, 206u8, 124u8, 140u8, 40u8, 118u8, 78u8, 36u8, 102u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    matchIdHash: topics.1,
                    childTournament: topics.2,
                    one: data.0,
                    two: data.1,
                    contestedFinalStateOne: data.2,
                    contestedFinalStateTwo: data.3,
                    descriptor: data.4,
                    bondValue: data.5,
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
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.one),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.two),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.contestedFinalStateOne,
                    ),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.contestedFinalStateTwo,
                    ),
                    <TournamentDescriptor as alloy_sol_types::SolType>::tokenize(
                        &self.descriptor,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.bondValue),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (
                    Self::SIGNATURE_HASH.into(),
                    self.matchIdHash.clone(),
                    self.childTournament.clone(),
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
                out[1usize] = <Match::IdHash as alloy_sol_types::EventTopic>::encode_topic(
                    &self.matchIdHash,
                );
                out[2usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.childTournament,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for NewInnerTournament {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&NewInnerTournament> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &NewInnerTournament) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `PartialBondRefund(address,uint256,bool)` and selector `0xeff3c62ee3695d2aab88b472c281a81d4f20bd5e8b13b775210e77a228d46926`.
```solidity
event PartialBondRefund(address indexed recipient, uint256 value, bool indexed success);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct PartialBondRefund {
        #[allow(missing_docs)]
        pub recipient: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub value: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub success: bool,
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
        impl alloy_sol_types::SolEvent for PartialBondRefund {
            type DataTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (
                alloy_sol_types::sol_data::FixedBytes<32>,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Bool,
            );
            const SIGNATURE: &'static str = "PartialBondRefund(address,uint256,bool)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                239u8, 243u8, 198u8, 46u8, 227u8, 105u8, 93u8, 42u8, 171u8, 136u8, 180u8,
                114u8, 194u8, 129u8, 168u8, 29u8, 79u8, 32u8, 189u8, 94u8, 139u8, 19u8,
                183u8, 117u8, 33u8, 14u8, 119u8, 162u8, 40u8, 212u8, 105u8, 38u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    recipient: topics.1,
                    value: data.0,
                    success: topics.2,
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
                    > as alloy_sol_types::SolType>::tokenize(&self.value),
                )
            }
            #[inline]
            fn topics(&self) -> <Self::TopicList as alloy_sol_types::SolType>::RustType {
                (
                    Self::SIGNATURE_HASH.into(),
                    self.recipient.clone(),
                    self.success.clone(),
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
                out[1usize] = <alloy::sol_types::sol_data::Address as alloy_sol_types::EventTopic>::encode_topic(
                    &self.recipient,
                );
                out[2usize] = <alloy::sol_types::sol_data::Bool as alloy_sol_types::EventTopic>::encode_topic(
                    &self.success,
                );
                Ok(())
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::private::IntoLogData for PartialBondRefund {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&PartialBondRefund> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &PartialBondRefund) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Event with signature `StandingChanged(uint256,bytes32,bytes32,uint64,uint64)` and selector `0x2fbc19cf9980c334e64332c6587cddbdddc46fcbf678fe3f062427570b7fdefd`.
```solidity
event StandingChanged(uint256 matchCount, Tree.Node dangling, Tree.Node parentCommitment, Time.Instant resultAt, Time.Instant winnerExpiresAt);
```*/
    #[allow(
        non_camel_case_types,
        non_snake_case,
        clippy::pub_underscore_fields,
        clippy::style
    )]
    #[derive(Clone)]
    pub struct StandingChanged {
        #[allow(missing_docs)]
        pub matchCount: alloy::sol_types::private::primitives::aliases::U256,
        #[allow(missing_docs)]
        pub dangling: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub parentCommitment: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub resultAt: <Time::Instant as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub winnerExpiresAt: <Time::Instant as alloy::sol_types::SolType>::RustType,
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
        impl alloy_sol_types::SolEvent for StandingChanged {
            type DataTuple<'a> = (
                alloy::sol_types::sol_data::Uint<256>,
                Tree::Node,
                Tree::Node,
                Time::Instant,
                Time::Instant,
            );
            type DataToken<'a> = <Self::DataTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type TopicList = (alloy_sol_types::sol_data::FixedBytes<32>,);
            const SIGNATURE: &'static str = "StandingChanged(uint256,bytes32,bytes32,uint64,uint64)";
            const SIGNATURE_HASH: alloy_sol_types::private::B256 = alloy_sol_types::private::B256::new([
                47u8, 188u8, 25u8, 207u8, 153u8, 128u8, 195u8, 52u8, 230u8, 67u8, 50u8,
                198u8, 88u8, 124u8, 221u8, 189u8, 221u8, 196u8, 111u8, 203u8, 246u8,
                120u8, 254u8, 63u8, 6u8, 36u8, 39u8, 87u8, 11u8, 127u8, 222u8, 253u8,
            ]);
            const ANONYMOUS: bool = false;
            #[allow(unused_variables)]
            #[inline]
            fn new(
                topics: <Self::TopicList as alloy_sol_types::SolType>::RustType,
                data: <Self::DataTuple<'_> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                Self {
                    matchCount: data.0,
                    dangling: data.1,
                    parentCommitment: data.2,
                    resultAt: data.3,
                    winnerExpiresAt: data.4,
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
                    > as alloy_sol_types::SolType>::tokenize(&self.matchCount),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.dangling),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.parentCommitment,
                    ),
                    <Time::Instant as alloy_sol_types::SolType>::tokenize(
                        &self.resultAt,
                    ),
                    <Time::Instant as alloy_sol_types::SolType>::tokenize(
                        &self.winnerExpiresAt,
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
        impl alloy_sol_types::private::IntoLogData for StandingChanged {
            fn to_log_data(&self) -> alloy_sol_types::private::LogData {
                From::from(self)
            }
            fn into_log_data(self) -> alloy_sol_types::private::LogData {
                From::from(&self)
            }
        }
        #[automatically_derived]
        impl From<&StandingChanged> for alloy_sol_types::private::LogData {
            #[inline]
            fn from(this: &StandingChanged) -> alloy_sol_types::private::LogData {
                alloy_sol_types::SolEvent::encode_log_data(this)
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `advanceMatch((bytes32,bytes32),bytes32,bytes32,bytes32,bytes32)` and selector `0xfcc85391`.
```solidity
function advanceMatch(Match.Id memory matchId, Tree.Node leftNode, Tree.Node rightNode, Tree.Node newLeftNode, Tree.Node newRightNode) external;
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct advanceMatchCall {
        #[allow(missing_docs)]
        pub matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub leftNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub rightNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub newLeftNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub newRightNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
    }
    ///Container type for the return parameters of the [`advanceMatch((bytes32,bytes32),bytes32,bytes32,bytes32,bytes32)`](advanceMatchCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct advanceMatchReturn {}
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
                Match::Id,
                Tree::Node,
                Tree::Node,
                Tree::Node,
                Tree::Node,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::Id as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<advanceMatchCall> for UnderlyingRustTuple<'_> {
                fn from(value: advanceMatchCall) -> Self {
                    (
                        value.matchId,
                        value.leftNode,
                        value.rightNode,
                        value.newLeftNode,
                        value.newRightNode,
                    )
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for advanceMatchCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        matchId: tuple.0,
                        leftNode: tuple.1,
                        rightNode: tuple.2,
                        newLeftNode: tuple.3,
                        newRightNode: tuple.4,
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
            impl ::core::convert::From<advanceMatchReturn> for UnderlyingRustTuple<'_> {
                fn from(value: advanceMatchReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for advanceMatchReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl advanceMatchReturn {
            fn _tokenize(
                &self,
            ) -> <advanceMatchCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for advanceMatchCall {
            type Parameters<'a> = (
                Match::Id,
                Tree::Node,
                Tree::Node,
                Tree::Node,
                Tree::Node,
            );
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = advanceMatchReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "advanceMatch((bytes32,bytes32),bytes32,bytes32,bytes32,bytes32)";
            const SELECTOR: [u8; 4] = [252u8, 200u8, 83u8, 145u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Match::Id as alloy_sol_types::SolType>::tokenize(&self.matchId),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.leftNode),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.rightNode),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.newLeftNode,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.newRightNode,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                advanceMatchReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `bisectingMatch(bytes32)` and selector `0xb8bc3e5d`.
```solidity
function bisectingMatch(Match.IdHash matchIdHash) external view returns (Match.Phase actualPhase, BisectingMatchView memory value);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct bisectingMatchCall {
        #[allow(missing_docs)]
        pub matchIdHash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`bisectingMatch(bytes32)`](bisectingMatchCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct bisectingMatchReturn {
        #[allow(missing_docs)]
        pub actualPhase: <Match::Phase as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub value: <BisectingMatchView as alloy::sol_types::SolType>::RustType,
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
            type UnderlyingSolTuple<'a> = (Match::IdHash,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::IdHash as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<bisectingMatchCall> for UnderlyingRustTuple<'_> {
                fn from(value: bisectingMatchCall) -> Self {
                    (value.matchIdHash,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for bisectingMatchCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { matchIdHash: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (Match::Phase, BisectingMatchView);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::Phase as alloy::sol_types::SolType>::RustType,
                <BisectingMatchView as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<bisectingMatchReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: bisectingMatchReturn) -> Self {
                    (value.actualPhase, value.value)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for bisectingMatchReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        actualPhase: tuple.0,
                        value: tuple.1,
                    }
                }
            }
        }
        impl bisectingMatchReturn {
            fn _tokenize(
                &self,
            ) -> <bisectingMatchCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                (
                    <Match::Phase as alloy_sol_types::SolType>::tokenize(
                        &self.actualPhase,
                    ),
                    <BisectingMatchView as alloy_sol_types::SolType>::tokenize(
                        &self.value,
                    ),
                )
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for bisectingMatchCall {
            type Parameters<'a> = (Match::IdHash,);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = bisectingMatchReturn;
            type ReturnTuple<'a> = (Match::Phase, BisectingMatchView);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "bisectingMatch(bytes32)";
            const SELECTOR: [u8; 4] = [184u8, 188u8, 62u8, 93u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Match::IdHash as alloy_sol_types::SolType>::tokenize(
                        &self.matchIdHash,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                bisectingMatchReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `bondRecovery()` and selector `0x2cf66e56`.
```solidity
function bondRecovery() external view returns (BondDisposition disposition, address claimer, uint256 payment);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct bondRecoveryCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`bondRecovery()`](bondRecoveryCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct bondRecoveryReturn {
        #[allow(missing_docs)]
        pub disposition: <BondDisposition as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub claimer: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub payment: alloy::sol_types::private::primitives::aliases::U256,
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
            impl ::core::convert::From<bondRecoveryCall> for UnderlyingRustTuple<'_> {
                fn from(value: bondRecoveryCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for bondRecoveryCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                BondDisposition,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Uint<256>,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <BondDisposition as alloy::sol_types::SolType>::RustType,
                alloy::sol_types::private::Address,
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
            impl ::core::convert::From<bondRecoveryReturn> for UnderlyingRustTuple<'_> {
                fn from(value: bondRecoveryReturn) -> Self {
                    (value.disposition, value.claimer, value.payment)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for bondRecoveryReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        disposition: tuple.0,
                        claimer: tuple.1,
                        payment: tuple.2,
                    }
                }
            }
        }
        impl bondRecoveryReturn {
            fn _tokenize(
                &self,
            ) -> <bondRecoveryCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                (
                    <BondDisposition as alloy_sol_types::SolType>::tokenize(
                        &self.disposition,
                    ),
                    <alloy::sol_types::sol_data::Address as alloy_sol_types::SolType>::tokenize(
                        &self.claimer,
                    ),
                    <alloy::sol_types::sol_data::Uint<
                        256,
                    > as alloy_sol_types::SolType>::tokenize(&self.payment),
                )
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for bondRecoveryCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = bondRecoveryReturn;
            type ReturnTuple<'a> = (
                BondDisposition,
                alloy::sol_types::sol_data::Address,
                alloy::sol_types::sol_data::Uint<256>,
            );
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "bondRecovery()";
            const SELECTOR: [u8; 4] = [44u8, 246u8, 110u8, 86u8];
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
                bondRecoveryReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `bondValue()` and selector `0xd2d5862c`.
```solidity
function bondValue() external view returns (uint256);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct bondValueCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`bondValue()`](bondValueCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct bondValueReturn {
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
            impl ::core::convert::From<bondValueCall> for UnderlyingRustTuple<'_> {
                fn from(value: bondValueCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for bondValueCall {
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
            impl ::core::convert::From<bondValueReturn> for UnderlyingRustTuple<'_> {
                fn from(value: bondValueReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for bondValueReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for bondValueCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::primitives::aliases::U256;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "bondValue()";
            const SELECTOR: [u8; 4] = [210u8, 213u8, 134u8, 44u8];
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
                        let r: bondValueReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: bondValueReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `classifyMatchTimeout((bytes32,bytes32))` and selector `0xdcead735`.
```solidity
function classifyMatchTimeout(Match.Id memory matchId) external view returns (Match.Phase actualPhase, MatchTimeoutOutcome outcome, Time.Duration deferredCharge);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct classifyMatchTimeoutCall {
        #[allow(missing_docs)]
        pub matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`classifyMatchTimeout((bytes32,bytes32))`](classifyMatchTimeoutCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct classifyMatchTimeoutReturn {
        #[allow(missing_docs)]
        pub actualPhase: <Match::Phase as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub outcome: <MatchTimeoutOutcome as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub deferredCharge: <Time::Duration as alloy::sol_types::SolType>::RustType,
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
            type UnderlyingSolTuple<'a> = (Match::Id,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::Id as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<classifyMatchTimeoutCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: classifyMatchTimeoutCall) -> Self {
                    (value.matchId,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for classifyMatchTimeoutCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { matchId: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (
                Match::Phase,
                MatchTimeoutOutcome,
                Time::Duration,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::Phase as alloy::sol_types::SolType>::RustType,
                <MatchTimeoutOutcome as alloy::sol_types::SolType>::RustType,
                <Time::Duration as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<classifyMatchTimeoutReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: classifyMatchTimeoutReturn) -> Self {
                    (value.actualPhase, value.outcome, value.deferredCharge)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for classifyMatchTimeoutReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        actualPhase: tuple.0,
                        outcome: tuple.1,
                        deferredCharge: tuple.2,
                    }
                }
            }
        }
        impl classifyMatchTimeoutReturn {
            fn _tokenize(
                &self,
            ) -> <classifyMatchTimeoutCall as alloy_sol_types::SolCall>::ReturnToken<
                '_,
            > {
                (
                    <Match::Phase as alloy_sol_types::SolType>::tokenize(
                        &self.actualPhase,
                    ),
                    <MatchTimeoutOutcome as alloy_sol_types::SolType>::tokenize(
                        &self.outcome,
                    ),
                    <Time::Duration as alloy_sol_types::SolType>::tokenize(
                        &self.deferredCharge,
                    ),
                )
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for classifyMatchTimeoutCall {
            type Parameters<'a> = (Match::Id,);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = classifyMatchTimeoutReturn;
            type ReturnTuple<'a> = (Match::Phase, MatchTimeoutOutcome, Time::Duration);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "classifyMatchTimeout((bytes32,bytes32))";
            const SELECTOR: [u8; 4] = [220u8, 234u8, 215u8, 53u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (<Match::Id as alloy_sol_types::SolType>::tokenize(&self.matchId),)
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                classifyMatchTimeoutReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `commitmentStanding(bytes32)` and selector `0xf3cb94fc`.
```solidity
function commitmentStanding(Tree.Node commitmentRoot) external view returns (CommitmentStandingView memory);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct commitmentStandingCall {
        #[allow(missing_docs)]
        pub commitmentRoot: <Tree::Node as alloy::sol_types::SolType>::RustType,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`commitmentStanding(bytes32)`](commitmentStandingCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct commitmentStandingReturn {
        #[allow(missing_docs)]
        pub _0: <CommitmentStandingView as alloy::sol_types::SolType>::RustType,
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
            type UnderlyingSolTuple<'a> = (Tree::Node,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Tree::Node as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<commitmentStandingCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: commitmentStandingCall) -> Self {
                    (value.commitmentRoot,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for commitmentStandingCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { commitmentRoot: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (CommitmentStandingView,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <CommitmentStandingView as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<commitmentStandingReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: commitmentStandingReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for commitmentStandingReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for commitmentStandingCall {
            type Parameters<'a> = (Tree::Node,);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = <CommitmentStandingView as alloy::sol_types::SolType>::RustType;
            type ReturnTuple<'a> = (CommitmentStandingView,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "commitmentStanding(bytes32)";
            const SELECTOR: [u8; 4] = [243u8, 203u8, 148u8, 252u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(
                        &self.commitmentRoot,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                (<CommitmentStandingView as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: commitmentStandingReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: commitmentStandingReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `eliminateInnerTournament(address)` and selector `0x26860b49`.
```solidity
function eliminateInnerTournament(address childTournament) external;
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct eliminateInnerTournamentCall {
        #[allow(missing_docs)]
        pub childTournament: alloy::sol_types::private::Address,
    }
    ///Container type for the return parameters of the [`eliminateInnerTournament(address)`](eliminateInnerTournamentCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct eliminateInnerTournamentReturn {}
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
            impl ::core::convert::From<eliminateInnerTournamentCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: eliminateInnerTournamentCall) -> Self {
                    (value.childTournament,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for eliminateInnerTournamentCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { childTournament: tuple.0 }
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
            impl ::core::convert::From<eliminateInnerTournamentReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: eliminateInnerTournamentReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for eliminateInnerTournamentReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl eliminateInnerTournamentReturn {
            fn _tokenize(
                &self,
            ) -> <eliminateInnerTournamentCall as alloy_sol_types::SolCall>::ReturnToken<
                '_,
            > {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for eliminateInnerTournamentCall {
            type Parameters<'a> = (alloy::sol_types::sol_data::Address,);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = eliminateInnerTournamentReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "eliminateInnerTournament(address)";
            const SELECTOR: [u8; 4] = [38u8, 134u8, 11u8, 73u8];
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
                        &self.childTournament,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                eliminateInnerTournamentReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `eliminateMatchByTimeout((bytes32,bytes32))` and selector `0x9a9b4b2b`.
```solidity
function eliminateMatchByTimeout(Match.Id memory matchId) external;
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct eliminateMatchByTimeoutCall {
        #[allow(missing_docs)]
        pub matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
    }
    ///Container type for the return parameters of the [`eliminateMatchByTimeout((bytes32,bytes32))`](eliminateMatchByTimeoutCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct eliminateMatchByTimeoutReturn {}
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
            type UnderlyingSolTuple<'a> = (Match::Id,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::Id as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<eliminateMatchByTimeoutCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: eliminateMatchByTimeoutCall) -> Self {
                    (value.matchId,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for eliminateMatchByTimeoutCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { matchId: tuple.0 }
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
            impl ::core::convert::From<eliminateMatchByTimeoutReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: eliminateMatchByTimeoutReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for eliminateMatchByTimeoutReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl eliminateMatchByTimeoutReturn {
            fn _tokenize(
                &self,
            ) -> <eliminateMatchByTimeoutCall as alloy_sol_types::SolCall>::ReturnToken<
                '_,
            > {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for eliminateMatchByTimeoutCall {
            type Parameters<'a> = (Match::Id,);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = eliminateMatchByTimeoutReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "eliminateMatchByTimeout((bytes32,bytes32))";
            const SELECTOR: [u8; 4] = [154u8, 155u8, 75u8, 43u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (<Match::Id as alloy_sol_types::SolType>::tokenize(&self.matchId),)
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                eliminateMatchByTimeoutReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getCommitmentJoinedCount()` and selector `0x2c243a1e`.
```solidity
function getCommitmentJoinedCount() external view returns (uint256);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getCommitmentJoinedCountCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getCommitmentJoinedCount()`](getCommitmentJoinedCountCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getCommitmentJoinedCountReturn {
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
            impl ::core::convert::From<getCommitmentJoinedCountCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getCommitmentJoinedCountCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getCommitmentJoinedCountCall {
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
            impl ::core::convert::From<getCommitmentJoinedCountReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getCommitmentJoinedCountReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getCommitmentJoinedCountReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getCommitmentJoinedCountCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::primitives::aliases::U256;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getCommitmentJoinedCount()";
            const SELECTOR: [u8; 4] = [44u8, 36u8, 58u8, 30u8];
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
                        let r: getCommitmentJoinedCountReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: getCommitmentJoinedCountReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getLeafMatchSealedCount()` and selector `0x87373745`.
```solidity
function getLeafMatchSealedCount() external view returns (uint256);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getLeafMatchSealedCountCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getLeafMatchSealedCount()`](getLeafMatchSealedCountCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getLeafMatchSealedCountReturn {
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
            impl ::core::convert::From<getLeafMatchSealedCountCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getLeafMatchSealedCountCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getLeafMatchSealedCountCall {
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
            impl ::core::convert::From<getLeafMatchSealedCountReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getLeafMatchSealedCountReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getLeafMatchSealedCountReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getLeafMatchSealedCountCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::primitives::aliases::U256;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getLeafMatchSealedCount()";
            const SELECTOR: [u8; 4] = [135u8, 55u8, 55u8, 69u8];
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
                        let r: getLeafMatchSealedCountReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: getLeafMatchSealedCountReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getMatchAdvancedCount()` and selector `0xf8cb3bd0`.
```solidity
function getMatchAdvancedCount() external view returns (uint256);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getMatchAdvancedCountCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getMatchAdvancedCount()`](getMatchAdvancedCountCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getMatchAdvancedCountReturn {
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
            impl ::core::convert::From<getMatchAdvancedCountCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getMatchAdvancedCountCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getMatchAdvancedCountCall {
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
            impl ::core::convert::From<getMatchAdvancedCountReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getMatchAdvancedCountReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getMatchAdvancedCountReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getMatchAdvancedCountCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::primitives::aliases::U256;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getMatchAdvancedCount()";
            const SELECTOR: [u8; 4] = [248u8, 203u8, 59u8, 208u8];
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
                        let r: getMatchAdvancedCountReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: getMatchAdvancedCountReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getMatchCreatedCount()` and selector `0x8989ced4`.
```solidity
function getMatchCreatedCount() external view returns (uint256);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getMatchCreatedCountCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getMatchCreatedCount()`](getMatchCreatedCountCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getMatchCreatedCountReturn {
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
            impl ::core::convert::From<getMatchCreatedCountCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getMatchCreatedCountCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getMatchCreatedCountCall {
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
            impl ::core::convert::From<getMatchCreatedCountReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getMatchCreatedCountReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getMatchCreatedCountReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getMatchCreatedCountCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::primitives::aliases::U256;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getMatchCreatedCount()";
            const SELECTOR: [u8; 4] = [137u8, 137u8, 206u8, 212u8];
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
                        let r: getMatchCreatedCountReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: getMatchCreatedCountReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getMatchDeletedCount()` and selector `0xd3976945`.
```solidity
function getMatchDeletedCount() external view returns (uint256);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getMatchDeletedCountCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getMatchDeletedCount()`](getMatchDeletedCountCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getMatchDeletedCountReturn {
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
            impl ::core::convert::From<getMatchDeletedCountCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getMatchDeletedCountCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getMatchDeletedCountCall {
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
            impl ::core::convert::From<getMatchDeletedCountReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getMatchDeletedCountReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getMatchDeletedCountReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getMatchDeletedCountCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::primitives::aliases::U256;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getMatchDeletedCount()";
            const SELECTOR: [u8; 4] = [211u8, 151u8, 105u8, 69u8];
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
                        let r: getMatchDeletedCountReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: getMatchDeletedCountReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `getNewInnerTournamentCount()` and selector `0x30beca25`.
```solidity
function getNewInnerTournamentCount() external view returns (uint256);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getNewInnerTournamentCountCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`getNewInnerTournamentCount()`](getNewInnerTournamentCountCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct getNewInnerTournamentCountReturn {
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
            impl ::core::convert::From<getNewInnerTournamentCountCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: getNewInnerTournamentCountCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getNewInnerTournamentCountCall {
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
            impl ::core::convert::From<getNewInnerTournamentCountReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: getNewInnerTournamentCountReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for getNewInnerTournamentCountReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for getNewInnerTournamentCountCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = alloy::sol_types::private::primitives::aliases::U256;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Uint<256>,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "getNewInnerTournamentCount()";
            const SELECTOR: [u8; 4] = [48u8, 190u8, 202u8, 37u8];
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
                        let r: getNewInnerTournamentCountReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: getNewInnerTournamentCountReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `innerResult()` and selector `0x08f0f877`.
```solidity
function innerResult() external view returns (InnerResultView memory);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct innerResultCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`innerResult()`](innerResultCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct innerResultReturn {
        #[allow(missing_docs)]
        pub _0: <InnerResultView as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<innerResultCall> for UnderlyingRustTuple<'_> {
                fn from(value: innerResultCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for innerResultCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (InnerResultView,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <InnerResultView as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<innerResultReturn> for UnderlyingRustTuple<'_> {
                fn from(value: innerResultReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for innerResultReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for innerResultCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = <InnerResultView as alloy::sol_types::SolType>::RustType;
            type ReturnTuple<'a> = (InnerResultView,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "innerResult()";
            const SELECTOR: [u8; 4] = [8u8, 240u8, 248u8, 119u8];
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
                (<InnerResultView as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: innerResultReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: innerResultReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `joinTournament(bytes32,bytes32[],bytes32,bytes32)` and selector `0x1d5bf796`.
```solidity
function joinTournament(Machine.Hash finalState, bytes32[] memory proof, Tree.Node leftNode, Tree.Node rightNode) external payable;
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct joinTournamentCall {
        #[allow(missing_docs)]
        pub finalState: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub proof: alloy::sol_types::private::Vec<
            alloy::sol_types::private::FixedBytes<32>,
        >,
        #[allow(missing_docs)]
        pub leftNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub rightNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
    }
    ///Container type for the return parameters of the [`joinTournament(bytes32,bytes32[],bytes32,bytes32)`](joinTournamentCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct joinTournamentReturn {}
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
                Machine::Hash,
                alloy::sol_types::sol_data::Array<
                    alloy::sol_types::sol_data::FixedBytes<32>,
                >,
                Tree::Node,
                Tree::Node,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Machine::Hash as alloy::sol_types::SolType>::RustType,
                alloy::sol_types::private::Vec<
                    alloy::sol_types::private::FixedBytes<32>,
                >,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<joinTournamentCall> for UnderlyingRustTuple<'_> {
                fn from(value: joinTournamentCall) -> Self {
                    (value.finalState, value.proof, value.leftNode, value.rightNode)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for joinTournamentCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        finalState: tuple.0,
                        proof: tuple.1,
                        leftNode: tuple.2,
                        rightNode: tuple.3,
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
            impl ::core::convert::From<joinTournamentReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: joinTournamentReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for joinTournamentReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl joinTournamentReturn {
            fn _tokenize(
                &self,
            ) -> <joinTournamentCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for joinTournamentCall {
            type Parameters<'a> = (
                Machine::Hash,
                alloy::sol_types::sol_data::Array<
                    alloy::sol_types::sol_data::FixedBytes<32>,
                >,
                Tree::Node,
                Tree::Node,
            );
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = joinTournamentReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "joinTournament(bytes32,bytes32[],bytes32,bytes32)";
            const SELECTOR: [u8; 4] = [29u8, 91u8, 247u8, 150u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.finalState,
                    ),
                    <alloy::sol_types::sol_data::Array<
                        alloy::sol_types::sol_data::FixedBytes<32>,
                    > as alloy_sol_types::SolType>::tokenize(&self.proof),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.leftNode),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.rightNode),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                joinTournamentReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `readyToSealMatch(bytes32)` and selector `0x62d0d040`.
```solidity
function readyToSealMatch(Match.IdHash matchIdHash) external view returns (Match.Phase actualPhase, ReadyToSealMatchView memory value);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct readyToSealMatchCall {
        #[allow(missing_docs)]
        pub matchIdHash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`readyToSealMatch(bytes32)`](readyToSealMatchCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct readyToSealMatchReturn {
        #[allow(missing_docs)]
        pub actualPhase: <Match::Phase as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub value: <ReadyToSealMatchView as alloy::sol_types::SolType>::RustType,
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
            type UnderlyingSolTuple<'a> = (Match::IdHash,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::IdHash as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<readyToSealMatchCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: readyToSealMatchCall) -> Self {
                    (value.matchIdHash,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for readyToSealMatchCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { matchIdHash: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (Match::Phase, ReadyToSealMatchView);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::Phase as alloy::sol_types::SolType>::RustType,
                <ReadyToSealMatchView as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<readyToSealMatchReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: readyToSealMatchReturn) -> Self {
                    (value.actualPhase, value.value)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for readyToSealMatchReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        actualPhase: tuple.0,
                        value: tuple.1,
                    }
                }
            }
        }
        impl readyToSealMatchReturn {
            fn _tokenize(
                &self,
            ) -> <readyToSealMatchCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                (
                    <Match::Phase as alloy_sol_types::SolType>::tokenize(
                        &self.actualPhase,
                    ),
                    <ReadyToSealMatchView as alloy_sol_types::SolType>::tokenize(
                        &self.value,
                    ),
                )
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for readyToSealMatchCall {
            type Parameters<'a> = (Match::IdHash,);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = readyToSealMatchReturn;
            type ReturnTuple<'a> = (Match::Phase, ReadyToSealMatchView);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "readyToSealMatch(bytes32)";
            const SELECTOR: [u8; 4] = [98u8, 208u8, 208u8, 64u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Match::IdHash as alloy_sol_types::SolType>::tokenize(
                        &self.matchIdHash,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                readyToSealMatchReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `sealInnerMatchAndCreateInnerTournament((bytes32,bytes32),bytes32,bytes32,bytes32,bytes32[])` and selector `0x3f36e2fe`.
```solidity
function sealInnerMatchAndCreateInnerTournament(Match.Id memory matchId, Tree.Node leftLeaf, Tree.Node rightLeaf, Machine.Hash agreeHash, bytes32[] memory agreeHashProof) external;
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct sealInnerMatchAndCreateInnerTournamentCall {
        #[allow(missing_docs)]
        pub matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub leftLeaf: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub rightLeaf: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub agreeHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub agreeHashProof: alloy::sol_types::private::Vec<
            alloy::sol_types::private::FixedBytes<32>,
        >,
    }
    ///Container type for the return parameters of the [`sealInnerMatchAndCreateInnerTournament((bytes32,bytes32),bytes32,bytes32,bytes32,bytes32[])`](sealInnerMatchAndCreateInnerTournamentCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct sealInnerMatchAndCreateInnerTournamentReturn {}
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
                Match::Id,
                Tree::Node,
                Tree::Node,
                Machine::Hash,
                alloy::sol_types::sol_data::Array<
                    alloy::sol_types::sol_data::FixedBytes<32>,
                >,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::Id as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
                <Machine::Hash as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<sealInnerMatchAndCreateInnerTournamentCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: sealInnerMatchAndCreateInnerTournamentCall) -> Self {
                    (
                        value.matchId,
                        value.leftLeaf,
                        value.rightLeaf,
                        value.agreeHash,
                        value.agreeHashProof,
                    )
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for sealInnerMatchAndCreateInnerTournamentCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        matchId: tuple.0,
                        leftLeaf: tuple.1,
                        rightLeaf: tuple.2,
                        agreeHash: tuple.3,
                        agreeHashProof: tuple.4,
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
            impl ::core::convert::From<sealInnerMatchAndCreateInnerTournamentReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: sealInnerMatchAndCreateInnerTournamentReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for sealInnerMatchAndCreateInnerTournamentReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl sealInnerMatchAndCreateInnerTournamentReturn {
            fn _tokenize(
                &self,
            ) -> <sealInnerMatchAndCreateInnerTournamentCall as alloy_sol_types::SolCall>::ReturnToken<
                '_,
            > {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for sealInnerMatchAndCreateInnerTournamentCall {
            type Parameters<'a> = (
                Match::Id,
                Tree::Node,
                Tree::Node,
                Machine::Hash,
                alloy::sol_types::sol_data::Array<
                    alloy::sol_types::sol_data::FixedBytes<32>,
                >,
            );
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = sealInnerMatchAndCreateInnerTournamentReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "sealInnerMatchAndCreateInnerTournament((bytes32,bytes32),bytes32,bytes32,bytes32,bytes32[])";
            const SELECTOR: [u8; 4] = [63u8, 54u8, 226u8, 254u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Match::Id as alloy_sol_types::SolType>::tokenize(&self.matchId),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.leftLeaf),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.rightLeaf),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.agreeHash,
                    ),
                    <alloy::sol_types::sol_data::Array<
                        alloy::sol_types::sol_data::FixedBytes<32>,
                    > as alloy_sol_types::SolType>::tokenize(&self.agreeHashProof),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                sealInnerMatchAndCreateInnerTournamentReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `sealLeafMatch((bytes32,bytes32),bytes32,bytes32,bytes32,bytes32[])` and selector `0x5017746a`.
```solidity
function sealLeafMatch(Match.Id memory matchId, Tree.Node leftLeaf, Tree.Node rightLeaf, Machine.Hash agreeHash, bytes32[] memory agreeHashProof) external;
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct sealLeafMatchCall {
        #[allow(missing_docs)]
        pub matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub leftLeaf: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub rightLeaf: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub agreeHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub agreeHashProof: alloy::sol_types::private::Vec<
            alloy::sol_types::private::FixedBytes<32>,
        >,
    }
    ///Container type for the return parameters of the [`sealLeafMatch((bytes32,bytes32),bytes32,bytes32,bytes32,bytes32[])`](sealLeafMatchCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct sealLeafMatchReturn {}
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
                Match::Id,
                Tree::Node,
                Tree::Node,
                Machine::Hash,
                alloy::sol_types::sol_data::Array<
                    alloy::sol_types::sol_data::FixedBytes<32>,
                >,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::Id as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
                <Machine::Hash as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<sealLeafMatchCall> for UnderlyingRustTuple<'_> {
                fn from(value: sealLeafMatchCall) -> Self {
                    (
                        value.matchId,
                        value.leftLeaf,
                        value.rightLeaf,
                        value.agreeHash,
                        value.agreeHashProof,
                    )
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for sealLeafMatchCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        matchId: tuple.0,
                        leftLeaf: tuple.1,
                        rightLeaf: tuple.2,
                        agreeHash: tuple.3,
                        agreeHashProof: tuple.4,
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
            impl ::core::convert::From<sealLeafMatchReturn> for UnderlyingRustTuple<'_> {
                fn from(value: sealLeafMatchReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for sealLeafMatchReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl sealLeafMatchReturn {
            fn _tokenize(
                &self,
            ) -> <sealLeafMatchCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for sealLeafMatchCall {
            type Parameters<'a> = (
                Match::Id,
                Tree::Node,
                Tree::Node,
                Machine::Hash,
                alloy::sol_types::sol_data::Array<
                    alloy::sol_types::sol_data::FixedBytes<32>,
                >,
            );
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = sealLeafMatchReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "sealLeafMatch((bytes32,bytes32),bytes32,bytes32,bytes32,bytes32[])";
            const SELECTOR: [u8; 4] = [80u8, 23u8, 116u8, 106u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Match::Id as alloy_sol_types::SolType>::tokenize(&self.matchId),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.leftLeaf),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.rightLeaf),
                    <Machine::Hash as alloy_sol_types::SolType>::tokenize(
                        &self.agreeHash,
                    ),
                    <alloy::sol_types::sol_data::Array<
                        alloy::sol_types::sol_data::FixedBytes<32>,
                    > as alloy_sol_types::SolType>::tokenize(&self.agreeHashProof),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                sealLeafMatchReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `sealedMatch(bytes32)` and selector `0x6e42fc59`.
```solidity
function sealedMatch(Match.IdHash matchIdHash) external view returns (Match.Phase actualPhase, SealedMatchView memory value);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct sealedMatchCall {
        #[allow(missing_docs)]
        pub matchIdHash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
    }
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`sealedMatch(bytes32)`](sealedMatchCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct sealedMatchReturn {
        #[allow(missing_docs)]
        pub actualPhase: <Match::Phase as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub value: <SealedMatchView as alloy::sol_types::SolType>::RustType,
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
            type UnderlyingSolTuple<'a> = (Match::IdHash,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::IdHash as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<sealedMatchCall> for UnderlyingRustTuple<'_> {
                fn from(value: sealedMatchCall) -> Self {
                    (value.matchIdHash,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for sealedMatchCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { matchIdHash: tuple.0 }
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (Match::Phase, SealedMatchView);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::Phase as alloy::sol_types::SolType>::RustType,
                <SealedMatchView as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<sealedMatchReturn> for UnderlyingRustTuple<'_> {
                fn from(value: sealedMatchReturn) -> Self {
                    (value.actualPhase, value.value)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for sealedMatchReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        actualPhase: tuple.0,
                        value: tuple.1,
                    }
                }
            }
        }
        impl sealedMatchReturn {
            fn _tokenize(
                &self,
            ) -> <sealedMatchCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                (
                    <Match::Phase as alloy_sol_types::SolType>::tokenize(
                        &self.actualPhase,
                    ),
                    <SealedMatchView as alloy_sol_types::SolType>::tokenize(&self.value),
                )
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for sealedMatchCall {
            type Parameters<'a> = (Match::IdHash,);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = sealedMatchReturn;
            type ReturnTuple<'a> = (Match::Phase, SealedMatchView);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "sealedMatch(bytes32)";
            const SELECTOR: [u8; 4] = [110u8, 66u8, 252u8, 89u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Match::IdHash as alloy_sol_types::SolType>::tokenize(
                        &self.matchIdHash,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                sealedMatchReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `tournamentDescriptor()` and selector `0x21719b1e`.
```solidity
function tournamentDescriptor() external view returns (TournamentDescriptor memory);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct tournamentDescriptorCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`tournamentDescriptor()`](tournamentDescriptorCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct tournamentDescriptorReturn {
        #[allow(missing_docs)]
        pub _0: <TournamentDescriptor as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<tournamentDescriptorCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: tournamentDescriptorCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for tournamentDescriptorCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (TournamentDescriptor,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <TournamentDescriptor as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<tournamentDescriptorReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: tournamentDescriptorReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for tournamentDescriptorReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for tournamentDescriptorCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = <TournamentDescriptor as alloy::sol_types::SolType>::RustType;
            type ReturnTuple<'a> = (TournamentDescriptor,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "tournamentDescriptor()";
            const SELECTOR: [u8; 4] = [33u8, 113u8, 155u8, 30u8];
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
                (<TournamentDescriptor as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: tournamentDescriptorReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: tournamentDescriptorReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `tournamentStanding()` and selector `0x0589deec`.
```solidity
function tournamentStanding() external view returns (TournamentStandingView memory);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct tournamentStandingCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`tournamentStanding()`](tournamentStandingCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct tournamentStandingReturn {
        #[allow(missing_docs)]
        pub _0: <TournamentStandingView as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<tournamentStandingCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: tournamentStandingCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for tournamentStandingCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
                }
            }
        }
        {
            #[doc(hidden)]
            #[allow(dead_code)]
            type UnderlyingSolTuple<'a> = (TournamentStandingView,);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <TournamentStandingView as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<tournamentStandingReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: tournamentStandingReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for tournamentStandingReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for tournamentStandingCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = <TournamentStandingView as alloy::sol_types::SolType>::RustType;
            type ReturnTuple<'a> = (TournamentStandingView,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "tournamentStanding()";
            const SELECTOR: [u8; 4] = [5u8, 137u8, 222u8, 236u8];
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
                (<TournamentStandingView as alloy_sol_types::SolType>::tokenize(ret),)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(|r| {
                        let r: tournamentStandingReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: tournamentStandingReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `tryRecoveringBond()` and selector `0x33807cbc`.
```solidity
function tryRecoveringBond() external returns (bool);
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct tryRecoveringBondCall;
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    ///Container type for the return parameters of the [`tryRecoveringBond()`](tryRecoveringBondCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct tryRecoveringBondReturn {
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
            impl ::core::convert::From<tryRecoveringBondCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: tryRecoveringBondCall) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for tryRecoveringBondCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self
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
            impl ::core::convert::From<tryRecoveringBondReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: tryRecoveringBondReturn) -> Self {
                    (value._0,)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for tryRecoveringBondReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self { _0: tuple.0 }
                }
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for tryRecoveringBondCall {
            type Parameters<'a> = ();
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = bool;
            type ReturnTuple<'a> = (alloy::sol_types::sol_data::Bool,);
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "tryRecoveringBond()";
            const SELECTOR: [u8; 4] = [51u8, 128u8, 124u8, 188u8];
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
                        let r: tryRecoveringBondReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(|r| {
                        let r: tryRecoveringBondReturn = r.into();
                        r._0
                    })
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `winInnerTournament(address,bytes32,bytes32)` and selector `0x4a95153e`.
```solidity
function winInnerTournament(address childTournament, Tree.Node leftNode, Tree.Node rightNode) external;
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct winInnerTournamentCall {
        #[allow(missing_docs)]
        pub childTournament: alloy::sol_types::private::Address,
        #[allow(missing_docs)]
        pub leftNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub rightNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
    }
    ///Container type for the return parameters of the [`winInnerTournament(address,bytes32,bytes32)`](winInnerTournamentCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct winInnerTournamentReturn {}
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
                Tree::Node,
                Tree::Node,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                alloy::sol_types::private::Address,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<winInnerTournamentCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: winInnerTournamentCall) -> Self {
                    (value.childTournament, value.leftNode, value.rightNode)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for winInnerTournamentCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        childTournament: tuple.0,
                        leftNode: tuple.1,
                        rightNode: tuple.2,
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
            impl ::core::convert::From<winInnerTournamentReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: winInnerTournamentReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for winInnerTournamentReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl winInnerTournamentReturn {
            fn _tokenize(
                &self,
            ) -> <winInnerTournamentCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for winInnerTournamentCall {
            type Parameters<'a> = (
                alloy::sol_types::sol_data::Address,
                Tree::Node,
                Tree::Node,
            );
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = winInnerTournamentReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "winInnerTournament(address,bytes32,bytes32)";
            const SELECTOR: [u8; 4] = [74u8, 149u8, 21u8, 62u8];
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
                        &self.childTournament,
                    ),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.leftNode),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.rightNode),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                winInnerTournamentReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `winLeafMatch((bytes32,bytes32),bytes32,bytes32,bytes)` and selector `0x6041ddd5`.
```solidity
function winLeafMatch(Match.Id memory matchId, Tree.Node leftNode, Tree.Node rightNode, bytes memory proofs) external;
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct winLeafMatchCall {
        #[allow(missing_docs)]
        pub matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub leftNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub rightNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub proofs: alloy::sol_types::private::Bytes,
    }
    ///Container type for the return parameters of the [`winLeafMatch((bytes32,bytes32),bytes32,bytes32,bytes)`](winLeafMatchCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct winLeafMatchReturn {}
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
                Match::Id,
                Tree::Node,
                Tree::Node,
                alloy::sol_types::sol_data::Bytes,
            );
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::Id as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<winLeafMatchCall> for UnderlyingRustTuple<'_> {
                fn from(value: winLeafMatchCall) -> Self {
                    (value.matchId, value.leftNode, value.rightNode, value.proofs)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for winLeafMatchCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        matchId: tuple.0,
                        leftNode: tuple.1,
                        rightNode: tuple.2,
                        proofs: tuple.3,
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
            impl ::core::convert::From<winLeafMatchReturn> for UnderlyingRustTuple<'_> {
                fn from(value: winLeafMatchReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>> for winLeafMatchReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl winLeafMatchReturn {
            fn _tokenize(
                &self,
            ) -> <winLeafMatchCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for winLeafMatchCall {
            type Parameters<'a> = (
                Match::Id,
                Tree::Node,
                Tree::Node,
                alloy::sol_types::sol_data::Bytes,
            );
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = winLeafMatchReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "winLeafMatch((bytes32,bytes32),bytes32,bytes32,bytes)";
            const SELECTOR: [u8; 4] = [96u8, 65u8, 221u8, 213u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Match::Id as alloy_sol_types::SolType>::tokenize(&self.matchId),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.leftNode),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.rightNode),
                    <alloy::sol_types::sol_data::Bytes as alloy_sol_types::SolType>::tokenize(
                        &self.proofs,
                    ),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                winLeafMatchReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Default, Debug, PartialEq, Eq, Hash)]
    /**Function with signature `winMatchByTimeout((bytes32,bytes32),bytes32,bytes32)` and selector `0xff78e0ee`.
```solidity
function winMatchByTimeout(Match.Id memory matchId, Tree.Node leftNode, Tree.Node rightNode) external;
```*/
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct winMatchByTimeoutCall {
        #[allow(missing_docs)]
        pub matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub leftNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
        #[allow(missing_docs)]
        pub rightNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
    }
    ///Container type for the return parameters of the [`winMatchByTimeout((bytes32,bytes32),bytes32,bytes32)`](winMatchByTimeoutCall) function.
    #[allow(non_camel_case_types, non_snake_case, clippy::pub_underscore_fields)]
    #[derive(Clone)]
    pub struct winMatchByTimeoutReturn {}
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
            type UnderlyingSolTuple<'a> = (Match::Id, Tree::Node, Tree::Node);
            #[doc(hidden)]
            type UnderlyingRustTuple<'a> = (
                <Match::Id as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
                <Tree::Node as alloy::sol_types::SolType>::RustType,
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
            impl ::core::convert::From<winMatchByTimeoutCall>
            for UnderlyingRustTuple<'_> {
                fn from(value: winMatchByTimeoutCall) -> Self {
                    (value.matchId, value.leftNode, value.rightNode)
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for winMatchByTimeoutCall {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {
                        matchId: tuple.0,
                        leftNode: tuple.1,
                        rightNode: tuple.2,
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
            impl ::core::convert::From<winMatchByTimeoutReturn>
            for UnderlyingRustTuple<'_> {
                fn from(value: winMatchByTimeoutReturn) -> Self {
                    ()
                }
            }
            #[automatically_derived]
            #[doc(hidden)]
            impl ::core::convert::From<UnderlyingRustTuple<'_>>
            for winMatchByTimeoutReturn {
                fn from(tuple: UnderlyingRustTuple<'_>) -> Self {
                    Self {}
                }
            }
        }
        impl winMatchByTimeoutReturn {
            fn _tokenize(
                &self,
            ) -> <winMatchByTimeoutCall as alloy_sol_types::SolCall>::ReturnToken<'_> {
                ()
            }
        }
        #[automatically_derived]
        impl alloy_sol_types::SolCall for winMatchByTimeoutCall {
            type Parameters<'a> = (Match::Id, Tree::Node, Tree::Node);
            type Token<'a> = <Self::Parameters<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            type Return = winMatchByTimeoutReturn;
            type ReturnTuple<'a> = ();
            type ReturnToken<'a> = <Self::ReturnTuple<
                'a,
            > as alloy_sol_types::SolType>::Token<'a>;
            const SIGNATURE: &'static str = "winMatchByTimeout((bytes32,bytes32),bytes32,bytes32)";
            const SELECTOR: [u8; 4] = [255u8, 120u8, 224u8, 238u8];
            #[inline]
            fn new<'a>(
                tuple: <Self::Parameters<'a> as alloy_sol_types::SolType>::RustType,
            ) -> Self {
                tuple.into()
            }
            #[inline]
            fn tokenize(&self) -> Self::Token<'_> {
                (
                    <Match::Id as alloy_sol_types::SolType>::tokenize(&self.matchId),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.leftNode),
                    <Tree::Node as alloy_sol_types::SolType>::tokenize(&self.rightNode),
                )
            }
            #[inline]
            fn tokenize_returns(ret: &Self::Return) -> Self::ReturnToken<'_> {
                winMatchByTimeoutReturn::_tokenize(ret)
            }
            #[inline]
            fn abi_decode_returns(data: &[u8]) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence(data)
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_with_config(
                data: &[u8],
                config: alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<Self::Return> {
                <Self::ReturnTuple<
                    '_,
                > as alloy_sol_types::SolType>::abi_decode_sequence_with_config(
                        data,
                        config,
                    )
                    .map(Into::into)
            }
            #[inline]
            fn abi_decode_returns_validate(
                data: &[u8],
            ) -> alloy_sol_types::Result<Self::Return> {
                Self::abi_decode_returns_with_config(
                    data,
                    alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
                )
            }
        }
    };
    ///Container for all the [`ITournament`](self) function calls.
    #[derive(Clone)]
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub enum ITournamentCalls {
        #[allow(missing_docs)]
        advanceMatch(advanceMatchCall),
        #[allow(missing_docs)]
        bisectingMatch(bisectingMatchCall),
        #[allow(missing_docs)]
        bondRecovery(bondRecoveryCall),
        #[allow(missing_docs)]
        bondValue(bondValueCall),
        #[allow(missing_docs)]
        classifyMatchTimeout(classifyMatchTimeoutCall),
        #[allow(missing_docs)]
        commitmentStanding(commitmentStandingCall),
        #[allow(missing_docs)]
        eliminateInnerTournament(eliminateInnerTournamentCall),
        #[allow(missing_docs)]
        eliminateMatchByTimeout(eliminateMatchByTimeoutCall),
        #[allow(missing_docs)]
        getCommitmentJoinedCount(getCommitmentJoinedCountCall),
        #[allow(missing_docs)]
        getLeafMatchSealedCount(getLeafMatchSealedCountCall),
        #[allow(missing_docs)]
        getMatchAdvancedCount(getMatchAdvancedCountCall),
        #[allow(missing_docs)]
        getMatchCreatedCount(getMatchCreatedCountCall),
        #[allow(missing_docs)]
        getMatchDeletedCount(getMatchDeletedCountCall),
        #[allow(missing_docs)]
        getNewInnerTournamentCount(getNewInnerTournamentCountCall),
        #[allow(missing_docs)]
        innerResult(innerResultCall),
        #[allow(missing_docs)]
        joinTournament(joinTournamentCall),
        #[allow(missing_docs)]
        readyToSealMatch(readyToSealMatchCall),
        #[allow(missing_docs)]
        sealInnerMatchAndCreateInnerTournament(
            sealInnerMatchAndCreateInnerTournamentCall,
        ),
        #[allow(missing_docs)]
        sealLeafMatch(sealLeafMatchCall),
        #[allow(missing_docs)]
        sealedMatch(sealedMatchCall),
        #[allow(missing_docs)]
        tournamentDescriptor(tournamentDescriptorCall),
        #[allow(missing_docs)]
        tournamentStanding(tournamentStandingCall),
        #[allow(missing_docs)]
        tryRecoveringBond(tryRecoveringBondCall),
        #[allow(missing_docs)]
        winInnerTournament(winInnerTournamentCall),
        #[allow(missing_docs)]
        winLeafMatch(winLeafMatchCall),
        #[allow(missing_docs)]
        winMatchByTimeout(winMatchByTimeoutCall),
    }
    impl ITournamentCalls {
        /// All the selectors of this enum.
        ///
        /// Note that the selectors might not be in the same order as the variants.
        /// No guarantees are made about the order of the selectors.
        ///
        /// Prefer using `SolInterface` methods instead.
        pub const SELECTORS: &'static [[u8; 4usize]] = &[
            [5u8, 137u8, 222u8, 236u8],
            [8u8, 240u8, 248u8, 119u8],
            [29u8, 91u8, 247u8, 150u8],
            [33u8, 113u8, 155u8, 30u8],
            [38u8, 134u8, 11u8, 73u8],
            [44u8, 36u8, 58u8, 30u8],
            [44u8, 246u8, 110u8, 86u8],
            [48u8, 190u8, 202u8, 37u8],
            [51u8, 128u8, 124u8, 188u8],
            [63u8, 54u8, 226u8, 254u8],
            [74u8, 149u8, 21u8, 62u8],
            [80u8, 23u8, 116u8, 106u8],
            [96u8, 65u8, 221u8, 213u8],
            [98u8, 208u8, 208u8, 64u8],
            [110u8, 66u8, 252u8, 89u8],
            [135u8, 55u8, 55u8, 69u8],
            [137u8, 137u8, 206u8, 212u8],
            [154u8, 155u8, 75u8, 43u8],
            [184u8, 188u8, 62u8, 93u8],
            [210u8, 213u8, 134u8, 44u8],
            [211u8, 151u8, 105u8, 69u8],
            [220u8, 234u8, 215u8, 53u8],
            [243u8, 203u8, 148u8, 252u8],
            [248u8, 203u8, 59u8, 208u8],
            [252u8, 200u8, 83u8, 145u8],
            [255u8, 120u8, 224u8, 238u8],
        ];
        /// The names of the variants in the same order as `SELECTORS`.
        pub const VARIANT_NAMES: &'static [&'static str] = &[
            ::core::stringify!(tournamentStanding),
            ::core::stringify!(innerResult),
            ::core::stringify!(joinTournament),
            ::core::stringify!(tournamentDescriptor),
            ::core::stringify!(eliminateInnerTournament),
            ::core::stringify!(getCommitmentJoinedCount),
            ::core::stringify!(bondRecovery),
            ::core::stringify!(getNewInnerTournamentCount),
            ::core::stringify!(tryRecoveringBond),
            ::core::stringify!(sealInnerMatchAndCreateInnerTournament),
            ::core::stringify!(winInnerTournament),
            ::core::stringify!(sealLeafMatch),
            ::core::stringify!(winLeafMatch),
            ::core::stringify!(readyToSealMatch),
            ::core::stringify!(sealedMatch),
            ::core::stringify!(getLeafMatchSealedCount),
            ::core::stringify!(getMatchCreatedCount),
            ::core::stringify!(eliminateMatchByTimeout),
            ::core::stringify!(bisectingMatch),
            ::core::stringify!(bondValue),
            ::core::stringify!(getMatchDeletedCount),
            ::core::stringify!(classifyMatchTimeout),
            ::core::stringify!(commitmentStanding),
            ::core::stringify!(getMatchAdvancedCount),
            ::core::stringify!(advanceMatch),
            ::core::stringify!(winMatchByTimeout),
        ];
        /// The signatures in the same order as `SELECTORS`.
        pub const SIGNATURES: &'static [&'static str] = &[
            <tournamentStandingCall as alloy_sol_types::SolCall>::SIGNATURE,
            <innerResultCall as alloy_sol_types::SolCall>::SIGNATURE,
            <joinTournamentCall as alloy_sol_types::SolCall>::SIGNATURE,
            <tournamentDescriptorCall as alloy_sol_types::SolCall>::SIGNATURE,
            <eliminateInnerTournamentCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getCommitmentJoinedCountCall as alloy_sol_types::SolCall>::SIGNATURE,
            <bondRecoveryCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getNewInnerTournamentCountCall as alloy_sol_types::SolCall>::SIGNATURE,
            <tryRecoveringBondCall as alloy_sol_types::SolCall>::SIGNATURE,
            <sealInnerMatchAndCreateInnerTournamentCall as alloy_sol_types::SolCall>::SIGNATURE,
            <winInnerTournamentCall as alloy_sol_types::SolCall>::SIGNATURE,
            <sealLeafMatchCall as alloy_sol_types::SolCall>::SIGNATURE,
            <winLeafMatchCall as alloy_sol_types::SolCall>::SIGNATURE,
            <readyToSealMatchCall as alloy_sol_types::SolCall>::SIGNATURE,
            <sealedMatchCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getLeafMatchSealedCountCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getMatchCreatedCountCall as alloy_sol_types::SolCall>::SIGNATURE,
            <eliminateMatchByTimeoutCall as alloy_sol_types::SolCall>::SIGNATURE,
            <bisectingMatchCall as alloy_sol_types::SolCall>::SIGNATURE,
            <bondValueCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getMatchDeletedCountCall as alloy_sol_types::SolCall>::SIGNATURE,
            <classifyMatchTimeoutCall as alloy_sol_types::SolCall>::SIGNATURE,
            <commitmentStandingCall as alloy_sol_types::SolCall>::SIGNATURE,
            <getMatchAdvancedCountCall as alloy_sol_types::SolCall>::SIGNATURE,
            <advanceMatchCall as alloy_sol_types::SolCall>::SIGNATURE,
            <winMatchByTimeoutCall as alloy_sol_types::SolCall>::SIGNATURE,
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
    impl alloy_sol_types::SolInterface for ITournamentCalls {
        const NAME: &'static str = "ITournamentCalls";
        const MIN_DATA_LENGTH: usize = 0usize;
        const COUNT: usize = 26usize;
        #[inline]
        fn selector(&self) -> [u8; 4] {
            match self {
                Self::advanceMatch(_) => {
                    <advanceMatchCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::bisectingMatch(_) => {
                    <bisectingMatchCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::bondRecovery(_) => {
                    <bondRecoveryCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::bondValue(_) => {
                    <bondValueCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::classifyMatchTimeout(_) => {
                    <classifyMatchTimeoutCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::commitmentStanding(_) => {
                    <commitmentStandingCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::eliminateInnerTournament(_) => {
                    <eliminateInnerTournamentCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::eliminateMatchByTimeout(_) => {
                    <eliminateMatchByTimeoutCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getCommitmentJoinedCount(_) => {
                    <getCommitmentJoinedCountCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getLeafMatchSealedCount(_) => {
                    <getLeafMatchSealedCountCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getMatchAdvancedCount(_) => {
                    <getMatchAdvancedCountCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getMatchCreatedCount(_) => {
                    <getMatchCreatedCountCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getMatchDeletedCount(_) => {
                    <getMatchDeletedCountCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::getNewInnerTournamentCount(_) => {
                    <getNewInnerTournamentCountCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::innerResult(_) => {
                    <innerResultCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::joinTournament(_) => {
                    <joinTournamentCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::readyToSealMatch(_) => {
                    <readyToSealMatchCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::sealInnerMatchAndCreateInnerTournament(_) => {
                    <sealInnerMatchAndCreateInnerTournamentCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::sealLeafMatch(_) => {
                    <sealLeafMatchCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::sealedMatch(_) => {
                    <sealedMatchCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::tournamentDescriptor(_) => {
                    <tournamentDescriptorCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::tournamentStanding(_) => {
                    <tournamentStandingCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::tryRecoveringBond(_) => {
                    <tryRecoveringBondCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::winInnerTournament(_) => {
                    <winInnerTournamentCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::winLeafMatch(_) => {
                    <winLeafMatchCall as alloy_sol_types::SolCall>::SELECTOR
                }
                Self::winMatchByTimeout(_) => {
                    <winMatchByTimeoutCall as alloy_sol_types::SolCall>::SELECTOR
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
            Self::abi_decode_raw_with_config(
                selector,
                data,
                alloy_sol_types::abi::AbiDecoderConfig::default(),
            )
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw_with_config(
            selector: [u8; 4],
            data: &[u8],
            config: alloy_sol_types::abi::AbiDecoderConfig,
        ) -> alloy_sol_types::Result<Self> {
            static DECODE_SHIMS: &[fn(
                &[u8],
                alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<ITournamentCalls>] = &[
                {
                    fn tournamentStanding(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <tournamentStandingCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::tournamentStanding)
                    }
                    tournamentStanding
                },
                {
                    fn innerResult(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <innerResultCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::innerResult)
                    }
                    innerResult
                },
                {
                    fn joinTournament(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <joinTournamentCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::joinTournament)
                    }
                    joinTournament
                },
                {
                    fn tournamentDescriptor(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <tournamentDescriptorCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::tournamentDescriptor)
                    }
                    tournamentDescriptor
                },
                {
                    fn eliminateInnerTournament(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <eliminateInnerTournamentCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::eliminateInnerTournament)
                    }
                    eliminateInnerTournament
                },
                {
                    fn getCommitmentJoinedCount(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <getCommitmentJoinedCountCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::getCommitmentJoinedCount)
                    }
                    getCommitmentJoinedCount
                },
                {
                    fn bondRecovery(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <bondRecoveryCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::bondRecovery)
                    }
                    bondRecovery
                },
                {
                    fn getNewInnerTournamentCount(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <getNewInnerTournamentCountCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::getNewInnerTournamentCount)
                    }
                    getNewInnerTournamentCount
                },
                {
                    fn tryRecoveringBond(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <tryRecoveringBondCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::tryRecoveringBond)
                    }
                    tryRecoveringBond
                },
                {
                    fn sealInnerMatchAndCreateInnerTournament(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <sealInnerMatchAndCreateInnerTournamentCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(
                                ITournamentCalls::sealInnerMatchAndCreateInnerTournament,
                            )
                    }
                    sealInnerMatchAndCreateInnerTournament
                },
                {
                    fn winInnerTournament(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <winInnerTournamentCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::winInnerTournament)
                    }
                    winInnerTournament
                },
                {
                    fn sealLeafMatch(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <sealLeafMatchCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::sealLeafMatch)
                    }
                    sealLeafMatch
                },
                {
                    fn winLeafMatch(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <winLeafMatchCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::winLeafMatch)
                    }
                    winLeafMatch
                },
                {
                    fn readyToSealMatch(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <readyToSealMatchCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::readyToSealMatch)
                    }
                    readyToSealMatch
                },
                {
                    fn sealedMatch(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <sealedMatchCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::sealedMatch)
                    }
                    sealedMatch
                },
                {
                    fn getLeafMatchSealedCount(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <getLeafMatchSealedCountCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::getLeafMatchSealedCount)
                    }
                    getLeafMatchSealedCount
                },
                {
                    fn getMatchCreatedCount(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <getMatchCreatedCountCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::getMatchCreatedCount)
                    }
                    getMatchCreatedCount
                },
                {
                    fn eliminateMatchByTimeout(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <eliminateMatchByTimeoutCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::eliminateMatchByTimeout)
                    }
                    eliminateMatchByTimeout
                },
                {
                    fn bisectingMatch(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <bisectingMatchCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::bisectingMatch)
                    }
                    bisectingMatch
                },
                {
                    fn bondValue(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <bondValueCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::bondValue)
                    }
                    bondValue
                },
                {
                    fn getMatchDeletedCount(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <getMatchDeletedCountCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::getMatchDeletedCount)
                    }
                    getMatchDeletedCount
                },
                {
                    fn classifyMatchTimeout(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <classifyMatchTimeoutCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::classifyMatchTimeout)
                    }
                    classifyMatchTimeout
                },
                {
                    fn commitmentStanding(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <commitmentStandingCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::commitmentStanding)
                    }
                    commitmentStanding
                },
                {
                    fn getMatchAdvancedCount(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <getMatchAdvancedCountCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::getMatchAdvancedCount)
                    }
                    getMatchAdvancedCount
                },
                {
                    fn advanceMatch(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <advanceMatchCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::advanceMatch)
                    }
                    advanceMatch
                },
                {
                    fn winMatchByTimeout(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentCalls> {
                        <winMatchByTimeoutCall as alloy_sol_types::SolCall>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentCalls::winMatchByTimeout)
                    }
                    winMatchByTimeout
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
            DECODE_SHIMS[idx](data, config)
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw_validate(
            selector: [u8; 4],
            data: &[u8],
        ) -> alloy_sol_types::Result<Self> {
            Self::abi_decode_raw_with_config(
                selector,
                data,
                alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
            )
        }
        #[inline]
        fn abi_encoded_size(&self) -> usize {
            match self {
                Self::advanceMatch(inner) => {
                    <advanceMatchCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::bisectingMatch(inner) => {
                    <bisectingMatchCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::bondRecovery(inner) => {
                    <bondRecoveryCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::bondValue(inner) => {
                    <bondValueCall as alloy_sol_types::SolCall>::abi_encoded_size(inner)
                }
                Self::classifyMatchTimeout(inner) => {
                    <classifyMatchTimeoutCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::commitmentStanding(inner) => {
                    <commitmentStandingCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::eliminateInnerTournament(inner) => {
                    <eliminateInnerTournamentCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::eliminateMatchByTimeout(inner) => {
                    <eliminateMatchByTimeoutCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getCommitmentJoinedCount(inner) => {
                    <getCommitmentJoinedCountCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getLeafMatchSealedCount(inner) => {
                    <getLeafMatchSealedCountCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getMatchAdvancedCount(inner) => {
                    <getMatchAdvancedCountCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getMatchCreatedCount(inner) => {
                    <getMatchCreatedCountCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getMatchDeletedCount(inner) => {
                    <getMatchDeletedCountCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::getNewInnerTournamentCount(inner) => {
                    <getNewInnerTournamentCountCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::innerResult(inner) => {
                    <innerResultCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::joinTournament(inner) => {
                    <joinTournamentCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::readyToSealMatch(inner) => {
                    <readyToSealMatchCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::sealInnerMatchAndCreateInnerTournament(inner) => {
                    <sealInnerMatchAndCreateInnerTournamentCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::sealLeafMatch(inner) => {
                    <sealLeafMatchCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::sealedMatch(inner) => {
                    <sealedMatchCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::tournamentDescriptor(inner) => {
                    <tournamentDescriptorCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::tournamentStanding(inner) => {
                    <tournamentStandingCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::tryRecoveringBond(inner) => {
                    <tryRecoveringBondCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::winInnerTournament(inner) => {
                    <winInnerTournamentCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::winLeafMatch(inner) => {
                    <winLeafMatchCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
                Self::winMatchByTimeout(inner) => {
                    <winMatchByTimeoutCall as alloy_sol_types::SolCall>::abi_encoded_size(
                        inner,
                    )
                }
            }
        }
        #[inline]
        fn abi_encode_raw(&self, out: &mut alloy_sol_types::private::Vec<u8>) {
            match self {
                Self::advanceMatch(inner) => {
                    <advanceMatchCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::bisectingMatch(inner) => {
                    <bisectingMatchCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::bondRecovery(inner) => {
                    <bondRecoveryCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::bondValue(inner) => {
                    <bondValueCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::classifyMatchTimeout(inner) => {
                    <classifyMatchTimeoutCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::commitmentStanding(inner) => {
                    <commitmentStandingCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::eliminateInnerTournament(inner) => {
                    <eliminateInnerTournamentCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::eliminateMatchByTimeout(inner) => {
                    <eliminateMatchByTimeoutCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getCommitmentJoinedCount(inner) => {
                    <getCommitmentJoinedCountCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getLeafMatchSealedCount(inner) => {
                    <getLeafMatchSealedCountCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getMatchAdvancedCount(inner) => {
                    <getMatchAdvancedCountCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getMatchCreatedCount(inner) => {
                    <getMatchCreatedCountCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getMatchDeletedCount(inner) => {
                    <getMatchDeletedCountCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::getNewInnerTournamentCount(inner) => {
                    <getNewInnerTournamentCountCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::innerResult(inner) => {
                    <innerResultCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::joinTournament(inner) => {
                    <joinTournamentCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::readyToSealMatch(inner) => {
                    <readyToSealMatchCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::sealInnerMatchAndCreateInnerTournament(inner) => {
                    <sealInnerMatchAndCreateInnerTournamentCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::sealLeafMatch(inner) => {
                    <sealLeafMatchCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::sealedMatch(inner) => {
                    <sealedMatchCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::tournamentDescriptor(inner) => {
                    <tournamentDescriptorCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::tournamentStanding(inner) => {
                    <tournamentStandingCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::tryRecoveringBond(inner) => {
                    <tryRecoveringBondCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::winInnerTournament(inner) => {
                    <winInnerTournamentCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::winLeafMatch(inner) => {
                    <winLeafMatchCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::winMatchByTimeout(inner) => {
                    <winMatchByTimeoutCall as alloy_sol_types::SolCall>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
            }
        }
    }
    ///Container for all the [`ITournament`](self) custom errors.
    #[derive(Clone)]
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub enum ITournamentErrors {
        #[allow(missing_docs)]
        CannotAdvanceTimedOutClock(CannotAdvanceTimedOutClock),
        #[allow(missing_docs)]
        ChildTournamentCannotBeEliminated(ChildTournamentCannotBeEliminated),
        #[allow(missing_docs)]
        ChildTournamentMustBeEliminated(ChildTournamentMustBeEliminated),
        #[allow(missing_docs)]
        ChildTournamentNotFinished(ChildTournamentNotFinished),
        #[allow(missing_docs)]
        ClockAlreadyInitialized(ClockAlreadyInitialized),
        #[allow(missing_docs)]
        CommitmentProofWrongSize(CommitmentProofWrongSize),
        #[allow(missing_docs)]
        CommitmentStateMismatch(CommitmentStateMismatch),
        #[allow(missing_docs)]
        IncorrectAgreeState(IncorrectAgreeState),
        #[allow(missing_docs)]
        InsufficientBond(InsufficientBond),
        #[allow(missing_docs)]
        InvalidChildrenNodes(InvalidChildrenNodes),
        #[allow(missing_docs)]
        InvalidContestedFinalState(InvalidContestedFinalState),
        #[allow(missing_docs)]
        MatchCannotBeAdvanced(MatchCannotBeAdvanced),
        #[allow(missing_docs)]
        MatchCannotBeEliminatedByTimeout(MatchCannotBeEliminatedByTimeout),
        #[allow(missing_docs)]
        MatchCannotBeSealed(MatchCannotBeSealed),
        #[allow(missing_docs)]
        MatchCannotBeWonByTimeout(MatchCannotBeWonByTimeout),
        #[allow(missing_docs)]
        MatchDoesNotExist(MatchDoesNotExist),
        #[allow(missing_docs)]
        MatchIsNotSealed(MatchIsNotSealed),
        #[allow(missing_docs)]
        NoWinner(NoWinner),
        #[allow(missing_docs)]
        ReentrancyDetected(ReentrancyDetected),
        #[allow(missing_docs)]
        RequireLeafTournament(RequireLeafTournament),
        #[allow(missing_docs)]
        RequireNonLeafTournament(RequireNonLeafTournament),
        #[allow(missing_docs)]
        RequireNonRootTournament(RequireNonRootTournament),
        #[allow(missing_docs)]
        TournamentFailedNoWinner(TournamentFailedNoWinner),
        #[allow(missing_docs)]
        TournamentIsClosed(TournamentIsClosed),
        #[allow(missing_docs)]
        TournamentIsFinished(TournamentIsFinished),
        #[allow(missing_docs)]
        TournamentNotFinished(TournamentNotFinished),
        #[allow(missing_docs)]
        WrongChildren(WrongChildren),
        #[allow(missing_docs)]
        WrongFinalState(WrongFinalState),
        #[allow(missing_docs)]
        WrongNodesForStep(WrongNodesForStep),
        #[allow(missing_docs)]
        WrongTournamentWinner(WrongTournamentWinner),
    }
    impl ITournamentErrors {
        /// All the selectors of this enum.
        ///
        /// Note that the selectors might not be in the same order as the variants.
        /// No guarantees are made about the order of the selectors.
        ///
        /// Prefer using `SolInterface` methods instead.
        pub const SELECTORS: &'static [[u8; 4usize]] = &[
            [14u8, 244u8, 118u8, 135u8],
            [21u8, 177u8, 54u8, 187u8],
            [25u8, 192u8, 48u8, 232u8],
            [74u8, 191u8, 215u8, 4u8],
            [77u8, 239u8, 173u8, 41u8],
            [88u8, 204u8, 207u8, 244u8],
            [89u8, 233u8, 58u8, 95u8],
            [100u8, 91u8, 76u8, 15u8],
            [101u8, 239u8, 80u8, 154u8],
            [103u8, 64u8, 22u8, 111u8],
            [104u8, 21u8, 130u8, 96u8],
            [117u8, 175u8, 77u8, 166u8],
            [119u8, 58u8, 248u8, 1u8],
            [139u8, 154u8, 233u8, 95u8],
            [145u8, 8u8, 48u8, 144u8],
            [149u8, 57u8, 14u8, 255u8],
            [149u8, 221u8, 241u8, 83u8],
            [154u8, 126u8, 251u8, 139u8],
            [159u8, 9u8, 225u8, 87u8],
            [172u8, 87u8, 190u8, 239u8],
            [179u8, 4u8, 94u8, 248u8],
            [188u8, 39u8, 140u8, 43u8],
            [197u8, 186u8, 10u8, 195u8],
            [197u8, 242u8, 190u8, 81u8],
            [202u8, 90u8, 206u8, 179u8],
            [215u8, 76u8, 189u8, 31u8],
            [220u8, 127u8, 64u8, 122u8],
            [222u8, 11u8, 232u8, 194u8],
            [233u8, 44u8, 70u8, 159u8],
            [233u8, 108u8, 58u8, 101u8],
        ];
        /// The names of the variants in the same order as `SELECTORS`.
        pub const VARIANT_NAMES: &'static [&'static str] = &[
            ::core::stringify!(ClockAlreadyInitialized),
            ::core::stringify!(RequireNonRootTournament),
            ::core::stringify!(WrongNodesForStep),
            ::core::stringify!(TournamentNotFinished),
            ::core::stringify!(MatchCannotBeEliminatedByTimeout),
            ::core::stringify!(MatchCannotBeSealed),
            ::core::stringify!(MatchDoesNotExist),
            ::core::stringify!(MatchCannotBeWonByTimeout),
            ::core::stringify!(InvalidChildrenNodes),
            ::core::stringify!(RequireNonLeafTournament),
            ::core::stringify!(RequireLeafTournament),
            ::core::stringify!(WrongChildren),
            ::core::stringify!(IncorrectAgreeState),
            ::core::stringify!(NoWinner),
            ::core::stringify!(ChildTournamentCannotBeEliminated),
            ::core::stringify!(CannotAdvanceTimedOutClock),
            ::core::stringify!(TournamentIsFinished),
            ::core::stringify!(MatchCannotBeAdvanced),
            ::core::stringify!(ChildTournamentMustBeEliminated),
            ::core::stringify!(TournamentIsClosed),
            ::core::stringify!(TournamentFailedNoWinner),
            ::core::stringify!(MatchIsNotSealed),
            ::core::stringify!(CommitmentProofWrongSize),
            ::core::stringify!(ReentrancyDetected),
            ::core::stringify!(InvalidContestedFinalState),
            ::core::stringify!(WrongTournamentWinner),
            ::core::stringify!(WrongFinalState),
            ::core::stringify!(ChildTournamentNotFinished),
            ::core::stringify!(InsufficientBond),
            ::core::stringify!(CommitmentStateMismatch),
        ];
        /// The signatures in the same order as `SELECTORS`.
        pub const SIGNATURES: &'static [&'static str] = &[
            <ClockAlreadyInitialized as alloy_sol_types::SolError>::SIGNATURE,
            <RequireNonRootTournament as alloy_sol_types::SolError>::SIGNATURE,
            <WrongNodesForStep as alloy_sol_types::SolError>::SIGNATURE,
            <TournamentNotFinished as alloy_sol_types::SolError>::SIGNATURE,
            <MatchCannotBeEliminatedByTimeout as alloy_sol_types::SolError>::SIGNATURE,
            <MatchCannotBeSealed as alloy_sol_types::SolError>::SIGNATURE,
            <MatchDoesNotExist as alloy_sol_types::SolError>::SIGNATURE,
            <MatchCannotBeWonByTimeout as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidChildrenNodes as alloy_sol_types::SolError>::SIGNATURE,
            <RequireNonLeafTournament as alloy_sol_types::SolError>::SIGNATURE,
            <RequireLeafTournament as alloy_sol_types::SolError>::SIGNATURE,
            <WrongChildren as alloy_sol_types::SolError>::SIGNATURE,
            <IncorrectAgreeState as alloy_sol_types::SolError>::SIGNATURE,
            <NoWinner as alloy_sol_types::SolError>::SIGNATURE,
            <ChildTournamentCannotBeEliminated as alloy_sol_types::SolError>::SIGNATURE,
            <CannotAdvanceTimedOutClock as alloy_sol_types::SolError>::SIGNATURE,
            <TournamentIsFinished as alloy_sol_types::SolError>::SIGNATURE,
            <MatchCannotBeAdvanced as alloy_sol_types::SolError>::SIGNATURE,
            <ChildTournamentMustBeEliminated as alloy_sol_types::SolError>::SIGNATURE,
            <TournamentIsClosed as alloy_sol_types::SolError>::SIGNATURE,
            <TournamentFailedNoWinner as alloy_sol_types::SolError>::SIGNATURE,
            <MatchIsNotSealed as alloy_sol_types::SolError>::SIGNATURE,
            <CommitmentProofWrongSize as alloy_sol_types::SolError>::SIGNATURE,
            <ReentrancyDetected as alloy_sol_types::SolError>::SIGNATURE,
            <InvalidContestedFinalState as alloy_sol_types::SolError>::SIGNATURE,
            <WrongTournamentWinner as alloy_sol_types::SolError>::SIGNATURE,
            <WrongFinalState as alloy_sol_types::SolError>::SIGNATURE,
            <ChildTournamentNotFinished as alloy_sol_types::SolError>::SIGNATURE,
            <InsufficientBond as alloy_sol_types::SolError>::SIGNATURE,
            <CommitmentStateMismatch as alloy_sol_types::SolError>::SIGNATURE,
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
    impl alloy_sol_types::SolInterface for ITournamentErrors {
        const NAME: &'static str = "ITournamentErrors";
        const MIN_DATA_LENGTH: usize = 0usize;
        const COUNT: usize = 30usize;
        #[inline]
        fn selector(&self) -> [u8; 4] {
            match self {
                Self::CannotAdvanceTimedOutClock(_) => {
                    <CannotAdvanceTimedOutClock as alloy_sol_types::SolError>::SELECTOR
                }
                Self::ChildTournamentCannotBeEliminated(_) => {
                    <ChildTournamentCannotBeEliminated as alloy_sol_types::SolError>::SELECTOR
                }
                Self::ChildTournamentMustBeEliminated(_) => {
                    <ChildTournamentMustBeEliminated as alloy_sol_types::SolError>::SELECTOR
                }
                Self::ChildTournamentNotFinished(_) => {
                    <ChildTournamentNotFinished as alloy_sol_types::SolError>::SELECTOR
                }
                Self::ClockAlreadyInitialized(_) => {
                    <ClockAlreadyInitialized as alloy_sol_types::SolError>::SELECTOR
                }
                Self::CommitmentProofWrongSize(_) => {
                    <CommitmentProofWrongSize as alloy_sol_types::SolError>::SELECTOR
                }
                Self::CommitmentStateMismatch(_) => {
                    <CommitmentStateMismatch as alloy_sol_types::SolError>::SELECTOR
                }
                Self::IncorrectAgreeState(_) => {
                    <IncorrectAgreeState as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InsufficientBond(_) => {
                    <InsufficientBond as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidChildrenNodes(_) => {
                    <InvalidChildrenNodes as alloy_sol_types::SolError>::SELECTOR
                }
                Self::InvalidContestedFinalState(_) => {
                    <InvalidContestedFinalState as alloy_sol_types::SolError>::SELECTOR
                }
                Self::MatchCannotBeAdvanced(_) => {
                    <MatchCannotBeAdvanced as alloy_sol_types::SolError>::SELECTOR
                }
                Self::MatchCannotBeEliminatedByTimeout(_) => {
                    <MatchCannotBeEliminatedByTimeout as alloy_sol_types::SolError>::SELECTOR
                }
                Self::MatchCannotBeSealed(_) => {
                    <MatchCannotBeSealed as alloy_sol_types::SolError>::SELECTOR
                }
                Self::MatchCannotBeWonByTimeout(_) => {
                    <MatchCannotBeWonByTimeout as alloy_sol_types::SolError>::SELECTOR
                }
                Self::MatchDoesNotExist(_) => {
                    <MatchDoesNotExist as alloy_sol_types::SolError>::SELECTOR
                }
                Self::MatchIsNotSealed(_) => {
                    <MatchIsNotSealed as alloy_sol_types::SolError>::SELECTOR
                }
                Self::NoWinner(_) => <NoWinner as alloy_sol_types::SolError>::SELECTOR,
                Self::ReentrancyDetected(_) => {
                    <ReentrancyDetected as alloy_sol_types::SolError>::SELECTOR
                }
                Self::RequireLeafTournament(_) => {
                    <RequireLeafTournament as alloy_sol_types::SolError>::SELECTOR
                }
                Self::RequireNonLeafTournament(_) => {
                    <RequireNonLeafTournament as alloy_sol_types::SolError>::SELECTOR
                }
                Self::RequireNonRootTournament(_) => {
                    <RequireNonRootTournament as alloy_sol_types::SolError>::SELECTOR
                }
                Self::TournamentFailedNoWinner(_) => {
                    <TournamentFailedNoWinner as alloy_sol_types::SolError>::SELECTOR
                }
                Self::TournamentIsClosed(_) => {
                    <TournamentIsClosed as alloy_sol_types::SolError>::SELECTOR
                }
                Self::TournamentIsFinished(_) => {
                    <TournamentIsFinished as alloy_sol_types::SolError>::SELECTOR
                }
                Self::TournamentNotFinished(_) => {
                    <TournamentNotFinished as alloy_sol_types::SolError>::SELECTOR
                }
                Self::WrongChildren(_) => {
                    <WrongChildren as alloy_sol_types::SolError>::SELECTOR
                }
                Self::WrongFinalState(_) => {
                    <WrongFinalState as alloy_sol_types::SolError>::SELECTOR
                }
                Self::WrongNodesForStep(_) => {
                    <WrongNodesForStep as alloy_sol_types::SolError>::SELECTOR
                }
                Self::WrongTournamentWinner(_) => {
                    <WrongTournamentWinner as alloy_sol_types::SolError>::SELECTOR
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
            Self::abi_decode_raw_with_config(
                selector,
                data,
                alloy_sol_types::abi::AbiDecoderConfig::default(),
            )
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw_with_config(
            selector: [u8; 4],
            data: &[u8],
            config: alloy_sol_types::abi::AbiDecoderConfig,
        ) -> alloy_sol_types::Result<Self> {
            static DECODE_SHIMS: &[fn(
                &[u8],
                alloy_sol_types::abi::AbiDecoderConfig,
            ) -> alloy_sol_types::Result<ITournamentErrors>] = &[
                {
                    fn ClockAlreadyInitialized(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <ClockAlreadyInitialized as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::ClockAlreadyInitialized)
                    }
                    ClockAlreadyInitialized
                },
                {
                    fn RequireNonRootTournament(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <RequireNonRootTournament as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::RequireNonRootTournament)
                    }
                    RequireNonRootTournament
                },
                {
                    fn WrongNodesForStep(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <WrongNodesForStep as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::WrongNodesForStep)
                    }
                    WrongNodesForStep
                },
                {
                    fn TournamentNotFinished(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <TournamentNotFinished as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::TournamentNotFinished)
                    }
                    TournamentNotFinished
                },
                {
                    fn MatchCannotBeEliminatedByTimeout(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <MatchCannotBeEliminatedByTimeout as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::MatchCannotBeEliminatedByTimeout)
                    }
                    MatchCannotBeEliminatedByTimeout
                },
                {
                    fn MatchCannotBeSealed(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <MatchCannotBeSealed as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::MatchCannotBeSealed)
                    }
                    MatchCannotBeSealed
                },
                {
                    fn MatchDoesNotExist(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <MatchDoesNotExist as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::MatchDoesNotExist)
                    }
                    MatchDoesNotExist
                },
                {
                    fn MatchCannotBeWonByTimeout(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <MatchCannotBeWonByTimeout as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::MatchCannotBeWonByTimeout)
                    }
                    MatchCannotBeWonByTimeout
                },
                {
                    fn InvalidChildrenNodes(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <InvalidChildrenNodes as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::InvalidChildrenNodes)
                    }
                    InvalidChildrenNodes
                },
                {
                    fn RequireNonLeafTournament(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <RequireNonLeafTournament as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::RequireNonLeafTournament)
                    }
                    RequireNonLeafTournament
                },
                {
                    fn RequireLeafTournament(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <RequireLeafTournament as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::RequireLeafTournament)
                    }
                    RequireLeafTournament
                },
                {
                    fn WrongChildren(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <WrongChildren as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::WrongChildren)
                    }
                    WrongChildren
                },
                {
                    fn IncorrectAgreeState(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <IncorrectAgreeState as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::IncorrectAgreeState)
                    }
                    IncorrectAgreeState
                },
                {
                    fn NoWinner(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <NoWinner as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::NoWinner)
                    }
                    NoWinner
                },
                {
                    fn ChildTournamentCannotBeEliminated(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <ChildTournamentCannotBeEliminated as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::ChildTournamentCannotBeEliminated)
                    }
                    ChildTournamentCannotBeEliminated
                },
                {
                    fn CannotAdvanceTimedOutClock(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <CannotAdvanceTimedOutClock as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::CannotAdvanceTimedOutClock)
                    }
                    CannotAdvanceTimedOutClock
                },
                {
                    fn TournamentIsFinished(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <TournamentIsFinished as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::TournamentIsFinished)
                    }
                    TournamentIsFinished
                },
                {
                    fn MatchCannotBeAdvanced(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <MatchCannotBeAdvanced as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::MatchCannotBeAdvanced)
                    }
                    MatchCannotBeAdvanced
                },
                {
                    fn ChildTournamentMustBeEliminated(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <ChildTournamentMustBeEliminated as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::ChildTournamentMustBeEliminated)
                    }
                    ChildTournamentMustBeEliminated
                },
                {
                    fn TournamentIsClosed(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <TournamentIsClosed as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::TournamentIsClosed)
                    }
                    TournamentIsClosed
                },
                {
                    fn TournamentFailedNoWinner(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <TournamentFailedNoWinner as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::TournamentFailedNoWinner)
                    }
                    TournamentFailedNoWinner
                },
                {
                    fn MatchIsNotSealed(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <MatchIsNotSealed as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::MatchIsNotSealed)
                    }
                    MatchIsNotSealed
                },
                {
                    fn CommitmentProofWrongSize(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <CommitmentProofWrongSize as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::CommitmentProofWrongSize)
                    }
                    CommitmentProofWrongSize
                },
                {
                    fn ReentrancyDetected(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <ReentrancyDetected as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::ReentrancyDetected)
                    }
                    ReentrancyDetected
                },
                {
                    fn InvalidContestedFinalState(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <InvalidContestedFinalState as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::InvalidContestedFinalState)
                    }
                    InvalidContestedFinalState
                },
                {
                    fn WrongTournamentWinner(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <WrongTournamentWinner as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::WrongTournamentWinner)
                    }
                    WrongTournamentWinner
                },
                {
                    fn WrongFinalState(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <WrongFinalState as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::WrongFinalState)
                    }
                    WrongFinalState
                },
                {
                    fn ChildTournamentNotFinished(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <ChildTournamentNotFinished as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::ChildTournamentNotFinished)
                    }
                    ChildTournamentNotFinished
                },
                {
                    fn InsufficientBond(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <InsufficientBond as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::InsufficientBond)
                    }
                    InsufficientBond
                },
                {
                    fn CommitmentStateMismatch(
                        data: &[u8],
                        config: alloy_sol_types::abi::AbiDecoderConfig,
                    ) -> alloy_sol_types::Result<ITournamentErrors> {
                        <CommitmentStateMismatch as alloy_sol_types::SolError>::abi_decode_raw_with_config(
                                data,
                                config,
                            )
                            .map(ITournamentErrors::CommitmentStateMismatch)
                    }
                    CommitmentStateMismatch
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
            DECODE_SHIMS[idx](data, config)
        }
        #[inline]
        #[allow(non_snake_case)]
        fn abi_decode_raw_validate(
            selector: [u8; 4],
            data: &[u8],
        ) -> alloy_sol_types::Result<Self> {
            Self::abi_decode_raw_with_config(
                selector,
                data,
                alloy_sol_types::abi::AbiDecoderConfig::new().validate(true),
            )
        }
        #[inline]
        fn abi_encoded_size(&self) -> usize {
            match self {
                Self::CannotAdvanceTimedOutClock(inner) => {
                    <CannotAdvanceTimedOutClock as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::ChildTournamentCannotBeEliminated(inner) => {
                    <ChildTournamentCannotBeEliminated as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::ChildTournamentMustBeEliminated(inner) => {
                    <ChildTournamentMustBeEliminated as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::ChildTournamentNotFinished(inner) => {
                    <ChildTournamentNotFinished as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::ClockAlreadyInitialized(inner) => {
                    <ClockAlreadyInitialized as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::CommitmentProofWrongSize(inner) => {
                    <CommitmentProofWrongSize as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::CommitmentStateMismatch(inner) => {
                    <CommitmentStateMismatch as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::IncorrectAgreeState(inner) => {
                    <IncorrectAgreeState as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::InsufficientBond(inner) => {
                    <InsufficientBond as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::InvalidChildrenNodes(inner) => {
                    <InvalidChildrenNodes as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::InvalidContestedFinalState(inner) => {
                    <InvalidContestedFinalState as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::MatchCannotBeAdvanced(inner) => {
                    <MatchCannotBeAdvanced as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::MatchCannotBeEliminatedByTimeout(inner) => {
                    <MatchCannotBeEliminatedByTimeout as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::MatchCannotBeSealed(inner) => {
                    <MatchCannotBeSealed as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::MatchCannotBeWonByTimeout(inner) => {
                    <MatchCannotBeWonByTimeout as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::MatchDoesNotExist(inner) => {
                    <MatchDoesNotExist as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::MatchIsNotSealed(inner) => {
                    <MatchIsNotSealed as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::NoWinner(inner) => {
                    <NoWinner as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::ReentrancyDetected(inner) => {
                    <ReentrancyDetected as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::RequireLeafTournament(inner) => {
                    <RequireLeafTournament as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::RequireNonLeafTournament(inner) => {
                    <RequireNonLeafTournament as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::RequireNonRootTournament(inner) => {
                    <RequireNonRootTournament as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::TournamentFailedNoWinner(inner) => {
                    <TournamentFailedNoWinner as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::TournamentIsClosed(inner) => {
                    <TournamentIsClosed as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::TournamentIsFinished(inner) => {
                    <TournamentIsFinished as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::TournamentNotFinished(inner) => {
                    <TournamentNotFinished as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::WrongChildren(inner) => {
                    <WrongChildren as alloy_sol_types::SolError>::abi_encoded_size(inner)
                }
                Self::WrongFinalState(inner) => {
                    <WrongFinalState as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::WrongNodesForStep(inner) => {
                    <WrongNodesForStep as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
                Self::WrongTournamentWinner(inner) => {
                    <WrongTournamentWinner as alloy_sol_types::SolError>::abi_encoded_size(
                        inner,
                    )
                }
            }
        }
        #[inline]
        fn abi_encode_raw(&self, out: &mut alloy_sol_types::private::Vec<u8>) {
            match self {
                Self::CannotAdvanceTimedOutClock(inner) => {
                    <CannotAdvanceTimedOutClock as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::ChildTournamentCannotBeEliminated(inner) => {
                    <ChildTournamentCannotBeEliminated as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::ChildTournamentMustBeEliminated(inner) => {
                    <ChildTournamentMustBeEliminated as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::ChildTournamentNotFinished(inner) => {
                    <ChildTournamentNotFinished as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::ClockAlreadyInitialized(inner) => {
                    <ClockAlreadyInitialized as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::CommitmentProofWrongSize(inner) => {
                    <CommitmentProofWrongSize as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::CommitmentStateMismatch(inner) => {
                    <CommitmentStateMismatch as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::IncorrectAgreeState(inner) => {
                    <IncorrectAgreeState as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::InsufficientBond(inner) => {
                    <InsufficientBond as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::InvalidChildrenNodes(inner) => {
                    <InvalidChildrenNodes as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::InvalidContestedFinalState(inner) => {
                    <InvalidContestedFinalState as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::MatchCannotBeAdvanced(inner) => {
                    <MatchCannotBeAdvanced as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::MatchCannotBeEliminatedByTimeout(inner) => {
                    <MatchCannotBeEliminatedByTimeout as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::MatchCannotBeSealed(inner) => {
                    <MatchCannotBeSealed as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::MatchCannotBeWonByTimeout(inner) => {
                    <MatchCannotBeWonByTimeout as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::MatchDoesNotExist(inner) => {
                    <MatchDoesNotExist as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::MatchIsNotSealed(inner) => {
                    <MatchIsNotSealed as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::NoWinner(inner) => {
                    <NoWinner as alloy_sol_types::SolError>::abi_encode_raw(inner, out)
                }
                Self::ReentrancyDetected(inner) => {
                    <ReentrancyDetected as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::RequireLeafTournament(inner) => {
                    <RequireLeafTournament as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::RequireNonLeafTournament(inner) => {
                    <RequireNonLeafTournament as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::RequireNonRootTournament(inner) => {
                    <RequireNonRootTournament as alloy_sol_types::SolError>::abi_encode_raw(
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
                Self::TournamentIsClosed(inner) => {
                    <TournamentIsClosed as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::TournamentIsFinished(inner) => {
                    <TournamentIsFinished as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::TournamentNotFinished(inner) => {
                    <TournamentNotFinished as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::WrongChildren(inner) => {
                    <WrongChildren as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::WrongFinalState(inner) => {
                    <WrongFinalState as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::WrongNodesForStep(inner) => {
                    <WrongNodesForStep as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
                Self::WrongTournamentWinner(inner) => {
                    <WrongTournamentWinner as alloy_sol_types::SolError>::abi_encode_raw(
                        inner,
                        out,
                    )
                }
            }
        }
    }
    #[automatically_derived]
    impl ITournamentErrors {
        /**Creates a [`CannotAdvanceTimedOutClock`] error.

```solidity
error CannotAdvanceTimedOutClock()
```*/
        #[inline]
        pub fn cannot_advance_timed_out_clock() -> Self {
            Self::CannotAdvanceTimedOutClock(CannotAdvanceTimedOutClock)
        }
        /**Creates a [`ChildTournamentCannotBeEliminated`] error.

```solidity
error ChildTournamentCannotBeEliminated()
```*/
        #[inline]
        pub fn child_tournament_cannot_be_eliminated() -> Self {
            Self::ChildTournamentCannotBeEliminated(ChildTournamentCannotBeEliminated)
        }
        /**Creates a [`ChildTournamentMustBeEliminated`] error.

```solidity
error ChildTournamentMustBeEliminated()
```*/
        #[inline]
        pub fn child_tournament_must_be_eliminated() -> Self {
            Self::ChildTournamentMustBeEliminated(ChildTournamentMustBeEliminated)
        }
        /**Creates a [`ChildTournamentNotFinished`] error.

```solidity
error ChildTournamentNotFinished()
```*/
        #[inline]
        pub fn child_tournament_not_finished() -> Self {
            Self::ChildTournamentNotFinished(ChildTournamentNotFinished)
        }
        /**Creates a [`ClockAlreadyInitialized`] error.

```solidity
error ClockAlreadyInitialized()
```*/
        #[inline]
        pub fn clock_already_initialized() -> Self {
            Self::ClockAlreadyInitialized(ClockAlreadyInitialized)
        }
        /**Creates a [`CommitmentProofWrongSize`] error.

```solidity
error CommitmentProofWrongSize(uint256,uint256)
```*/
        #[inline]
        pub fn commitment_proof_wrong_size(
            tree_height: alloy::sol_types::private::primitives::aliases::U256,
            siblings_length: alloy::sol_types::private::primitives::aliases::U256,
        ) -> Self {
            Self::CommitmentProofWrongSize(CommitmentProofWrongSize {
                treeHeight: tree_height,
                siblingsLength: siblings_length,
            })
        }
        /**Creates a [`CommitmentStateMismatch`] error.

```solidity
error CommitmentStateMismatch(bytes32,bytes32)
```*/
        #[inline]
        pub fn commitment_state_mismatch(
            expected: <Tree::Node as alloy::sol_types::SolType>::RustType,
            computed: <Tree::Node as alloy::sol_types::SolType>::RustType,
        ) -> Self {
            Self::CommitmentStateMismatch(CommitmentStateMismatch {
                expected: expected,
                computed: computed,
            })
        }
        /**Creates a [`IncorrectAgreeState`] error.

```solidity
error IncorrectAgreeState(bytes32,bytes32)
```*/
        #[inline]
        pub fn incorrect_agree_state(
            initial_state: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            agree_state: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        ) -> Self {
            Self::IncorrectAgreeState(IncorrectAgreeState {
                initialState: initial_state,
                agreeState: agree_state,
            })
        }
        /**Creates a [`InsufficientBond`] error.

```solidity
error InsufficientBond()
```*/
        #[inline]
        pub fn insufficient_bond() -> Self {
            Self::InsufficientBond(InsufficientBond)
        }
        /**Creates a [`InvalidChildrenNodes`] error.

```solidity
error InvalidChildrenNodes(bytes32,bytes32,bytes32)
```*/
        #[inline]
        pub fn invalid_children_nodes(
            expected_parent: <Tree::Node as alloy::sol_types::SolType>::RustType,
            left_child: <Tree::Node as alloy::sol_types::SolType>::RustType,
            right_child: <Tree::Node as alloy::sol_types::SolType>::RustType,
        ) -> Self {
            Self::InvalidChildrenNodes(InvalidChildrenNodes {
                expectedParent: expected_parent,
                leftChild: left_child,
                rightChild: right_child,
            })
        }
        /**Creates a [`InvalidContestedFinalState`] error.

```solidity
error InvalidContestedFinalState(bytes32,bytes32,bytes32)
```*/
        #[inline]
        pub fn invalid_contested_final_state(
            contested_final_state_one: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            contested_final_state_two: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            final_state: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        ) -> Self {
            Self::InvalidContestedFinalState(InvalidContestedFinalState {
                contestedFinalStateOne: contested_final_state_one,
                contestedFinalStateTwo: contested_final_state_two,
                finalState: final_state,
            })
        }
        /**Creates a [`MatchCannotBeAdvanced`] error.

```solidity
error MatchCannotBeAdvanced()
```*/
        #[inline]
        pub fn match_cannot_be_advanced() -> Self {
            Self::MatchCannotBeAdvanced(MatchCannotBeAdvanced)
        }
        /**Creates a [`MatchCannotBeEliminatedByTimeout`] error.

```solidity
error MatchCannotBeEliminatedByTimeout()
```*/
        #[inline]
        pub fn match_cannot_be_eliminated_by_timeout() -> Self {
            Self::MatchCannotBeEliminatedByTimeout(MatchCannotBeEliminatedByTimeout)
        }
        /**Creates a [`MatchCannotBeSealed`] error.

```solidity
error MatchCannotBeSealed()
```*/
        #[inline]
        pub fn match_cannot_be_sealed() -> Self {
            Self::MatchCannotBeSealed(MatchCannotBeSealed)
        }
        /**Creates a [`MatchCannotBeWonByTimeout`] error.

```solidity
error MatchCannotBeWonByTimeout()
```*/
        #[inline]
        pub fn match_cannot_be_won_by_timeout() -> Self {
            Self::MatchCannotBeWonByTimeout(MatchCannotBeWonByTimeout)
        }
        /**Creates a [`MatchDoesNotExist`] error.

```solidity
error MatchDoesNotExist()
```*/
        #[inline]
        pub fn match_does_not_exist() -> Self {
            Self::MatchDoesNotExist(MatchDoesNotExist)
        }
        /**Creates a [`MatchIsNotSealed`] error.

```solidity
error MatchIsNotSealed()
```*/
        #[inline]
        pub fn match_is_not_sealed() -> Self {
            Self::MatchIsNotSealed(MatchIsNotSealed)
        }
        /**Creates a [`NoWinner`] error.

```solidity
error NoWinner()
```*/
        #[inline]
        pub fn no_winner() -> Self {
            Self::NoWinner(NoWinner)
        }
        /**Creates a [`ReentrancyDetected`] error.

```solidity
error ReentrancyDetected()
```*/
        #[inline]
        pub fn reentrancy_detected() -> Self {
            Self::ReentrancyDetected(ReentrancyDetected)
        }
        /**Creates a [`RequireLeafTournament`] error.

```solidity
error RequireLeafTournament()
```*/
        #[inline]
        pub fn require_leaf_tournament() -> Self {
            Self::RequireLeafTournament(RequireLeafTournament)
        }
        /**Creates a [`RequireNonLeafTournament`] error.

```solidity
error RequireNonLeafTournament()
```*/
        #[inline]
        pub fn require_non_leaf_tournament() -> Self {
            Self::RequireNonLeafTournament(RequireNonLeafTournament)
        }
        /**Creates a [`RequireNonRootTournament`] error.

```solidity
error RequireNonRootTournament()
```*/
        #[inline]
        pub fn require_non_root_tournament() -> Self {
            Self::RequireNonRootTournament(RequireNonRootTournament)
        }
        /**Creates a [`TournamentFailedNoWinner`] error.

```solidity
error TournamentFailedNoWinner()
```*/
        #[inline]
        pub fn tournament_failed_no_winner() -> Self {
            Self::TournamentFailedNoWinner(TournamentFailedNoWinner)
        }
        /**Creates a [`TournamentIsClosed`] error.

```solidity
error TournamentIsClosed()
```*/
        #[inline]
        pub fn tournament_is_closed() -> Self {
            Self::TournamentIsClosed(TournamentIsClosed)
        }
        /**Creates a [`TournamentIsFinished`] error.

```solidity
error TournamentIsFinished()
```*/
        #[inline]
        pub fn tournament_is_finished() -> Self {
            Self::TournamentIsFinished(TournamentIsFinished)
        }
        /**Creates a [`TournamentNotFinished`] error.

```solidity
error TournamentNotFinished()
```*/
        #[inline]
        pub fn tournament_not_finished() -> Self {
            Self::TournamentNotFinished(TournamentNotFinished)
        }
        /**Creates a [`WrongChildren`] error.

```solidity
error WrongChildren(uint256,bytes32,bytes32,bytes32)
```*/
        #[inline]
        pub fn wrong_children(
            which_commitment: alloy::sol_types::private::primitives::aliases::U256,
            commitment_root: <Tree::Node as alloy::sol_types::SolType>::RustType,
            left: <Tree::Node as alloy::sol_types::SolType>::RustType,
            right: <Tree::Node as alloy::sol_types::SolType>::RustType,
        ) -> Self {
            Self::WrongChildren(WrongChildren {
                whichCommitment: which_commitment,
                commitmentRoot: commitment_root,
                left: left,
                right: right,
            })
        }
        /**Creates a [`WrongFinalState`] error.

```solidity
error WrongFinalState(uint256,bytes32,bytes32)
```*/
        #[inline]
        pub fn wrong_final_state(
            which_commitment: alloy::sol_types::private::primitives::aliases::U256,
            computed_post_state: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            committed_post_state: <Machine::Hash as alloy::sol_types::SolType>::RustType,
        ) -> Self {
            Self::WrongFinalState(WrongFinalState {
                whichCommitment: which_commitment,
                computedPostState: computed_post_state,
                committedPostState: committed_post_state,
            })
        }
        /**Creates a [`WrongNodesForStep`] error.

```solidity
error WrongNodesForStep()
```*/
        #[inline]
        pub fn wrong_nodes_for_step() -> Self {
            Self::WrongNodesForStep(WrongNodesForStep)
        }
        /**Creates a [`WrongTournamentWinner`] error.

```solidity
error WrongTournamentWinner(bytes32,bytes32)
```*/
        #[inline]
        pub fn wrong_tournament_winner(
            commitment_root: <Tree::Node as alloy::sol_types::SolType>::RustType,
            winner: <Tree::Node as alloy::sol_types::SolType>::RustType,
        ) -> Self {
            Self::WrongTournamentWinner(WrongTournamentWinner {
                commitmentRoot: commitment_root,
                winner: winner,
            })
        }
    }
    ///Container for all the [`ITournament`](self) events.
    #[derive(Clone)]
    #[derive(serde::Serialize, serde::Deserialize)]
    #[derive(Debug, PartialEq, Eq, Hash)]
    pub enum ITournamentEvents {
        #[allow(missing_docs)]
        BondRecovered(BondRecovered),
        #[allow(missing_docs)]
        CommitmentJoined(CommitmentJoined),
        #[allow(missing_docs)]
        LeafMatchSealed(LeafMatchSealed),
        #[allow(missing_docs)]
        MatchAdvanced(MatchAdvanced),
        #[allow(missing_docs)]
        MatchCreated(MatchCreated),
        #[allow(missing_docs)]
        MatchDeleted(MatchDeleted),
        #[allow(missing_docs)]
        NewInnerTournament(NewInnerTournament),
        #[allow(missing_docs)]
        PartialBondRefund(PartialBondRefund),
        #[allow(missing_docs)]
        StandingChanged(StandingChanged),
    }
    impl ITournamentEvents {
        /// All the selectors of this enum.
        ///
        /// Note that the selectors might not be in the same order as the variants.
        /// No guarantees are made about the order of the selectors.
        ///
        /// Prefer using `SolInterface` methods instead.
        pub const SELECTORS: &'static [[u8; 32usize]] = &[
            [
                17u8, 189u8, 163u8, 41u8, 1u8, 227u8, 227u8, 122u8, 178u8, 133u8, 159u8,
                106u8, 139u8, 123u8, 82u8, 94u8, 205u8, 43u8, 103u8, 197u8, 121u8, 241u8,
                115u8, 112u8, 10u8, 216u8, 100u8, 35u8, 70u8, 202u8, 191u8, 78u8,
            ],
            [
                29u8, 58u8, 224u8, 102u8, 228u8, 102u8, 160u8, 32u8, 61u8, 204u8, 5u8,
                176u8, 109u8, 174u8, 186u8, 153u8, 34u8, 117u8, 11u8, 207u8, 153u8,
                170u8, 120u8, 55u8, 169u8, 33u8, 35u8, 252u8, 161u8, 40u8, 116u8, 6u8,
            ],
            [
                47u8, 188u8, 25u8, 207u8, 153u8, 128u8, 195u8, 52u8, 230u8, 67u8, 50u8,
                198u8, 88u8, 124u8, 221u8, 189u8, 221u8, 196u8, 111u8, 203u8, 246u8,
                120u8, 254u8, 63u8, 6u8, 36u8, 39u8, 87u8, 11u8, 127u8, 222u8, 253u8,
            ],
            [
                113u8, 250u8, 220u8, 48u8, 207u8, 105u8, 68u8, 127u8, 67u8, 40u8, 128u8,
                219u8, 55u8, 197u8, 82u8, 236u8, 39u8, 54u8, 110u8, 168u8, 4u8, 104u8,
                112u8, 125u8, 37u8, 122u8, 142u8, 134u8, 192u8, 209u8, 14u8, 251u8,
            ],
            [
                127u8, 100u8, 177u8, 177u8, 201u8, 49u8, 93u8, 12u8, 19u8, 207u8, 138u8,
                171u8, 44u8, 236u8, 6u8, 202u8, 72u8, 209u8, 231u8, 188u8, 205u8, 75u8,
                64u8, 155u8, 184u8, 205u8, 7u8, 116u8, 100u8, 123u8, 198u8, 126u8,
            ],
            [
                138u8, 201u8, 250u8, 138u8, 47u8, 102u8, 236u8, 47u8, 24u8, 65u8, 250u8,
                153u8, 117u8, 55u8, 255u8, 59u8, 91u8, 19u8, 240u8, 230u8, 180u8, 162u8,
                118u8, 197u8, 206u8, 124u8, 140u8, 40u8, 118u8, 78u8, 36u8, 102u8,
            ],
            [
                185u8, 132u8, 103u8, 128u8, 104u8, 89u8, 194u8, 180u8, 82u8, 219u8,
                254u8, 96u8, 144u8, 95u8, 254u8, 101u8, 10u8, 74u8, 192u8, 186u8, 218u8,
                114u8, 203u8, 232u8, 135u8, 247u8, 27u8, 219u8, 1u8, 79u8, 141u8, 127u8,
            ],
            [
                239u8, 243u8, 198u8, 46u8, 227u8, 105u8, 93u8, 42u8, 171u8, 136u8, 180u8,
                114u8, 194u8, 129u8, 168u8, 29u8, 79u8, 32u8, 189u8, 94u8, 139u8, 19u8,
                183u8, 117u8, 33u8, 14u8, 119u8, 162u8, 40u8, 212u8, 105u8, 38u8,
            ],
            [
                248u8, 233u8, 142u8, 146u8, 1u8, 224u8, 202u8, 249u8, 115u8, 250u8, 85u8,
                32u8, 131u8, 138u8, 5u8, 139u8, 216u8, 168u8, 25u8, 224u8, 168u8, 245u8,
                221u8, 31u8, 160u8, 140u8, 62u8, 85u8, 13u8, 75u8, 152u8, 114u8,
            ],
        ];
        /// The names of the variants in the same order as `SELECTORS`.
        pub const VARIANT_NAMES: &'static [&'static str] = &[
            ::core::stringify!(BondRecovered),
            ::core::stringify!(MatchDeleted),
            ::core::stringify!(StandingChanged),
            ::core::stringify!(LeafMatchSealed),
            ::core::stringify!(MatchAdvanced),
            ::core::stringify!(NewInnerTournament),
            ::core::stringify!(MatchCreated),
            ::core::stringify!(PartialBondRefund),
            ::core::stringify!(CommitmentJoined),
        ];
        /// The signatures in the same order as `SELECTORS`.
        pub const SIGNATURES: &'static [&'static str] = &[
            <BondRecovered as alloy_sol_types::SolEvent>::SIGNATURE,
            <MatchDeleted as alloy_sol_types::SolEvent>::SIGNATURE,
            <StandingChanged as alloy_sol_types::SolEvent>::SIGNATURE,
            <LeafMatchSealed as alloy_sol_types::SolEvent>::SIGNATURE,
            <MatchAdvanced as alloy_sol_types::SolEvent>::SIGNATURE,
            <NewInnerTournament as alloy_sol_types::SolEvent>::SIGNATURE,
            <MatchCreated as alloy_sol_types::SolEvent>::SIGNATURE,
            <PartialBondRefund as alloy_sol_types::SolEvent>::SIGNATURE,
            <CommitmentJoined as alloy_sol_types::SolEvent>::SIGNATURE,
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
    impl alloy_sol_types::SolEventInterface for ITournamentEvents {
        const NAME: &'static str = "ITournamentEvents";
        const COUNT: usize = 9usize;
        fn decode_raw_log(
            topics: &[alloy_sol_types::Word],
            data: &[u8],
        ) -> alloy_sol_types::Result<Self> {
            <Self as alloy_sol_types::SolEventInterface>::decode_raw_log_with_config(
                topics,
                data,
                alloy_sol_types::abi::AbiDecoderConfig::default(),
            )
        }
        fn decode_raw_log_with_config(
            topics: &[alloy_sol_types::Word],
            data: &[u8],
            config: alloy_sol_types::abi::AbiDecoderConfig,
        ) -> alloy_sol_types::Result<Self> {
            match topics.first().copied() {
                Some(<BondRecovered as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <BondRecovered as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::BondRecovered)
                }
                Some(<CommitmentJoined as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <CommitmentJoined as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::CommitmentJoined)
                }
                Some(<LeafMatchSealed as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <LeafMatchSealed as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::LeafMatchSealed)
                }
                Some(<MatchAdvanced as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <MatchAdvanced as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::MatchAdvanced)
                }
                Some(<MatchCreated as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <MatchCreated as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::MatchCreated)
                }
                Some(<MatchDeleted as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <MatchDeleted as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::MatchDeleted)
                }
                Some(
                    <NewInnerTournament as alloy_sol_types::SolEvent>::SIGNATURE_HASH,
                ) => {
                    <NewInnerTournament as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::NewInnerTournament)
                }
                Some(
                    <PartialBondRefund as alloy_sol_types::SolEvent>::SIGNATURE_HASH,
                ) => {
                    <PartialBondRefund as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::PartialBondRefund)
                }
                Some(<StandingChanged as alloy_sol_types::SolEvent>::SIGNATURE_HASH) => {
                    <StandingChanged as alloy_sol_types::SolEvent>::decode_raw_log_with_config(
                            topics,
                            data,
                            config,
                        )
                        .map(Self::StandingChanged)
                }
                _ => {
                    if topics
                        .len()
                        .checked_mul(alloy_sol_types::Word::len_bytes())
                        .and_then(|len| len.checked_add(data.len()))
                        .is_none_or(|len| len > config.get_memory_limit())
                    {
                        return alloy_sol_types::private::Err(
                            alloy_sol_types::Error::MemoryLimitExceeded(
                                config.get_memory_limit(),
                            ),
                        );
                    }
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
    impl alloy_sol_types::private::IntoLogData for ITournamentEvents {
        fn to_log_data(&self) -> alloy_sol_types::private::LogData {
            match self {
                Self::BondRecovered(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::CommitmentJoined(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::LeafMatchSealed(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::MatchAdvanced(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::MatchCreated(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::MatchDeleted(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::NewInnerTournament(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::PartialBondRefund(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
                Self::StandingChanged(inner) => {
                    alloy_sol_types::private::IntoLogData::to_log_data(inner)
                }
            }
        }
        fn into_log_data(self) -> alloy_sol_types::private::LogData {
            match self {
                Self::BondRecovered(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::CommitmentJoined(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::LeafMatchSealed(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::MatchAdvanced(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::MatchCreated(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::MatchDeleted(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::NewInnerTournament(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::PartialBondRefund(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
                Self::StandingChanged(inner) => {
                    alloy_sol_types::private::IntoLogData::into_log_data(inner)
                }
            }
        }
    }
    #[automatically_derived]
    impl ITournamentEvents {
        /**Creates a [`BondRecovered`] event.

```solidity
event BondRecovered(bytes32,address,uint256,uint256)
```*/
        #[inline]
        pub fn bond_recovered(
            commitment: <Tree::Node as alloy::sol_types::SolType>::RustType,
            claimer: alloy::sol_types::private::Address,
            payment: alloy::sol_types::private::primitives::aliases::U256,
            burned: alloy::sol_types::private::primitives::aliases::U256,
        ) -> Self {
            Self::BondRecovered(BondRecovered {
                commitment: commitment,
                claimer: claimer,
                payment: payment,
                burned: burned,
            })
        }
        /**Creates a [`CommitmentJoined`] event.

```solidity
event CommitmentJoined(bytes32,bytes32,address)
```*/
        #[inline]
        pub fn commitment_joined(
            commitment: <Tree::Node as alloy::sol_types::SolType>::RustType,
            final_state_hash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            submitter: alloy::sol_types::private::Address,
        ) -> Self {
            Self::CommitmentJoined(CommitmentJoined {
                commitment: commitment,
                finalStateHash: final_state_hash,
                submitter: submitter,
            })
        }
        /**Creates a [`LeafMatchSealed`] event.

```solidity
event LeafMatchSealed(bytes32,bytes32,bytes32,bytes32,uint256,bytes32,bytes32,uint64,uint64,uint64)
```*/
        #[inline]
        pub fn leaf_match_sealed(
            match_id_hash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
            one: <Tree::Node as alloy::sol_types::SolType>::RustType,
            two: <Tree::Node as alloy::sol_types::SolType>::RustType,
            agree_state: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            divergence_position: alloy::sol_types::private::primitives::aliases::U256,
            final_state_one: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            final_state_two: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            deadline_one: <Time::Instant as alloy::sol_types::SolType>::RustType,
            deadline_two: <Time::Instant as alloy::sol_types::SolType>::RustType,
            eliminable_at: <Time::Instant as alloy::sol_types::SolType>::RustType,
        ) -> Self {
            Self::LeafMatchSealed(LeafMatchSealed {
                matchIdHash: match_id_hash,
                one: one,
                two: two,
                agreeState: agree_state,
                divergencePosition: divergence_position,
                finalStateOne: final_state_one,
                finalStateTwo: final_state_two,
                deadlineOne: deadline_one,
                deadlineTwo: deadline_two,
                eliminableAt: eliminable_at,
            })
        }
        /**Creates a [`MatchAdvanced`] event.

```solidity
event MatchAdvanced(bytes32,bytes32,bytes32,bytes32,bytes32,uint256,uint64,uint64,uint64)
```*/
        #[inline]
        pub fn match_advanced(
            match_id_hash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
            one: <Tree::Node as alloy::sol_types::SolType>::RustType,
            two: <Tree::Node as alloy::sol_types::SolType>::RustType,
            other_parent: <Tree::Node as alloy::sol_types::SolType>::RustType,
            left_node: <Tree::Node as alloy::sol_types::SolType>::RustType,
            segment_start_position: alloy::sol_types::private::primitives::aliases::U256,
            current_height: u64,
            responder_deadline: <Time::Instant as alloy::sol_types::SolType>::RustType,
            eliminable_at: <Time::Instant as alloy::sol_types::SolType>::RustType,
        ) -> Self {
            Self::MatchAdvanced(MatchAdvanced {
                matchIdHash: match_id_hash,
                one: one,
                two: two,
                otherParent: other_parent,
                leftNode: left_node,
                segmentStartPosition: segment_start_position,
                currentHeight: current_height,
                responderDeadline: responder_deadline,
                eliminableAt: eliminable_at,
            })
        }
        /**Creates a [`MatchCreated`] event.

```solidity
event MatchCreated(bytes32,bytes32,bytes32,bytes32,uint64,uint64)
```*/
        #[inline]
        pub fn match_created(
            match_id_hash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
            one: <Tree::Node as alloy::sol_types::SolType>::RustType,
            two: <Tree::Node as alloy::sol_types::SolType>::RustType,
            left_of_two: <Tree::Node as alloy::sol_types::SolType>::RustType,
            responder_deadline: <Time::Instant as alloy::sol_types::SolType>::RustType,
            eliminable_at: <Time::Instant as alloy::sol_types::SolType>::RustType,
        ) -> Self {
            Self::MatchCreated(MatchCreated {
                matchIdHash: match_id_hash,
                one: one,
                two: two,
                leftOfTwo: left_of_two,
                responderDeadline: responder_deadline,
                eliminableAt: eliminable_at,
            })
        }
        /**Creates a [`MatchDeleted`] event.

```solidity
event MatchDeleted(bytes32,bytes32,bytes32,uint8,uint8)
```*/
        #[inline]
        pub fn match_deleted(
            match_id_hash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
            one: <Tree::Node as alloy::sol_types::SolType>::RustType,
            two: <Tree::Node as alloy::sol_types::SolType>::RustType,
            reason: <MatchDeletionReason as alloy::sol_types::SolType>::RustType,
            winner_commitment: <WinnerCommitment as alloy::sol_types::SolType>::RustType,
        ) -> Self {
            Self::MatchDeleted(MatchDeleted {
                matchIdHash: match_id_hash,
                one: one,
                two: two,
                reason: reason,
                winnerCommitment: winner_commitment,
            })
        }
        /**Creates a [`NewInnerTournament`] event.

```solidity
event NewInnerTournament(bytes32,address,bytes32,bytes32,bytes32,bytes32,(bytes32,uint256,uint64,uint64,uint64,uint8,uint64,uint64),uint256)
```*/
        #[inline]
        pub fn new_inner_tournament(
            match_id_hash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
            child_tournament: alloy::sol_types::private::Address,
            one: <Tree::Node as alloy::sol_types::SolType>::RustType,
            two: <Tree::Node as alloy::sol_types::SolType>::RustType,
            contested_final_state_one: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            contested_final_state_two: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            descriptor: <TournamentDescriptor as alloy::sol_types::SolType>::RustType,
            bond_value: alloy::sol_types::private::primitives::aliases::U256,
        ) -> Self {
            Self::NewInnerTournament(NewInnerTournament {
                matchIdHash: match_id_hash,
                childTournament: child_tournament,
                one: one,
                two: two,
                contestedFinalStateOne: contested_final_state_one,
                contestedFinalStateTwo: contested_final_state_two,
                descriptor: descriptor,
                bondValue: bond_value,
            })
        }
        /**Creates a [`PartialBondRefund`] event.

```solidity
event PartialBondRefund(address,uint256,bool)
```*/
        #[inline]
        pub fn partial_bond_refund(
            recipient: alloy::sol_types::private::Address,
            value: alloy::sol_types::private::primitives::aliases::U256,
            success: bool,
        ) -> Self {
            Self::PartialBondRefund(PartialBondRefund {
                recipient: recipient,
                value: value,
                success: success,
            })
        }
        /**Creates a [`StandingChanged`] event.

```solidity
event StandingChanged(uint256,bytes32,bytes32,uint64,uint64)
```*/
        #[inline]
        pub fn standing_changed(
            match_count: alloy::sol_types::private::primitives::aliases::U256,
            dangling: <Tree::Node as alloy::sol_types::SolType>::RustType,
            parent_commitment: <Tree::Node as alloy::sol_types::SolType>::RustType,
            result_at: <Time::Instant as alloy::sol_types::SolType>::RustType,
            winner_expires_at: <Time::Instant as alloy::sol_types::SolType>::RustType,
        ) -> Self {
            Self::StandingChanged(StandingChanged {
                matchCount: match_count,
                dangling: dangling,
                parentCommitment: parent_commitment,
                resultAt: result_at,
                winnerExpiresAt: winner_expires_at,
            })
        }
    }
    use alloy::contract as alloy_contract;
    /**Creates a new wrapper around an on-chain [`ITournament`](self) contract instance.

See the [wrapper's documentation](`ITournamentInstance`) for more details.*/
    #[inline]
    pub const fn new<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    >(
        address: alloy_sol_types::private::Address,
        __provider: P,
    ) -> ITournamentInstance<P, N> {
        ITournamentInstance::<P, N>::new(address, __provider)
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
        Output = alloy_contract::Result<ITournamentInstance<P, N>>,
    > {
        ITournamentInstance::<P, N>::deploy(__provider)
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
        ITournamentInstance::<P, N>::deploy_builder(__provider)
    }
    /**A [`ITournament`](self) instance.

Contains type-safe methods for interacting with an on-chain instance of the
[`ITournament`](self) contract located at a given `address`, using a given
provider `P`.

If the contract bytecode is available (see the [`sol!`](alloy_sol_types::sol!)
documentation on how to provide it), the `deploy` and `deploy_builder` methods can
be used to deploy a new instance of the contract.

See the [module-level documentation](self) for all the available methods.*/
    #[derive(Clone)]
    pub struct ITournamentInstance<P, N = alloy_contract::private::Ethereum> {
        address: alloy_sol_types::private::Address,
        provider: P,
        _network: ::core::marker::PhantomData<N>,
    }
    #[automatically_derived]
    impl<P, N> ::core::fmt::Debug for ITournamentInstance<P, N> {
        #[inline]
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            f.debug_tuple("ITournamentInstance").field(&self.address).finish()
        }
    }
    /// Instantiation and getters/setters.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > ITournamentInstance<P, N> {
        /**Creates a new wrapper around an on-chain [`ITournament`](self) contract instance.

See the [wrapper's documentation](`ITournamentInstance`) for more details.*/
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
        ) -> alloy_contract::Result<ITournamentInstance<P, N>> {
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
    impl<P: ::core::clone::Clone, N> ITournamentInstance<&P, N> {
        /// Clones the provider and returns a new instance with the cloned provider.
        #[inline]
        pub fn with_cloned_provider(self) -> ITournamentInstance<P, N> {
            ITournamentInstance {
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
    > ITournamentInstance<P, N> {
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
        ///Creates a new call builder for the [`advanceMatch`] function.
        pub fn advanceMatch(
            &self,
            matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
            leftNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
            rightNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
            newLeftNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
            newRightNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
        ) -> alloy_contract::SolCallBuilder<&P, advanceMatchCall, N> {
            self.call_builder(
                &advanceMatchCall {
                    matchId,
                    leftNode,
                    rightNode,
                    newLeftNode,
                    newRightNode,
                },
            )
        }
        ///Creates a new call builder for the [`bisectingMatch`] function.
        pub fn bisectingMatch(
            &self,
            matchIdHash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
        ) -> alloy_contract::SolCallBuilder<&P, bisectingMatchCall, N> {
            self.call_builder(&bisectingMatchCall { matchIdHash })
        }
        ///Creates a new call builder for the [`bondRecovery`] function.
        pub fn bondRecovery(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, bondRecoveryCall, N> {
            self.call_builder(&bondRecoveryCall)
        }
        ///Creates a new call builder for the [`bondValue`] function.
        pub fn bondValue(&self) -> alloy_contract::SolCallBuilder<&P, bondValueCall, N> {
            self.call_builder(&bondValueCall)
        }
        ///Creates a new call builder for the [`classifyMatchTimeout`] function.
        pub fn classifyMatchTimeout(
            &self,
            matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
        ) -> alloy_contract::SolCallBuilder<&P, classifyMatchTimeoutCall, N> {
            self.call_builder(
                &classifyMatchTimeoutCall {
                    matchId,
                },
            )
        }
        ///Creates a new call builder for the [`commitmentStanding`] function.
        pub fn commitmentStanding(
            &self,
            commitmentRoot: <Tree::Node as alloy::sol_types::SolType>::RustType,
        ) -> alloy_contract::SolCallBuilder<&P, commitmentStandingCall, N> {
            self.call_builder(
                &commitmentStandingCall {
                    commitmentRoot,
                },
            )
        }
        ///Creates a new call builder for the [`eliminateInnerTournament`] function.
        pub fn eliminateInnerTournament(
            &self,
            childTournament: alloy::sol_types::private::Address,
        ) -> alloy_contract::SolCallBuilder<&P, eliminateInnerTournamentCall, N> {
            self.call_builder(
                &eliminateInnerTournamentCall {
                    childTournament,
                },
            )
        }
        ///Creates a new call builder for the [`eliminateMatchByTimeout`] function.
        pub fn eliminateMatchByTimeout(
            &self,
            matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
        ) -> alloy_contract::SolCallBuilder<&P, eliminateMatchByTimeoutCall, N> {
            self.call_builder(
                &eliminateMatchByTimeoutCall {
                    matchId,
                },
            )
        }
        ///Creates a new call builder for the [`getCommitmentJoinedCount`] function.
        pub fn getCommitmentJoinedCount(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getCommitmentJoinedCountCall, N> {
            self.call_builder(&getCommitmentJoinedCountCall)
        }
        ///Creates a new call builder for the [`getLeafMatchSealedCount`] function.
        pub fn getLeafMatchSealedCount(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getLeafMatchSealedCountCall, N> {
            self.call_builder(&getLeafMatchSealedCountCall)
        }
        ///Creates a new call builder for the [`getMatchAdvancedCount`] function.
        pub fn getMatchAdvancedCount(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getMatchAdvancedCountCall, N> {
            self.call_builder(&getMatchAdvancedCountCall)
        }
        ///Creates a new call builder for the [`getMatchCreatedCount`] function.
        pub fn getMatchCreatedCount(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getMatchCreatedCountCall, N> {
            self.call_builder(&getMatchCreatedCountCall)
        }
        ///Creates a new call builder for the [`getMatchDeletedCount`] function.
        pub fn getMatchDeletedCount(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getMatchDeletedCountCall, N> {
            self.call_builder(&getMatchDeletedCountCall)
        }
        ///Creates a new call builder for the [`getNewInnerTournamentCount`] function.
        pub fn getNewInnerTournamentCount(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, getNewInnerTournamentCountCall, N> {
            self.call_builder(&getNewInnerTournamentCountCall)
        }
        ///Creates a new call builder for the [`innerResult`] function.
        pub fn innerResult(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, innerResultCall, N> {
            self.call_builder(&innerResultCall)
        }
        ///Creates a new call builder for the [`joinTournament`] function.
        pub fn joinTournament(
            &self,
            finalState: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            proof: alloy::sol_types::private::Vec<
                alloy::sol_types::private::FixedBytes<32>,
            >,
            leftNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
            rightNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
        ) -> alloy_contract::SolCallBuilder<&P, joinTournamentCall, N> {
            self.call_builder(
                &joinTournamentCall {
                    finalState,
                    proof,
                    leftNode,
                    rightNode,
                },
            )
        }
        ///Creates a new call builder for the [`readyToSealMatch`] function.
        pub fn readyToSealMatch(
            &self,
            matchIdHash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
        ) -> alloy_contract::SolCallBuilder<&P, readyToSealMatchCall, N> {
            self.call_builder(
                &readyToSealMatchCall {
                    matchIdHash,
                },
            )
        }
        ///Creates a new call builder for the [`sealInnerMatchAndCreateInnerTournament`] function.
        pub fn sealInnerMatchAndCreateInnerTournament(
            &self,
            matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
            leftLeaf: <Tree::Node as alloy::sol_types::SolType>::RustType,
            rightLeaf: <Tree::Node as alloy::sol_types::SolType>::RustType,
            agreeHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            agreeHashProof: alloy::sol_types::private::Vec<
                alloy::sol_types::private::FixedBytes<32>,
            >,
        ) -> alloy_contract::SolCallBuilder<
            &P,
            sealInnerMatchAndCreateInnerTournamentCall,
            N,
        > {
            self.call_builder(
                &sealInnerMatchAndCreateInnerTournamentCall {
                    matchId,
                    leftLeaf,
                    rightLeaf,
                    agreeHash,
                    agreeHashProof,
                },
            )
        }
        ///Creates a new call builder for the [`sealLeafMatch`] function.
        pub fn sealLeafMatch(
            &self,
            matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
            leftLeaf: <Tree::Node as alloy::sol_types::SolType>::RustType,
            rightLeaf: <Tree::Node as alloy::sol_types::SolType>::RustType,
            agreeHash: <Machine::Hash as alloy::sol_types::SolType>::RustType,
            agreeHashProof: alloy::sol_types::private::Vec<
                alloy::sol_types::private::FixedBytes<32>,
            >,
        ) -> alloy_contract::SolCallBuilder<&P, sealLeafMatchCall, N> {
            self.call_builder(
                &sealLeafMatchCall {
                    matchId,
                    leftLeaf,
                    rightLeaf,
                    agreeHash,
                    agreeHashProof,
                },
            )
        }
        ///Creates a new call builder for the [`sealedMatch`] function.
        pub fn sealedMatch(
            &self,
            matchIdHash: <Match::IdHash as alloy::sol_types::SolType>::RustType,
        ) -> alloy_contract::SolCallBuilder<&P, sealedMatchCall, N> {
            self.call_builder(&sealedMatchCall { matchIdHash })
        }
        ///Creates a new call builder for the [`tournamentDescriptor`] function.
        pub fn tournamentDescriptor(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, tournamentDescriptorCall, N> {
            self.call_builder(&tournamentDescriptorCall)
        }
        ///Creates a new call builder for the [`tournamentStanding`] function.
        pub fn tournamentStanding(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, tournamentStandingCall, N> {
            self.call_builder(&tournamentStandingCall)
        }
        ///Creates a new call builder for the [`tryRecoveringBond`] function.
        pub fn tryRecoveringBond(
            &self,
        ) -> alloy_contract::SolCallBuilder<&P, tryRecoveringBondCall, N> {
            self.call_builder(&tryRecoveringBondCall)
        }
        ///Creates a new call builder for the [`winInnerTournament`] function.
        pub fn winInnerTournament(
            &self,
            childTournament: alloy::sol_types::private::Address,
            leftNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
            rightNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
        ) -> alloy_contract::SolCallBuilder<&P, winInnerTournamentCall, N> {
            self.call_builder(
                &winInnerTournamentCall {
                    childTournament,
                    leftNode,
                    rightNode,
                },
            )
        }
        ///Creates a new call builder for the [`winLeafMatch`] function.
        pub fn winLeafMatch(
            &self,
            matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
            leftNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
            rightNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
            proofs: alloy::sol_types::private::Bytes,
        ) -> alloy_contract::SolCallBuilder<&P, winLeafMatchCall, N> {
            self.call_builder(
                &winLeafMatchCall {
                    matchId,
                    leftNode,
                    rightNode,
                    proofs,
                },
            )
        }
        ///Creates a new call builder for the [`winMatchByTimeout`] function.
        pub fn winMatchByTimeout(
            &self,
            matchId: <Match::Id as alloy::sol_types::SolType>::RustType,
            leftNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
            rightNode: <Tree::Node as alloy::sol_types::SolType>::RustType,
        ) -> alloy_contract::SolCallBuilder<&P, winMatchByTimeoutCall, N> {
            self.call_builder(
                &winMatchByTimeoutCall {
                    matchId,
                    leftNode,
                    rightNode,
                },
            )
        }
    }
    /// Event filters.
    impl<
        P: alloy_contract::private::Provider<N>,
        N: alloy_contract::private::Network,
    > ITournamentInstance<P, N> {
        /// Creates a new event filter using this contract instance's provider and address.
        ///
        /// Note that the type can be any event, not just those defined in this contract.
        /// Prefer using the other methods for building type-safe event filters.
        pub fn event_filter<E: alloy_sol_types::SolEvent>(
            &self,
        ) -> alloy_contract::Event<&P, E, N> {
            alloy_contract::Event::new_sol(&self.provider, &self.address)
        }
        ///Creates a new event filter for the [`BondRecovered`] event.
        pub fn BondRecovered_filter(
            &self,
        ) -> alloy_contract::Event<&P, BondRecovered, N> {
            self.event_filter::<BondRecovered>()
        }
        ///Creates a new event filter for the [`CommitmentJoined`] event.
        pub fn CommitmentJoined_filter(
            &self,
        ) -> alloy_contract::Event<&P, CommitmentJoined, N> {
            self.event_filter::<CommitmentJoined>()
        }
        ///Creates a new event filter for the [`LeafMatchSealed`] event.
        pub fn LeafMatchSealed_filter(
            &self,
        ) -> alloy_contract::Event<&P, LeafMatchSealed, N> {
            self.event_filter::<LeafMatchSealed>()
        }
        ///Creates a new event filter for the [`MatchAdvanced`] event.
        pub fn MatchAdvanced_filter(
            &self,
        ) -> alloy_contract::Event<&P, MatchAdvanced, N> {
            self.event_filter::<MatchAdvanced>()
        }
        ///Creates a new event filter for the [`MatchCreated`] event.
        pub fn MatchCreated_filter(&self) -> alloy_contract::Event<&P, MatchCreated, N> {
            self.event_filter::<MatchCreated>()
        }
        ///Creates a new event filter for the [`MatchDeleted`] event.
        pub fn MatchDeleted_filter(&self) -> alloy_contract::Event<&P, MatchDeleted, N> {
            self.event_filter::<MatchDeleted>()
        }
        ///Creates a new event filter for the [`NewInnerTournament`] event.
        pub fn NewInnerTournament_filter(
            &self,
        ) -> alloy_contract::Event<&P, NewInnerTournament, N> {
            self.event_filter::<NewInnerTournament>()
        }
        ///Creates a new event filter for the [`PartialBondRefund`] event.
        pub fn PartialBondRefund_filter(
            &self,
        ) -> alloy_contract::Event<&P, PartialBondRefund, N> {
            self.event_filter::<PartialBondRefund>()
        }
        ///Creates a new event filter for the [`StandingChanged`] event.
        pub fn StandingChanged_filter(
            &self,
        ) -> alloy_contract::Event<&P, StandingChanged, N> {
            self.event_filter::<StandingChanged>()
        }
    }
}
