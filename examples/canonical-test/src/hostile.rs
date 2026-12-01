// (c) Cartesi and individual authors (see AUTHORS)
// SPDX-License-Identifier: Apache-2.0 (see LICENSE)

//! Hostile inputs against the built image, with the native scheduler as the
//! oracle. Anyone can add an input, the portal relays its caller's bytes, and
//! the sequencer may be Byzantine, so no input may stop the guest: testsi
//! reports a halt, an exception or a rejection as an error, and a step that
//! returns left the guest waiting for the next input. Each step's outputs and
//! `scheduler` report must be the ones the native scheduler gives for the same
//! input.

use app_core::application::{
    DEVNET_SEQUENCER_ADDRESS, Method, Transfer, WALLET_SCHEDULER_LIMITS, WalletApp, WalletConfig,
    Withdrawal,
};
use rollups_types::alloy_primitives::{Address, U256, address};
use rollups_types::{ERC20_DEPOSIT_PREFIX_BYTES, Erc20Deposit};
use sequencer_core::application::AppOutput;
use sequencer_core::batch::{Batch, WireUserOp};
use sequencer_core::fee::MAX_EXPONENT;
use sequencer_core::scheduler::{CanonicalRunner, InputOutcome, L1Input};
use testsi::{InputBuilder, Machine, TestResult};

use crate::golden::{PinnedOutput, pinned_form};
use crate::{
    INVALID_BATCH_REPORT, SCHEDULER_INSPECT_QUERY, SchedulerConfig, TEST_CHAIN_ID,
    TEST_DAPP_ADDRESS, address_from_signing_key, batch_with_frame, batch_with_frame_fee,
    batch_with_safe_blocks, devnet_machine, inspect_report, signed_user_op,
    signed_user_op_with_fee, signing_key,
};

/// The InputBox takes an encoded input of at most 65,536 bytes, which leaves
/// this much payload after the `EvmAdvance` head.
const MAX_PAYLOAD: usize = 65_216;
const INPUT_BOX_LIMIT: usize = 65_536;

/// The timestamp of block 0; each block is twelve seconds after the last.
const FIRST_TIMESTAMP: usize = 1_700_000_000;

type Fed = Result<(InputOutcome, usize), Box<dyn std::error::Error + Send + Sync>>;

/// The image and the native scheduler, fed the same inputs.
struct Twin {
    machine: Machine,
    native: CanonicalRunner<WalletApp>,
    block: usize,
    input_index: u64,
    batch_nonce: u64,
}

impl Twin {
    fn new() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(Self {
            machine: devnet_machine()?,
            native: CanonicalRunner::genesis(
                WalletApp::new(WalletConfig::devnet()),
                SchedulerConfig::for_application::<WalletApp>(DEVNET_SEQUENCER_ADDRESS),
            ),
            block: 10,
            input_index: 0,
            batch_nonce: 0,
        })
    }

    /// One input, at the next block, to both. Returns the native outcome and
    /// the number of outputs both emitted.
    fn feed(&mut self, what: &str, sender: Address, payload: Vec<u8>) -> Fed {
        self.block += 1;
        let timestamp = FIRST_TIMESTAMP + 12 * self.block;
        let input = InputBuilder::from_address(sender)
            .at_block(self.block)
            .with_block_timestamp(timestamp)
            .with_payload(&payload);
        let (outputs, reports) = self
            .machine
            .advance_state(input)
            .map_err(|err| format!("{what}: {err}"))?;
        let native = self
            .native
            .process_input(L1Input {
                index: self.input_index,
                sender,
                block: self.block as u64,
                timestamp: timestamp as u64,
                chain_id: TEST_CHAIN_ID,
                app_contract: TEST_DAPP_ADDRESS,
                payload,
            })
            .unwrap_or_else(|err| panic!("{what}: the native scheduler failed: {err:?}"));
        self.input_index += 1;

        let emitted: Vec<PinnedOutput> = outputs.list().iter().map(pinned_form).collect();
        let expected: Vec<PinnedOutput> = native.outputs.iter().map(native_form).collect();
        assert_eq!(emitted, expected, "{what}");
        let expected_reports: Vec<Vec<u8>> = match native.outcome {
            InputOutcome::BatchRejected(_) => vec![INVALID_BATCH_REPORT.to_vec()],
            _ => Vec::new(),
        };
        assert_eq!(reports, expected_reports, "{what}");
        assert_eq!(
            inspect_report(&mut self.machine, SCHEDULER_INSPECT_QUERY)
                .map_err(|err| format!("{what}: {err:?}"))?,
            self.native.export().encode(),
            "{what}: scheduler report"
        );
        if native.outcome == InputOutcome::BatchAccepted {
            self.batch_nonce += 1;
        }
        Ok((native.outcome, emitted.len()))
    }

    /// An input from anyone but the sequencer: queued, silent until drained.
    fn direct(&mut self, what: &str, sender: Address, payload: Vec<u8>) -> TestResult {
        let fed = self.feed(what, sender, payload)?;
        assert_eq!(fed, (InputOutcome::DirectQueued, 0), "{what}");
        Ok(())
    }

    /// A direct over the payload cap: it never joins the queue.
    fn dropped(&mut self, what: &str, sender: Address, payload: Vec<u8>) -> TestResult {
        let fed = self.feed(what, sender, payload)?;
        assert_eq!(fed, (InputOutcome::DirectDropped, 0), "{what}");
        Ok(())
    }

    /// Sequencer bytes the scheduler must refuse.
    fn refused(&mut self, what: &str, payload: Vec<u8>) -> TestResult {
        let (outcome, outputs) = self.feed(what, DEVNET_SEQUENCER_ADDRESS, payload)?;
        assert!(
            matches!(outcome, InputOutcome::BatchRejected(_)) && outputs == 0,
            "{what}: {outcome:?}, {outputs} outputs"
        );
        Ok(())
    }

    /// A batch the scheduler runs, with the number of outputs it must emit.
    fn runs(&mut self, what: &str, batch: &Batch, outputs: usize) -> TestResult {
        let payload = ssz::Encode::as_ssz_bytes(batch);
        let fed = self.feed(what, DEVNET_SEQUENCER_ADDRESS, payload)?;
        assert_eq!(fed, (InputOutcome::BatchAccepted, outputs), "{what}");
        Ok(())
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
    let stranger = address!("0x5555555555555555555555555555555555555555");
    let mallory = address!("0x6666666666666666666666666666666666666666");
    let bob = address!("0x8888888888888888888888888888888888888888");
    let alice_key = signing_key(1);
    let alice = address_from_signing_key(&alice_key);
    let cap = usize::try_from(WALLET_SCHEDULER_LIMITS.max_direct_payload_bytes)
        .expect("the cap fits usize");
    let mut twin = Twin::new()?;

    let largest = InputBuilder::from_address(stranger)
        .with_payload(&vec![0xff; MAX_PAYLOAD])
        .encode(TEST_CHAIN_ID as usize, U256::ZERO, TEST_DAPP_ADDRESS);
    assert!(largest.len() <= INPUT_BOX_LIMIT && largest.len() + 32 > INPUT_BOX_LIMIT);

    // Anyone can add an input.
    twin.direct("empty direct", stranger, Vec::new())?;
    twin.direct("one-byte direct", stranger, vec![0])?;
    twin.direct("direct at the payload cap", stranger, vec![0xff; cap])?;
    // Over the application's payload cap a direct never joins the queue.
    twin.dropped(
        "direct one byte over the cap",
        stranger,
        vec![0xff; cap + 1],
    )?;
    twin.dropped("largest direct of ones", stranger, vec![0xff; MAX_PAYLOAD])?;
    twin.dropped("largest direct of zeros", stranger, vec![0; MAX_PAYLOAD])?;
    let from_a_stranger = ssz::Encode::as_ssz_bytes(&batch_with_safe_blocks(0, &[1]));
    twin.direct("batch from a stranger", stranger, from_a_stranger)?;

    // The portal relays its caller's token, amount and trailing data.
    twin.direct("empty portal input", portal, Vec::new())?;
    twin.direct(
        "portal input one byte short",
        portal,
        vec![0xff; ERC20_DEPOSIT_PREFIX_BYTES - 1],
    )?;
    let unsupported = deposit(stranger, alice, U256::from(100), Vec::new());
    twin.direct("unsupported token", portal, unsupported)?;
    twin.direct(
        "zero deposit",
        portal,
        deposit(token, bob, U256::ZERO, Vec::new()),
    )?;
    // No real token has this supply. The second deposit wraps mallory's
    // balance, and the two sides must still agree.
    for round in ["largest deposit", "largest deposit again"] {
        twin.direct(
            round,
            portal,
            deposit(token, mallory, U256::MAX, Vec::new()),
        )?;
    }
    // The largest deposit the InputBox carries is over the cap, so it never
    // executes and funds nobody.
    let over_cap = deposit(
        token,
        alice,
        U256::from(1) << 200,
        vec![0xab; MAX_PAYLOAD - ERC20_DEPOSIT_PREFIX_BYTES],
    );
    twin.dropped("deposit with the largest trailing data", portal, over_cap)?;
    // Alice's funds, enough for the highest fee price below, with the most
    // trailing data the cap admits.
    let funds = deposit(
        token,
        alice,
        U256::from(1) << 200,
        vec![0xab; cap - ERC20_DEPOSIT_PREFIX_BYTES],
    );
    twin.direct("deposit with the trailing data at the cap", portal, funds)?;

    // A Byzantine sequencer: none of this is a batch the scheduler accepts.
    twin.refused("empty batch bytes", Vec::new())?;
    twin.refused("garbage batch", vec![0xff, 0xee, 0xdd])?;
    twin.refused("largest garbage batch", vec![0xff; MAX_PAYLOAD])?;
    let covering = ssz::Encode::as_ssz_bytes(&twin.frame(Vec::new()));
    for cut in [1, 8, 11, covering.len() - 1] {
        twin.refused(
            &format!("batch cut at byte {cut}"),
            covering[..cut].to_vec(),
        )?;
    }
    twin.refused(
        "batch with a trailing byte",
        [covering.as_slice(), &[0]].concat(),
    )?;
    let offset_past_end = [0_u64.to_le_bytes().as_slice(), &u32::MAX.to_le_bytes()].concat();
    twin.refused("batch whose offset is past its end", offset_past_end)?;
    let ahead = batch_with_safe_blocks(twin.batch_nonce + 1, &[twin.block as u64]);
    twin.refused(
        "batch ahead of the nonce",
        ssz::Encode::as_ssz_bytes(&ahead),
    )?;

    // Cut right after its head, the batch is the empty batch: it runs, drains
    // nothing, and takes the nonce the whole batch was signed for.
    let head = covering[..12].to_vec();
    let fed = twin.feed("batch cut after its head", DEVNET_SEQUENCER_ADDRESS, head)?;
    assert_eq!(fed, (InputOutcome::BatchAccepted, 0));
    twin.refused("batch behind the nonce", covering)?;

    // The queued directs drain in one frame: a notice for the zero deposit,
    // mallory's two and alice's one, and nothing for the rest.
    let drain = twin.frame(Vec::new());
    twin.runs("drain", &drain, 4)?;

    // A batch the scheduler accepts, whose user ops are hostile.
    let signed = signed_user_op(&alice_key, 0, transfer(U256::from(1), bob));
    let with_signature = |signature: Vec<u8>| WireUserOp {
        signature,
        ..signed.clone()
    };
    let withdrawal = ssz::Encode::as_ssz_bytes(&Method::Withdrawal(Withdrawal {
        amount: U256::from(5),
    }));
    let ops = vec![
        // Not signatures: dropped.
        with_signature(signed.signature[..64].to_vec()),
        with_signature([signed.signature.as_slice(), &[0]].concat()),
        with_signature(vec![0; 65]),
        // Not a method: takes nonce 0 and does nothing.
        signed_user_op(&alice_key, 0, vec![0xff; 7]),
        // Nonce 0 again: invalid.
        signed_user_op(&alice_key, 0, transfer(U256::from(1), bob)),
        // Nothing, to an account the wallet has not seen: a notice.
        signed_user_op(&alice_key, 1, transfer(U256::ZERO, stranger)),
        // More than alice has: takes nonce 2 and moves nothing.
        signed_user_op(&alice_key, 2, transfer(U256::MAX, bob)),
        // A nonce ahead: invalid.
        signed_user_op(&alice_key, 7, transfer(U256::from(1), bob)),
        // A withdrawal: a voucher.
        signed_user_op(&alice_key, 3, withdrawal),
    ];
    let hostile_ops = twin.frame(ops);
    twin.runs("hostile user ops", &hostile_ops, 2)?;

    // The highest fee price the scheduler accepts: alice pays it. An account
    // with nothing pays what it has, and its op runs all the same.
    let paid = signed_user_op_with_fee(&alice_key, 4, u16::MAX, transfer(U256::from(1), bob));
    let unpaid = signed_user_op_with_fee(&signing_key(2), 0, u16::MAX, transfer(U256::ZERO, bob));
    let at_the_bound = batch_with_frame_fee(
        twin.batch_nonce,
        twin.block as u64,
        MAX_EXPONENT,
        vec![paid, unpaid],
    );
    twin.runs("frame at the highest fee price", &at_the_bound, 2)?;

    // The largest batch the InputBox carries: every op is a transfer to an
    // account the wallet has not seen, and every one emits its notice.
    let to_fresh = |i: u32| {
        let to = Address::from_word(U256::from(0x1000 + i).into());
        signed_user_op(&alice_key, 5 + i, transfer(U256::from(1), to))
    };
    let encoded_len =
        |ops: u32| ssz::Encode::as_ssz_bytes(&twin.frame((0..ops).map(to_fresh).collect())).len();
    let (empty, per_op) = (encoded_len(0), encoded_len(1) - encoded_len(0));
    let ops = ((MAX_PAYLOAD - empty) / per_op) as u32;
    let largest = twin.frame((0..ops).map(to_fresh).collect());
    assert!(ssz::Encode::as_ssz_bytes(&largest).len() + per_op > MAX_PAYLOAD);
    twin.runs("largest batch", &largest, ops as usize)?;

    // The guest still serves an ordinary batch.
    let last = signed_user_op(&alice_key, 5 + ops, transfer(U256::from(1), bob));
    let ordinary = twin.frame(vec![last]);
    twin.runs("ordinary transfer", &ordinary, 1)?;
    assert_eq!(twin.batch_nonce, 6, "every well-formed batch ran");
    Ok(())
}
