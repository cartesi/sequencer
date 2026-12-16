# The node's tests

This document describes the node's tests in this repository: the unit and
toy-spec tests, the real-machine tests (`sling/node/tests/engine_machine.rs`),
the node's in-crate harness (`sling/node/src/harness/`, `just sling
test-harness`), which drives the node's own workers tick by tick against a
deterministic Anvil, and the end-to-end test (`sling/e2e/`, `just sling
test-e2e`), which starts the built node as a process against the same Anvil
and judges it from outside.

Until the node left cartesi/dave it had an end-to-end suite there: a second
client, written in Lua, that attacked the node process with dishonest
players through whole disputes on a devnet. Neither the client nor its
scenarios were brought to this repository. The end-to-end test here and
the harness's disputes in an epoch with inputs took over part of what they
covered; the rest is listed under
[Known coverage gaps](#known-coverage-gaps).

`cargo test --workspace` (the root `just test`) leaves ignored the node's tests
that need a chain, run real machines for minutes, need the network, or need
Docker. Each ignored test names the recipe of `sling/justfile` that runs it,
and they need what `just sling setup` prepares: the stock test programs and
both devnet states. `just sling doctor` checks that those are there and are
the pinned ones, and that `LIBCARTESI_PATH` names the emulator's library;
the recipes that load a program or a state run it first, so a checkout that
is behind its pins after a pull stops there and names the fix. CI
(`.github/workflows/ci.yml`) runs every test recipe but `test-live-rpc`, in
three jobs side by side, each after `just sling setup` and one for each
thing the recipes build. `sling-engine` builds the engine's test binary and
runs `just sling test-computation-hash-corpus-cli`, `just sling
test-reference-cli-goldens`, `just sling test-engine-machine` and `just
sling test-computation-hash-corpus-node`. `sling-harness` builds the
library's and runs `just sling test-kms` and `just sling test-harness`.
`sling-e2e` builds the node's release binary and runs `just sling test-e2e`
on it. They are three jobs because in one, in a row, they took 32 minutes
on GitHub's runner, 12 of them in the harness, which runs one test at a
time. `just sling test-kms` is the only Rust test that needs Docker; it
first checks that Docker answers (`sling/ensure-docker.sh`), because the
test's container fails confusingly under a sleeping Docker Desktop, which
the check wakes on macOS and names elsewhere.

## What each layer establishes

- The node's computation: correct hashes and proofs, built in time with
  bounded memory and disk, in two regimes. Eager: the runner executes an
  open epoch, samples at the root stride, folds window roots and keeps
  snapshots. Lazy: a dispute positions from snapshots and builds quartets,
  leaves and proofs. Unit and toy-spec tests, the real-machine
  differentials and goldens (`tests/engine_machine.rs`) and the work counts
  cover it; the node-versus-emulator recipe measures time, RSS and disk.
- The node's workers against a chain: the in-crate anvil harness
  (`src/harness/`, `just sling test-harness`): the sender, the epoch
  lifecycle (settle, stage, cleanup, bond recovery), the Hero against
  adversaries, restarts and timeouts, with the test owning the clock. The
  adversary is the tail adversary (glossary). Most of its disputes run on
  an empty epoch, where every build is one idle span; five run in an epoch
  with inputs and leave the node's commitment where the machine works, and
  two more run in epochs that start where another left the machine
  (the scenario inventory). The chain is anvil
  loaded with a devnet state of the rollups-contracts release
  (`state.json`, which `just sling setup` unpacks under
  `sequencer/tests/.deps/`): the one with PRT's three-level test table,
  which the sequencer's tests use too, for every test but one dispute,
  which runs on the one with PRT's production table. Each
  test deploys one application on it through the release's
  `DaveAppFactory` (`src/blockchain_reader/test_utils.rs`). Anvil is
  started with `--enable-tx-gas-limit`, here and in the end-to-end crate:
  it then refuses a transaction whose gas limit is above 2^24, as a chain
  does since Osaka (EIP-7825). Anvil 1.10.1 knows the rule and leaves it
  off unless asked. `the_test_chain_refuses_a_limit_over_the_cap`
  (`src/provider.rs`) holds that this chain takes a limit of exactly the
  node's cap and refuses one gas more.
- The node against real providers: `tests/live_rpc.rs`
  (`just sling test-live-rpc`, with provider URLs in the environment)
  fetches a busy contract's logs over one ingestion chunk and twelve
  maximum-size inputs on Sepolia, and requires every provider to return the
  same complete set. It spends their quota, so it stays out of CI; run it
  after changing how the node fetches logs or after an alloy bump.
- The node as a process: the end-to-end test starts the built binary as an
  operator does and plays one scenario against it
  ([The end-to-end test](#the-end-to-end-test)). `tests/stop_signal.rs`
  checks that SIGTERM and SIGINT resolve the node's stop-signal listener.

No layer holds everything. What each one misses, and what only one of them
holds, is under [Known blind spots, by layer](#known-blind-spots-by-layer).

## The end-to-end test

`sling/e2e/` holds two tests (`tests/dispute.rs`, `just sling test-e2e`):
`the_node_settles_an_epoch_and_wins_a_dispute`, which most of this section
describes, and `the_node_settles_two_epochs_on_the_production_table`,
described at its end. They are tests of the program that ships: the binary,
its arguments and environment, its process, and the wiring from its store
to a transaction. What a proof must contain is judged below them, by the
engine's tests and the harness.

The crate links no code of the node, of the machine bindings or of the
sequencer, and the recipe checks that before the test runs. It knows the
node by its command line, its exit status and its log, and the contracts by
the bindings of the pinned rollups-contracts release. So a mistake the node
shares with its own harness does not pass here for that reason.

The scenario runs on Anvil over the devnet state, with one application on
the `echo` program whose only sentry is the node:

1. Epoch 0, which holds no input, settles with the node's claim alone.
2. Epoch 1 opens with an input of the largest size the InputBox takes. An
   opponent joins its root tournament and plays the dispute down to the
   leaf tournament, where the node wins the match with a step proof.
3. During the dispute the node is stopped once with SIGTERM and killed once
   with SIGKILL while a transaction of its own waits in the pool. Each time
   it starts again over the same data directory. Five small inputs arrive
   in the meantime.
4. The node wins each tournament back up to the root, settles the epoch
   and takes its bonds back.
5. Epoch 2, which holds the five inputs, settles with the node's claim
   alone.

The test then requires, from the chain: no reverted transaction of any key;
one tournament per level; the match at every level sealed by the node; the
leaf match ended by a step proof and each match above it by its child
tournament, none by timeout; the leaf match sealed at position zero; a
proof larger than the input; the root won by the node's commitment; epoch 2
starting at the state the node claimed and holding the five inputs; epoch 3
starting at the state the node claimed for epoch 2; and, for the three
epochs, the node's sentry claim and that state staged. From the emulator,
for each of the three epochs: the state the node claimed at the epoch's end
and the commitment it posted to the epoch's root tournament are the ones
`cartesi-machine` computes (`src/chain.rs`, `emulator_epoch`). The command
line starts each epoch on the machine it stored at the end of the one
before, the template for epoch 0, takes the epoch's inputs as the InputBox
emitted them, and samples the machine at the root's stride, which the test
reads from the root tournament. It reads the chain and never the node's
data directory, so both hashes come from a computation the node did not
make, and epoch 2's inputs are the ones the node took in around its stop
and its kill. From the
process: exit status 0 on each SIGTERM. From the log: no WARN or ERROR
line but one. On Linux the node warns at every start that its data
directory is not on XFS, which a temporary directory is not; that line is
about where the test put the node, and `src/node.rs` lets it through.

The opponent (`src/opponent.rs`) holds no machine. It commits to a tree
whose every leaf is the same wrong hash, which takes only the tournament's
heights, read from the chain. Such a commitment differs from an honest one
at the first leaf of every level, so each match ends at position zero and
the step proved is the epoch's first: the one that delivers the
maximum-size input, the largest proof the node sends. That is also the
opponent's limit. It cannot be aimed, so this test disputes no other
transition; the harness does (the scenario inventory). A match is sealed
by the first commitment to join where the tournament's height is odd and
by the second where it is even, and the opponent joins each tournament in
the order that leaves the seal to the node.

The test paces the chain itself: Anvil mines only when asked, one block
every 250 ms, and the node polls every second. A response in a match is
free for 25 blocks on the devnet's tournament table, so the node answers
with blocks to spare. The run takes about three minutes on a laptop with
either build. The one wait the test does not pace is the node's start: a
minute at most until the node logs that it listens for stop signals. Before
that line the node copies the template and rebuilds the copy's hash tree on
every processor, under a second on a free machine; where the processors are
many and starved it can take the minute, and the failure then prints the
end of the node's log.

CI runs the test on the release build, since the claim is about what
ships, and the release workflow runs it once more on each architecture, on
the binary taken back out of the archive it is about to publish: there the
released file is a file a test ran, and on arm64 it is the only run of a
machine by that build. Besides what `just sling setup` prepares and Anvil, the
test needs the `cartesi-machine` command line, which hashes the template
for the deployment and computes the states and the commitments the node's
are compared with (`CARTESI_MACHINE_CLI` names another), and the recipe's
check of the crate's dependencies needs `jq`.

What the comparison of commitments adds, and what it does not. A root
commitment is the tree over the machine's state at every sample of the
root's stride, through the whole epoch. Equal roots mean the node and the
emulator agree on the state after every input, not only after the last; on
which leaf holds which sample; on the padding once the machine yields and
after the last input; and on the fold of all of it into one hash. They
also agree on the states sampled while the machine works on an input, where
its run is longer than a stride. On this table a stride is 2^24 machine
cycles: `echo` answers a small input in about 2.2 million, so a small
input's window is one hash repeated, and answers the maximum-size input in
about 34 million, so two samples fall inside that run. What the machine
does between two samples is in no root, and neither are the levels under
the root, which the node builds only in a dispute: the engine's tests hold
those (Known blind spots, by layer).

What it does not judge. The chain checks one step of the node's
computation and the emulator the root of each epoch; the levels under the
root only have to agree with themselves and with that one step. The
dispute runs on the three-level test table, not on
the two-level one of a production deployment, which gets the second test
and no dispute by the built node: the harness plays one under it, with the
node's workers (the scenario inventory). The stops come at two chosen
moments, not at random ones,
and none comes at startup or while the runner works through a batch of
inputs.

What the dispute is here for: the build that ships disputing, whole, once.
The binary, its store and its transactions carry one dispute from the root
down to a step proof and back up. On arm64 no other automated run
disputes: every CI job runs on amd64, and of the node's tests the release
workflow runs this one alone. The dispute is not here to judge how the
node plays. The opponent answers every move in time and can lose only at
position zero, so the node never claims a win by timeout (the test
requires that it sent none) and never proves a closing slot. A node that
could do neither would pass this test. The harness holds both:
`a_silent_joiner_loses_by_timeout` and
`the_longer_clock_wins_a_sealed_leaf_by_timeout` for the first, its
closing-slot disputes and its witness tests (the scenario inventory) for
the second.

On the production table. The second test starts the built node on the
release's other devnet state, which carries the table PRT deploys to a live
network: two levels, strides 2^38 and 2^0, heights 54 and 38. It reads the
root's stride, height and allowance from the chain and requires PRT's
values. The node then settles the empty epoch 0 and an epoch 1 that holds
a maximum-size input and a small one, nobody disputing. Each claimed state
and each posted commitment is compared with the emulator's, as in the
first test; the node stops with status 0, and its log holds no line an
operator would have to read. This holds that the node's validator accepts
the table as deployed, that the deployed tournament accepts a commitment
the node built at the root's stride, and that the commitment is the
emulator's. Here a stride is 2^18 machine cycles, so about 130 samples
fall inside the run of the maximum-size input and about 8 inside the
small one's, each a different state: the comparison of epoch 1 is the one
place where a chain test holds how the runner folds the distinct runs of a
window, in an epoch's first window and in a later one. A runner made to
write a wrong hash for the first run of such a window passed this test
before it compared commitments, and fails it now. The clocks are the ones
PRT gives a devnet, not a live network's: a root stays open 8,400 blocks,
which the test mines in one call. Nothing is disputed here, so the built
node never builds the table's second level against a chain; the harness's
dispute under this table does, with the node's workers (the scenario
inventory). The test takes about 11 s and runs beside the first.

The node pins its reads by block hash and fails closed: a tick whose
reads disagree is given up and retried at the next, with a WARN line
(`... failed, retrying next tick`), and this test fails on that line. So
the test needs an Anvil that answers a pinned call from the pinned block.
Anvil 1.5.1 did not: it answered a call pinned to the current head from
its live state, so while it mined a block a call pinned to block H could
get the state of H + 1, and a run could fail on Anvil alone. The harness
was not exposed, because there the test mines between ticks. The measure
is a call pinned by block hash while one transaction is mined, compared
with the same call repeated afterwards: 48 to 96 of 200 rounds had a
wrong answer on 1.5.1, over four runs, and none of 800 on 1.10.1, the
pinned version. Measure a later version the same way before the pin
moves to it.

## `tests/engine_machine.rs` and the reference command line

The reference implementation, the pinned `cartesi-machine` CLI, is checked
against the node's runner, leaves and the release corpus
(`sling/node/tests/engine_machine.rs`, `just sling
test-reference-cli-goldens`). Those tests identify the CLI by its
`--version` line, which cannot tell a release from its pre-releases (the
v0.23.0-test3 tag reported 0.23.0-test2, and v0.22.0's pre-releases, some
with another uarch, reported the release's) or from an unreleased
upstream build, so they need its package digest (the backlog).
Where the CLI disagrees with the step it is no reference (computation-hash.md,
Where implementations must agree).

`runner_settles_the_reference_root`
(`sling/node/tests/engine_machine.rs`) checks the production
runner's settled root against checked-in answers of the release CLI under
both tables (the root samples every 2^(stride - 20) big cycles; at 2^18
samples fall inside yield's rejected inputs, so the revert shows), and
`leaf_commitments_match_the_reference_cli` checks stride-0 leaf commitments
(dense spans, yields, reverts) against the CLI's uarch cycle computation
hashes at periods 7 and 8. The node builds tall leaves (two-level only)
with the emulator's collector, as the CLI does, so those leaves and the
corpus's are also built with the node's stepped reference,
`bulk_and_stepped_leaf_runs_agree`
compares the two per big cycle, and `uarch_bundles_reduce_to_the_unbundled_leaves`
ties the collector's bundling to the node's Merkle assembly. The toy spec
(`engine/spec.rs`), a literal oracle at every position of tiny structures,
mitigates from the other side. No second implementation of the commitment
checks the node's epoch by epoch.

## Against unreleased contracts

The node takes two things from one release of cartesi/rollups-contracts: the
`cartesi-rollups-contracts` crate, which carries every contract interface
the node calls, PRT's included, and the devnet state its tests load. To try
the node against a PRT or a `DaveConsensus` that no release carries, give it
both from a rollups-contracts tree that has the change. For a change in PRT
that tree first points its PRT dependency at the commit (cartesi/dave,
`docs/build-system.md`, A change that crosses the pin). If the change adds
or renames an interface the node calls, as `ICartesiStateTransition` was
added, the interface also goes in `PUBLIC_CONTRACTS` in that tree's
`Makefile`: `make rust-bindings` binds only the contracts listed there. Two
ways are known to work. Both are steps by hand: there is no tool and no CI
job for them.

From a clone, before any tag:

1. In the rollups-contracts clone, `make rust-bindings` writes the crate
   under `out/bindings`, and `make release-artifacts` writes the two
   archives under `dist/`, each under its asset's name: it builds the
   devnet with PRT's production table and packs its `state.json` and
   `deployments/31337`, then does the same with PRT's three-level test
   table, the state the tests load. The two devnets write the same files
   (`make devnet`, `make devnet-three-level`), so a clone holds the last
   one built and each is packed before the next is built. The packing
   needs GNU tar. Build with the Foundry version this repository pins
   (`FOUNDRY_VERSION` in `toolchain-pins.env`): a state loads only in the
   Anvil version that wrote it, the archive's name carries that version,
   and Forge's version decides how the crate spells a Solidity enum.
2. Here, a `[patch.crates-io]` entry in the root `Cargo.toml` names a copy
   of that crate, and the requirement there asks for the version the crate
   declares. A copy inside this tree also goes in the workspace's
   `exclude`. A patch applies only in the workspace that writes it, so the
   consumer manifest that `sequencer/c-application-smoke.sh` writes needs
   the same entry.
3. In the root `justfile`, point `root_anvil_dump_dir` at the directory
   that holds the two archives and pin their SHA-256 (`anvil_dump_sha256`
   for the three-level one, `production_anvil_dump_sha256` for the other).
   `just sling setup` then replaces the archives and the unpacked
   states of the same names under `sequencer/tests/.deps`, where the tests
   look.
4. Run `cargo test -p cartesi-sling-node`, `just sling test-harness` and
   `just sling test-e2e`. The node's tests read every address from
   `deployments/31337`; the sequencer's tests and the example hold some as
   constants, and their gates fail where one moved.

From a pre-release tag of rollups-contracts: the tag publishes the crate,
the Soldeer package and the devnet states, and the node moves to it as to
any release. That is `ROLLUPS_CONTRACTS_VERSION` in `toolchain-pins.env`,
the requirement in the root `Cargo.toml` with `Cargo.lock` (`cargo update
-p cartesi-rollups-contracts`), the two archives' hashes in the root
`justfile`, and the versioned names in the test sources that
`scripts/verify-toolchain-pins.sh` lists.

The first way costs no release, and its addresses are a release's only if
the release builds the same bytes; the second gives what a consumer can
pin. This repository never lands on the first: a patch entry is for a
branch.

## Scenario inventory

Machine programs (`machine/test-programs/`): `echo` (accepts and rejects
inputs) and `yield` (awaits each input with `RX_ACCEPTED`, then rejects it
with `RX_REJECTED`). The explicit `stress` image belongs to the Rust
measurement workflow.

Lifecycle, dispute, garbage-collection, restart, multi-sybil and
sealed-leaf timeout scenarios run in the node's in-crate harness
(`sling/node/src/harness/`, `just sling test-harness`), where the
test owns the chain's clock; a maximum-size input and the node's witnesses
at every transition shape are checked there against the deployed contracts
(`harness/witnesses.rs`). Five disputes there run in an epoch with inputs
(`harness/tests.rs`, the tests named `the_node_wins_at_*`): the adversary
leaves the node's commitment at a step in the middle of the guest's work
on an input, at the closing slot of that big cycle, at the delivery of a
maximum-size first input, at the delivery of the second input, and, on the
`yield` program, at the closing slot that reverts a rejected input. Each
requires the leaf match to be sealed at exactly that transition and won by
the node's proof. One more test disputes two epochs in a row
(`the_node_wins_in_epochs_that_do_not_start_on_the_template`). Epoch 1
settles over an input, so epoch 2 does not start on the template, and the
node wins there at the delivery of the second input, positioning from the
epoch's own start. Epoch 3 starts where that dispute left the machine; the
runner, at a snapshot gap of 2, stores a machine after its second input,
and the node wins at the delivery of the fourth, positioning from that
stored machine. What a dispute reads from the store is keyed by epoch: the
epoch's start, the machines stored inside it, the inputs it feeds, and the
nodes it caches. In every other dispute here one epoch alone holds inputs
and one dispute alone runs on a store, so a read that dropped the epoch
would still get the right answer. Tried: with a dispute's read of an
input made to ignore the epoch, the harness's six other disputes won by a
proof pass and this test fails.

One dispute runs under PRT's production table
(`the_node_wins_a_leaf_match_under_the_production_table`), on the
release's other devnet state. The deployed contracts open the node's
proof of a leaf of that table's second level, 38 high, at a position
above 2^32, when the node seals the leaf match; the node then wins by its
step proof and settles once the test has mined past that table's clocks.
Where the adversary leaves decides what the contracts can refuse. Idle big
cycles all have one root, so the proof of a leaf in an idle stretch joins
equal subtrees from height 20 up, and a sibling on the wrong side gives
the same root: in an empty epoch the contracts judge the leaf's position
below 2^20 and nothing above. So a guest made for the test
(`src/test_machine.rs`) works for the first big cycle of epoch 1, and the
adversary leaves 2^13 big cycles later. The sibling at height 33 then
holds the cycle the guest worked in, and the contracts take the proof only
with it on the left and the four above it on the right; from height 20 to
32 the subtrees are still equal. Tried: with the node made to prove the
leaf 2^33 below and its own check of the proof taken out, the contracts
refuse the seal and this test fails, while the same dispute on the empty
epoch passes. A guest that works across such a leaf is out of a test's
reach: the leaf spans 2^18 big cycles, and joining one whose every cycle
works took the node about 26 minutes (`measurements/node-vs-emulator.md`).

The start from the last settled
state runs there too (`harness/settled_start.rs`): a node seeded from
another node's snapshot of a sealed epoch's start settles that epoch and
never takes an earlier one, an unsettled state seeds nothing, and a restart
reads no image. A second node, on another key and a fresh directory, settles
an epoch whose root the first node won and then left: it stages and accepts
without joining, after the staging period when one is set
(`harness/tests.rs`,
`a_second_node_settles_the_epoch_the_first_won_and_left` and
`a_second_node_waits_out_the_staging_period_of_the_epoch_the_first_won`).

Targeted kills at the join, mid-bisection and around acceptance are the
in-crate harness's `restart_after_*` tests, which restart the workers
deterministically instead of signalling; a kill mid-build is
`restarted_source_resumes_a_half_built_level` (`tests/engine_machine.rs`),
and a tall build killed mid-way is
`a_tall_build_resumes_after_its_stored_spans` there. Mid-batch atomicity
rests on the storage tests' injected failures.

The foreclosure tests pin continued defense and paid bond recovery before
terminal exit, including a foreclosure during a live match and a restart.
A sentry's claim is pinned to leave in the wave of its root join, behind the
join, and to be on chain while the dispute runs; a sentry foreclosed before
it could vote plans no claim and still defends; and a claim whose block a
reorg of the tip drops is cast again.
A foreclosure that is not yet finalized does not stop the node.
A halted guest's true commitment defeats a malicious claimant through a real
leaf proof across restarts, then remains unstaged.
A guest with an unknown automatic notification and an oversized accepted-yield
declaration still stages its committed state through the contracts.
The timeout boundaries of a sealed leaf match are observed from the node's
side: the longer clock wins from the short deadline on, and both sides are
eliminated from the long deadline on, with the node claiming each in the
next block (`the_longer_clock_wins_a_sealed_leaf_by_timeout`,
`both_clocks_expire_on_a_sealed_leaf`). The contract's phase table is in
cartesi/dave, `docs/dispute-game.md`.

The idle churn ustep (the first slot of an idle big cycle: the interpreter
noticing the machine is yielded) is where the node-harness disputes built on
`idle_tail` diverge, at position zero of level 1 and of the leaf
tournament, and several of them require the node's `winLeafMatch` there to
mine.

The full revert restore is replayed on the deployed step at the closing slot
of the big cycle in which the yield program, which rejects every input,
yields (`harness/witnesses.rs`,
`the_deployed_step_accepts_the_revert_closing_slot`), and a dispute is won
on that slot (`harness/tests.rs`,
`the_node_wins_at_the_closing_slot_that_reverts_a_rejected_input`). A
maximum-size input's opening is replayed on the deployed step too
(`harness/witnesses.rs`), and disputed both in the harness and in the
end-to-end test. No
node-against-chain run reaches the input cap: the cap is the emulator's
compile-time constant in the contract and the node alike, so a run at a
small cap needs a devnet and builds of its own.
The capacity boundaries are pinned below that: sealing at the cap in
cartesi/rollups-contracts' Foundry tests of the consensus (its capacity test
and lifecycle schedules), the opening of the last input slot and the last
stride (the epoch's last counter, 2^92 - 1) by cartesi/dave's
`TournamentStateTransitionExtremesFfi.t.sol`, and at toy scale by the node's
engine toy, which proves every index of a full epoch
(`dispute_proofs_match_reference_at_every_index`, `engine/spec.rs`).

The node's two-level paths (tall leaves, two-level roots) are tested in
`engine_machine` and the engine spec, and one harness dispute takes a tall
leaf's proof to the deployed contracts
(`the_node_wins_a_leaf_match_under_the_production_table`).

## Known coverage gaps

Recorded here so that none is taken for covered; unverified claims - check
before relying on them. The backlog
([`docs/review/register.md`](../../docs/review/register.md), Sling node)
holds the work that is agreed for some of them.

What the Lua end-to-end suite covered in cartesi/dave and no test here
does:

- Kills of the node's process at moments nobody chose, at startup and
  while it works through a batch of inputs among them, with the resumed
  node compared with one never killed. The end-to-end test stops the
  process twice, at chosen moments of a dispute; the harness's
  `restart_after_*` tests restart the workers at chosen points of the
  protocol; and mid-batch atomicity rests on the storage tests' injected
  failures.
- An opponent that shares no code with the node, aimed at a transition of
  its choice, and the contract refusing that opponent's own invalid proof.
  The end-to-end test's opponent shares no code but only ever loses at the
  epoch's first transition, and sends no proof; the harness's adversary,
  which can be aimed, is the node's Hero over a corrupted source.
- A second implementation's commitment compared with the node's at every
  level of a dispute. The end-to-end test compares each epoch's final
  state and root commitment with the emulator's command line; the
  commitments the node posts under the root, in a dispute, are compared
  with nothing outside the node on a chain.
- Disputed epochs in a row with the built node. cartesi/dave's scenarios
  disputed epochs in a row, the later ones from the state the earlier
  left, at a small snapshot gap. The harness does that with the node's
  workers (`the_node_wins_in_epochs_that_do_not_start_on_the_template`,
  at a gap of 2). The end-to-end test, the one run of the binary that
  ships, disputes one epoch, which starts on the template and holds one
  input.

Other gaps:

- A node-against-chain run that reaches the input cap (see above: the cap
  is a compile-time constant on every side; sealing at it, the last-slot
  opening and the last stride are pinned in Foundry and the engine toy).
- Provider misbehavior: RPC errors, long-range log splits, throttling.
- A node that is right and slow. No test fails because an answer came
  late. In the harness the test mines the blocks and runs each pass of
  the workers itself, so the chain's clock waits for the node. The end-to-end
  test mines four blocks a second against a response that is free for 25
  blocks, about six seconds, with the node polling every second. That
  the node answers in time under a live network's clocks is an
  assumption of these tests: `just sling measure-node-vs-emulator` times
  the node's work, and nothing here fails on the result.
- Multiple honest nodes defending the same epoch concurrently.
- A dispute under PRT's production table by the built node, or over a
  guest that works. The release's second devnet state carries the table as
  PRT deploys it, with a devnet's clocks. The end-to-end crate's second
  test settles two undisputed epochs on it: the node reads the table from
  the deployment at its startup, and the deployed tournament opens the
  node's proof at the root's height. The harness plays one dispute on it
  with the node's workers
  (`the_node_wins_a_leaf_match_under_the_production_table`, the scenario
  inventory), where the deployed tournament opens the node's proofs at the
  second level's height. The guest there works for one big cycle, so the
  contracts tell the sides of the leaf's proof apart below height 20 and
  from 33 up, and not between. No chain here has a live network's clocks.
  The node's other tests know the table as rows typed into them
  (`TournamentGeometry::two_level`) and check what the node builds under
  it with the node's own code.
- A full-stack run: a withdrawal on the example application, settled by
  the node and its voucher executed on chain (the backlog says what it
  needs).
- The node as a process with the AWS KMS signer, or with a separate submit
  endpoint. The end-to-end test starts it with the `pk` signer and one
  endpoint; the KMS signer has a test of its own (`just sling test-kms`).

## Lessons that outlive the deleted suites

Correctness weight belongs in the fastest layer that can carry it, and a
suite outside every loop rots. Keep the oracle doctrine (the node is
the subject, never the source) and fixtures regenerated only after review.
An epoch's input boundary
is the InputBox count at the accept transaction's block, so assert on content,
never on which epoch an input lands in, unless the test controls input timing
against settlement.

Diagnosis disciplines the incidents taught:

- A test process that spawns children must not hold machines on other
  threads. A machine locks its backing files (the emulator's sources have
  the lock from v0.20.0 on), a child inherits every open file until its
  exec (close-on-exec only ends the window), and a lock lives as long as
  any copy of its descriptor. A store or a close on one thread, then the
  next lock of the same file, was refused ("unable to lock backing file
  ...: Resource temporarily unavailable") when another test spawned anvil
  in between: three of five harness runs on one tree. `just sling
  test-harness` therefore runs one test at a time. The node itself spawns
  nothing. What would let `--test-threads 1` go: the emulator closes a
  locked file without unlocking it, and with `flock(fd, LOCK_UN)` before
  each close a child's copy holds no lock. On a v0.23.0 rebuilt with that
  change, on macOS, ten harness runs on four threads met no refusal beside
  a thread that spawned children without pause, where eight of ten did on
  the release. Until an emulator release has the unlock, the flag stays.
- When independent processes freeze and resume in lockstep, check
  `pmset -g log` before blaming software: an unattended macOS run dies of
  idle sleep, not bugs.
- When the slowest test is mysteriously slow, suspect the product
  before the test; remeasure before optimizing anything.
- Pinned reads trade tail freshness for consistency, and the price is
  that the provider must serve a seconds-old block: degrade to retry,
  never to death. Consensus asserts stay fatal.

## Known blind spots, by layer

- The inside of a commitment under the root's stride is held by the
  engine's tests on real machines (`just sling test-engine-machine`) and
  by nothing else. The harness's chain opens one step of a dispute, and
  the end-to-end test's emulator gives each epoch's root, which is built
  from the states at the root's stride. So a commitment of a lower level
  that is wrong between two of those states passes both: every path of
  the node sees the same wrong value. The tests that see it are
  `leaf_commitments_match_the_reference_cli`,
  `bulk_and_stepped_leaf_runs_agree`,
  `dispute_source_matches_a_scratch_tree` and
  `a_tall_build_resumes_after_its_stored_spans`
  (`sling/node/tests/engine_machine.rs`).
- The runner's fold of a window's root has two guards:
  `runner_settles_the_reference_root`, in the same file, and the
  end-to-end crate's comparison of each posted root with the emulator's,
  which holds it for the binary that ships. The second is thin on the
  three-level table, where the root samples every 2^24 machine cycles: of
  that test's six inputs only the maximum-size one runs longer than a
  stride, for two samples, and every other window is one hash repeated.
  On the production table (a sample every 2^18 cycles) the two inputs'
  windows have about 130 and 8 distinct runs.
- The harness's restarts keep the process. `Node::restart`
  (`sling/node/src/harness/mod.rs`) drops the workers and starts them
  again over the same data directory, inside the test's process. What a
  process holds outside its workers survives that, so a value a fresh
  process would read back wrong passes every `restart_after_*` test. The
  end-to-end test's two stops are the only restarts of a real process, at
  the two moments it chose, and what it would show of such a value is the
  node's own WARN line.
- The Rust tournament reader's focused suite covers the recursively owned
  `Dispute`, log-ordered local transitions, dynamic child discovery with
  the event's descriptor, strict event decoding, finalized Solid plus
  disposable Foam, and the narrow observer boundary; event parity with the
  contracts rests on that suite, on the bindings generated from the pinned
  rollups-contracts release, and on the harness's runs against the deployed
  contracts.
- Hero policy, context assembly, fulfillment, dispatch, and GC are separate
  unit surfaces. Table-driven planner tests cover terminal, join, timeout,
  phase, and recursive-child decisions; action tests cover proof/opening
  preparation; the dispatch test runs the real request builders over a
  recording provider, pinning each prepared variant's verb, selector and
  target, and that the join's bond read, the only read, is at latest (the
  bond is a pure function of the tournament's arguments). Cleanup and concurrent matches run against a chain in
  the node harness (`the_node_collects_an_abandoned_match`,
  `the_node_collects_an_abandoned_child_tournament`,
  `three_sybils_lose_and_the_node_recovers_its_bond_first`).
- The fail-closed observation rule stays: if timeout status and its phase
  projection disagree despite being pinned to the same head, reject the whole
  observation; never normalize the two reads into apparent coherence. The
  tick fails and keeps Solid, and the next one reads both again; only a read
  that contradicts the folded events drops Solid.
- The storage unit tests build a real 128 MB machine per test from
  `machine/test-programs/linux.bin`: filesystem and emulator dependencies in
  what should be unit tests, plus bootstrap friction on fresh
  worktrees. (Measured 2026-07-11: all sites together cost ~1.4 s,
  so the once-built template was dropped as not worth shared state;
  the dependency-hygiene point stands. The unit suite's real cost
  was three blockchain_reader tests waiting out anvil interval
  mining and 1 s polls; they are event-driven now - automine plus
  explicit anvil_mine to advance finality - and the whole lib suite
  then ran in under 2 s.)

Direction after the recursive-reader rewrite: keep correctness weight down the
pyramid. Prefer pure `Dispute` transition tests, strict observer DTO tests, and
compact provider recordings for recursive block loads before reaching for
anvil. Keep spec-style oracles for each new authority and characterize behavior
before each move.
