// (c) Cartesi and individual authors (see AUTHORS)
// SPDX-License-Identifier: Apache-2.0 (see LICENSE)

//! Hostile inputs against the built image, with the native scheduler as the
//! oracle. Anyone can add an input, the portal relays its caller's bytes, and
//! the sequencer may be Byzantine, so no input may stop the guest: testsi
//! reports a halt, an exception or a rejection as an error, and a step that
//! returns left the guest waiting for the next input. Each step's outputs must
//! be the ones the native scheduler emits for the same input.

use app_core::application::{
    DEVNET_SEQUENCER_ADDRESS, Method, Transfer, WalletApp, WalletConfig, Withdrawal,
};
use canonical_app::SchedulerConfig;
use rollups_types::Erc20Deposit;
use rollups_types::alloy_primitives::{Address, U256, address};
use sequencer_core::application::AppOutput;
use sequencer_core::batch::{Batch, WireUserOp};
use sequencer_core::fee::MAX_EXPONENT;
use sequencer_core::scheduler::{ProcessOutcome, Scheduler, SchedulerInput};
use testsi::{InputBuilder, Machine, TestResult};

use crate::golden::{PinnedOutput, pinned_form};
use crate::{
    INVALID_BATCH_REPORT, TEST_CHAIN_ID, TEST_DAPP_ADDRESS, address_from_signing_key,
    batch_with_frame, batch_with_frame_fee, batch_with_safe_blocks, devnet_machine, input_domain,
    signed_user_op, signed_user_op_with_fee, signing_key,
};

/// The InputBox takes an encoded input of at most 65,536 bytes, which leaves
/// this much payload after the `EvmAdvance` head.
const MAX_PAYLOAD: usize = 65_216;
const INPUT_BOX_LIMIT: usize = 65_536;

/// The image and the native scheduler, fed the same inputs.
struct Twin {
    machine: Machine,
    native: Scheduler<WalletApp>,
    block: usize,
    batch_nonce: u64,
}

impl Twin {
    fn new() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(Self {
            machine: devnet_machine()?,
            native: Scheduler::new(
                WalletApp::new(WalletConfig::devnet()),
                SchedulerConfig::new(DEVNET_SEQUENCER_ADDRESS),
            ),
            block: 10,
            batch_nonce: 0,
        })
    }

    /// One input, at the next block, to both.
    fn feed(&mut self, what: &str, sender: Address, payload: Vec<u8>) -> TestResult {
        self.block += 1;
        let input = InputBuilder::from_address(sender)
            .at_block(self.block)
            .with_payload(&payload);
        let (outputs, reports) = self
            .machine
            .advance_state(input)
            .map_err(|err| format!("{what}: {err}"))?;
        let native = self
            .native
            .process_input(SchedulerInput {
                sender,
                inclusion_block: self.block as u64,
                domain: input_domain(),
                payload,
            })
            .unwrap_or_else(|err| panic!("{what}: the native scheduler failed: {err}"));

        let emitted: Vec<PinnedOutput> = outputs.list().iter().map(pinned_form).collect();
        let expected: Vec<PinnedOutput> = native.outputs.iter().map(native_form).collect();
        assert_eq!(emitted, expected, "{what}");
        let expected_reports: Vec<Vec<u8>> = match native.outcome {
            ProcessOutcome::BatchRejected(_) => vec![INVALID_BATCH_REPORT.to_vec()],
            _ => Vec::new(),
        };
        assert_eq!(reports, expected_reports, "{what}");
        if native.outcome == ProcessOutcome::BatchExecuted {
            self.batch_nonce += 1;
        }
        Ok(())
    }

    fn batch(&mut self, what: &str, batch: &Batch) -> TestResult {
        self.feed(
            what,
            DEVNET_SEQUENCER_ADDRESS,
            ssz::Encode::as_ssz_bytes(batch),
        )
    }

    /// A batch at the expected nonce whose one frame covers every direct so far.
    fn frame(&self, user_ops: Vec<WireUserOp>) -> Batch {
        batch_with_frame(self.batch_nonce, self.block as u64, user_ops)
    }
}

fn native_form(output: &AppOutput) -> PinnedOutput {
    match output {
        AppOutput::Notice(payload) => PinnedOutput::Notice(payload.clone().into()),
        AppOutput::Voucher {
            destination,
            value,
            payload,
        } => PinnedOutput::Voucher {
            destination: *destination,
            value: *value,
            payload: payload.clone().into(),
        },
    }
}

fn deposit(token: Address, sender: Address, value: U256, exec_layer_data: Vec<u8>) -> Vec<u8> {
    Erc20Deposit {
        token,
        sender,
        value,
        exec_layer_data,
    }
    .encode()
}

fn transfer(amount: U256, to: Address) -> Vec<u8> {
    ssz::Encode::as_ssz_bytes(&Method::Transfer(Transfer { amount, to }))
}

#[testsi::test_dapp(kind("hostile"))]
pub fn hostile_inputs_match_the_native_scheduler() -> TestResult {
    let config = WalletConfig::devnet();
    let (portal, token) = (config.erc20_portal_address, config.supported_erc20_token);
    let sequencer = DEVNET_SEQUENCER_ADDRESS;
    let stranger = address!("0x5555555555555555555555555555555555555555");
    let alice_key = signing_key(1);
    let alice = address_from_signing_key(&alice_key);
    let bob = address!("0x8888888888888888888888888888888888888888");
    let mut twin = Twin::new()?;

    let largest = InputBuilder::from_address(stranger)
        .with_payload(&vec![0xff; MAX_PAYLOAD])
        .encode(TEST_CHAIN_ID as usize, U256::ZERO, TEST_DAPP_ADDRESS);
    assert!(largest.len() <= INPUT_BOX_LIMIT && largest.len() + 32 > INPUT_BOX_LIMIT);

    // Anyone can add an input.
    twin.feed("empty direct", stranger, Vec::new())?;
    twin.feed("one-byte direct", stranger, vec![0])?;
    twin.feed("largest direct of ones", stranger, vec![0xff; MAX_PAYLOAD])?;
    twin.feed("largest direct of zeros", stranger, vec![0; MAX_PAYLOAD])?;
    let from_a_stranger = ssz::Encode::as_ssz_bytes(&batch_with_safe_blocks(0, &[1]));
    twin.feed("batch from a stranger", stranger, from_a_stranger)?;

    // The portal relays its caller's token, amount and trailing data.
    twin.feed("empty portal input", portal, Vec::new())?;
    twin.feed("portal input one byte short", portal, vec![0xff; 71])?;
    twin.feed(
        "unsupported token",
        portal,
        deposit(stranger, alice, U256::from(100), Vec::new()),
    )?;
    twin.feed(
        "zero deposit",
        portal,
        deposit(token, bob, U256::ZERO, Vec::new()),
    )?;
    // No real token has this supply; the two sides must still agree.
    for round in ["largest deposit", "largest deposit again"] {
        twin.feed(round, portal, deposit(token, alice, U256::MAX, Vec::new()))?;
    }
    let trailing = vec![0xab; MAX_PAYLOAD - 72];
    twin.feed(
        "deposit with the largest trailing data",
        portal,
        deposit(token, alice, U256::from(1000), trailing),
    )?;

    // A Byzantine sequencer: nothing here is a batch the scheduler accepts.
    twin.feed("empty batch bytes", sequencer, Vec::new())?;
    twin.feed("garbage batch", sequencer, vec![0xff, 0xee, 0xdd])?;
    twin.feed("largest garbage batch", sequencer, vec![0xff; MAX_PAYLOAD])?;
    let drain = ssz::Encode::as_ssz_bytes(&twin.frame(Vec::new()));
    for cut in [1, 8, 11, 12, drain.len() - 1] {
        twin.feed(
            &format!("batch cut at byte {cut}"),
            sequencer,
            drain[..cut].to_vec(),
        )?;
    }
    twin.feed(
        "batch with a trailing byte",
        sequencer,
        [drain.as_slice(), &[0]].concat(),
    )?;
    let offset_past_end = [0_u64.to_le_bytes().as_slice(), &u32::MAX.to_le_bytes()].concat();
    twin.feed(
        "batch whose offset is past its end",
        sequencer,
        offset_past_end,
    )?;
    let wrong_nonce = batch_with_safe_blocks(twin.batch_nonce + 1, &[twin.block as u64]);
    twin.batch("batch at the wrong nonce", &wrong_nonce)?;

    // The queued directs drain in one frame.
    twin.feed("drain", sequencer, drain)?;
    assert_eq!(twin.batch_nonce, 1, "the drain batch ran");

    // A batch the scheduler accepts, whose user ops are hostile.
    let signed = signed_user_op(&alice_key, 0, transfer(U256::from(1), bob));
    let with_signature = |signature: Vec<u8>| WireUserOp {
        signature,
        ..signed.clone()
    };
    let ops = vec![
        with_signature(signed.signature[..64].to_vec()),
        with_signature([signed.signature.as_slice(), &[0]].concat()),
        with_signature(vec![0; 65]),
        signed_user_op(&alice_key, 0, vec![0xff; 7]),
        signed_user_op(&alice_key, 0, transfer(U256::from(1), bob)),
        signed_user_op(&alice_key, 1, transfer(U256::ZERO, stranger)),
        signed_user_op(&alice_key, 2, transfer(U256::MAX, bob)),
        signed_user_op(&alice_key, 7, transfer(U256::from(1), bob)),
        signed_user_op(
            &alice_key,
            2,
            ssz::Encode::as_ssz_bytes(&Method::Withdrawal(Withdrawal {
                amount: U256::from(5),
            })),
        ),
    ];
    let hostile_ops = twin.frame(ops);
    twin.batch("hostile user ops", &hostile_ops)?;

    // The highest fee price the scheduler accepts, paid and unaffordable.
    let rich = signed_user_op_with_fee(&alice_key, 3, u16::MAX, transfer(U256::from(1), bob));
    let poor = signed_user_op_with_fee(&signing_key(2), 0, u16::MAX, transfer(U256::ZERO, bob));
    let at_the_bound = batch_with_frame_fee(
        twin.batch_nonce,
        twin.block as u64,
        MAX_EXPONENT,
        vec![rich, poor],
    );
    twin.batch("frame at the highest fee price", &at_the_bound)?;

    // The largest batch the InputBox carries, each op to an account the
    // wallet has not seen.
    let to_fresh = |i: u32| {
        let to = Address::from_word(U256::from(0x1000 + i).into());
        signed_user_op(&alice_key, 4 + i, transfer(U256::from(1), to))
    };
    let encoded_len =
        |ops: u32| ssz::Encode::as_ssz_bytes(&twin.frame((0..ops).map(to_fresh).collect())).len();
    let (empty, per_op) = (encoded_len(0), encoded_len(1) - encoded_len(0));
    let ops = ((MAX_PAYLOAD - empty) / per_op) as u32;
    let largest = twin.frame((0..ops).map(to_fresh).collect());
    assert!(ssz::Encode::as_ssz_bytes(&largest).len() + per_op > MAX_PAYLOAD);
    twin.batch("largest batch", &largest)?;

    // The guest still serves an ordinary batch.
    let last = signed_user_op(&alice_key, 4 + ops, transfer(U256::from(1), bob));
    let ordinary = twin.frame(vec![last]);
    twin.batch("ordinary transfer", &ordinary)?;
    assert_eq!(twin.batch_nonce, 5, "every well-formed batch ran");
    Ok(())
}
