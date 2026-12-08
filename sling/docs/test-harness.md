# The node's tests

This document describes the node's tests in this repository: the unit and
toy-spec tests, the real-machine tests (`sling/node/tests/engine_machine.rs`)
and the node's in-crate harness (`sling/node/src/harness/`, `just sling
test-harness`), which drives the node's own workers tick by tick against a
deterministic Anvil.

Until the node left cartesi/dave it also had an end-to-end suite there: a
second client, written in Lua, that attacked the node process with dishonest
players through whole disputes on a devnet. Neither the client nor its
scenarios were brought to this repository. What they covered and nothing
here does is listed under [Known coverage gaps](#known-coverage-gaps).

Plain `cargo test` (the root `just test`) leaves ignored the node's tests
that need a chain, run real machines for minutes, need the network, or need
Docker. Each ignored test names the recipe of `sling/justfile` that runs it,
and they need what `just setup` prepares: the stock test programs and the
devnet state. CI's `sling` job (`.github/workflows/ci.yml`) prepares both
(`just programs download-deps`, `just programs build-programs`, `just
setup-devnet-deps`) and runs every test recipe but `test-live-rpc`: `just
sling test-computation-hash-corpus-cli`, `just sling
test-reference-cli-goldens`, `just sling test-kms`, `just sling
test-engine-machine`, `just sling test-computation-hash-corpus-node` and
`just sling test-harness`. `just sling test-kms` is the only Rust test that
needs Docker; it first checks that Docker answers
(`sling/ensure-docker.sh`), because the test's container fails confusingly
under a sleeping Docker Desktop, which the check wakes on macOS and names
elsewhere.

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
  adversary is the tail adversary (glossary), and its disputes run on an
  empty epoch, so every build there is one idle span; a steered divergence
  point would let it dispute active spans in-process. The chain is anvil
  loaded with the devnet state of the rollups-contracts release
  (`state.json`, which `just setup-devnet-deps` unpacks under
  `sequencer/tests/.deps/`, the same state the sequencer's tests use); each
  test deploys one application on it through the release's
  `DaveAppFactory` (`src/blockchain_reader/test_utils.rs`).
- The node against real providers: `tests/live_rpc.rs`
  (`just sling test-live-rpc`, with provider URLs in the environment)
  fetches a busy contract's logs over one ingestion chunk and twelve
  maximum-size inputs on Sepolia, and requires every provider to return the
  same complete set. It spends their quota, so it stays out of CI; run it
  after changing how the node fetches logs or after an alloy bump.
- The node as a process: no test here starts the built binary against a
  chain. `tests/stop_signal.rs` checks that SIGTERM and SIGINT resolve the
  node's stop-signal listener, and nothing more.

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
the CLI exclusions).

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
(`harness/witnesses.rs`). The start from the last settled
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

The idle churn ustep (the first slot of an idle big cycle: the interpreter
noticing the machine is yielded) is where the node-harness disputes built on
`idle_tail` diverge, at position zero of level 1 and of the leaf
tournament, and several of them require the node's `winLeafMatch` there to
mine.

The full revert restore is replayed on the deployed step at the closing slot
of the big cycle in which the yield program, which rejects every input,
yields (`harness/witnesses.rs`,
`the_deployed_step_accepts_the_revert_closing_slot`); no test here steers a
dispute onto that slot. A maximum-size input's opening is
replayed on the deployed step too (`harness/witnesses.rs`). No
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
`engine_machine` and the engine spec.

## Known coverage gaps

Recorded here so the characterization effort has a target list;
unverified claims - check before relying on them. The work each asks for
is in the backlog
([`docs/review/register.md`](../../docs/review/register.md), Sling node).

What the Lua end-to-end suite covered in cartesi/dave and no test here
does:

- The node as a process. The suite started the built binary with its real
  arguments, required exit 0 within seconds of a SIGTERM, killed it at
  arbitrary moments (at startup and in the middle of a dispute among them)
  and while it worked through a batch of inputs, restarted it over the same
  data directory, and failed on any ERROR line in its log. Here the
  harness's `restart_after_*` tests restart the workers at chosen points
  of the protocol, and mid-batch atomicity rests on the storage tests'
  injected failures.
- A dispute won on chain by a step proof at a step where the guest is
  running, at the second input's feed, and at the slot that carries a
  revert. The harness's disputes run on an empty epoch; the node's
  witnesses for those shapes are replayed on the deployed step without a
  dispute (`harness/witnesses.rs`).
- An opponent that shares no code with the node, and the contract refusing
  that opponent's own invalid proof. The harness's adversary is the node's
  Hero over a corrupted source.
- A second implementation's commitment compared with the node's every
  epoch.
- Runs at a snapshot gap of 2 and 3 inputs. The harness runs at the default
  gap.

Other gaps:

- A node-against-chain run that reaches the input cap (see above: the cap
  is a compile-time constant on every side; sealing at it, the last-slot
  opening and the last stride are pinned in Foundry and the engine toy).
- Provider misbehavior: RPC errors, long-range log splits, throttling.
- Multiple honest nodes defending the same epoch concurrently.
- (closed 2026-07-25, moved 2026-10-01) Sealed-leaf timeout boundaries from
  the node's side: the harness tests
  `the_longer_clock_wins_a_sealed_leaf_by_timeout` and
  `both_clocks_expire_on_a_sealed_leaf` observe the longer clock winning after
  the retired midpoint and before its own deadline, and double elimination at
  exact equality. The maintained contract phase table lives in
  cartesi/dave, `docs/dispute-game.md`.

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
  threads. Since emulator v0.23 a machine locks its backing files, a child
  inherits every open file until its exec (close-on-exec only ends the
  window), and a lock lives as long as any copy of its descriptor. A store
  or a close on one thread, then the next lock of the same file, was
  refused ("unable to lock backing file ...: Resource temporarily
  unavailable") when another test spawned anvil in between: three of five
  harness runs on one tree. `just sling test-harness` therefore runs one
  test at a time. The node itself spawns nothing.
- When independent processes freeze and resume in lockstep, check
  `pmset -g log` before blaming software: an unattended macOS run dies of
  idle sleep, not bugs.
- When the slowest test is mysteriously slow, suspect the product
  before the test; remeasure before optimizing anything.
- Pinned reads trade tail freshness for consistency, and the price is
  that the provider must serve a seconds-old block: degrade to retry,
  never to death. Consensus asserts stay fatal.

## Known blind spots, by layer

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
