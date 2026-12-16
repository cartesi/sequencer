# Unresolved review work

Current follow-ups, maintained under the [review lifecycle](README.md).
Contracts and settled design reasons belong to their owners; completed review
history is in Git. Unless separately stamped, entries were checked against code
and test sources on 2026-09-17 at `85f033b0768de527312ff876a29bca67ee2f9316`.
That was a source audit, not a new run of every cited test. Recheck an entry
before acting on it.

## QA follow-ups

Selected next work from the QA report assessment, checked on 2026-09-24 against
`7e471454f4b9f55a245d10b922f81d3daa40e443`. Evidence includes current source and
selected archived reproducers/logs; the archived devnet/OOM campaigns were not
rerun. `cargo check --locked` and all 23 focused scheduler tests passed with
Rust 1.95. Each entry describes current behavior; its direction and next steps
are proposed work.

### Bound the canonical direct-input fridge

The shared [scheduler](../../sequencer/sequencer-core/src/scheduler/mod.rs) retains raw
direct payloads without a byte budget. The age backstop does not bound memory,
and HTTP controls cannot limit canonical L1 traffic. QA's guest/node OOM
evidence supports investigating this independently of the toy wallet's state
growth; its workload-specific thresholds are not deployment capacity bounds.

Direction: use application-defined, deterministic format/sender rules to avoid
retaining irrelevant bytes, and a generous fixed capacity pinned per deployment.
Filtering or compacting must preserve valid deposits and agree across canonical
execution, live prediction, application-history progress, and recovery. Define
capacity in protocol bytes/slots, not allocator-dependent memory usage.

Size against the cheapest accepted L1 inputs, including transaction batching,
actual batch-inclusion delays and the backstop window. The five-block local
frame tick is not a canonical drain interval. Include temporary allocations,
application execution and accumulated outputs in the guest budget.

Overflow must preserve valid deposits and have deterministic, non-catastrophic
behavior; uninterrupted service and soft confirmations need not survive it.
Early FIFO execution is a candidate, not a settled algorithm: it can reorder
still-fresh delayed batches. Decide whether incompatible batches are rejected
or overflow is detected as an exceptional ordering event that stops optimistic
service and requires cockroach recovery. Matching batch bytes/nonce alone does
not reveal this divergence. Silent loss of valid deposits is not a recovery
strategy.

Next: settle that transition and measure headroom, then exercise delayed fresh
batches, same-block overflow, outages, and replay/rebuild agreement. Preserve
the [checkpoint eligibility rule](../../sequencer/docs/recovery/cockroach.md#checkpoint-eligibility):
forcing one direct while leaving another from the same block queued can require
an earlier checkpoint or genesis. The [scheduler contract](../../sequencer/docs/protocol/scheduler-semantics.md)
and [application contract](../../sequencer/docs/protocol/application-contract.md) own the boundaries
the implementation must update together.

### Batch-size accounting omits SSZ overhead

The lane estimates each operation as `71 + max_method_payload_bytes()`.
The SSZ layout takes `83 + actual_payload_bytes` per operation, including its
list offset, plus 12 bytes per batch and 18 per frame. Thus the estimate
understates a maximum-size operation; smaller actual payloads can mask it.
This is a batch-target accounting discrepancy, not a demonstrated protocol-size
overflow. The discrepancy is not a universal percentage.

Evidence: [`SignedUserOp`](../../sequencer/sequencer-core/src/user_op.rs),
[`Batch` / `Frame` / `WireUserOp`](../../sequencer/sequencer-core/src/batch.rs), and
`user_op_count_to_bytes` in the [lane](../../sequencer/sequencer/src/ingress/inclusion_lane/mod.rs).
Next: compare the intended bound with serialized batches across payload/frame
counts, then correct the estimate and check the separately configured
`batch_policy.log_user_op_bytes` used for fee accounting.

## Bounded investigations and cleanup

- **Confirmation watches outlive an RPC outage** (checked 2026-10-13). alloy's
  watch timeout reaps only transactions it has not yet seen
  (`alloy-provider` `heart.rs`), so if the endpoint dies after a batch
  transaction was seen, the poster's watch waits out the outage instead of
  failing. The heartbeat logs each failed poll at ERROR, and shutdown still
  cancels the wait. Under the fail-stop model this costs nothing, since nothing
  useful can happen meanwhile. Revisit on a partial failure where block polling
  stalls while the endpoint otherwise serves; the fix is an outer timeout around
  the watch. Evidence: [`submitter/poster.rs`](../../sequencer/sequencer/src/l1/submitter/poster.rs).
- **Intermittent C-host recovery WebSocket reset.** At `dc4dd78` on
  2026-09-19, `c_host_recovery_after_stale_batches_test` failed an expected
  message receive with `Connection reset without closing handshake` in the
  [push run](https://github.com/cartesi/sequencer/actions/runs/35456024614/job/105931662252).
  The [PR run](https://github.com/cartesi/sequencer/actions/runs/35456514750/job/105934071941)
  passed all 49 scenarios on the same source tree. The failed run retained no
  child-process log artifact, so the reset's cause is unclassified. CI now
  uploads `sequencer/tests/e2e/results/*.log` on failure. On recurrence, use those logs
  to identify the server's last events and the failing receive before changing
  timeouts, teardown, or retry behavior. Evidence: the
  [recovery scenario](../../sequencer/tests/e2e/src/test_cases.rs) and
  [WS receive helper](../../sequencer/tests/harness/src/ws.rs).
- **Transient SQLite contention stops the submitter and the input reader**
  (input-reader half checked 2026-10-13 at `1a9615d`).
  Submitter read handles use a 50 ms busy timeout; the input reader opens
  writer handles (5 s busy timeout) for its cursor read and its append. In
  both, a storage/open failure escapes the worker loop. BUSY/LOCKED are
  nonterminal but project to unclassified exit 1, causing respawn/recovery
  under a restarting supervisor. Frequency and benefit of local retry are
  unmeasured. Check contention for both workers before choosing a bounded
  retry or timeout change; preserve other errors. Evidence:
  [`storage/open.rs`](../../sequencer/sequencer/src/storage/open.rs),
  [`submitter/worker.rs`](../../sequencer/sequencer/src/l1/submitter/worker.rs),
  [`l1/reader.rs`](../../sequencer/sequencer/src/l1/reader.rs),
  [`commands/error.rs`](../../sequencer/sequencer/src/commands/error.rs).
- **Overlapping admission policies.** The generic
  [`lifecycle` preflight](../../sequencer/sequencer/src/storage/lifecycle.rs) contains
  setup/rebuild branches, but production calls it only for run/flush; setup
  and rebuild reach the shared completion rule only inside
  `complete_baseline_setup`. [`setup`](../../sequencer/sequencer/src/commands/setup/mod.rs)
  has its own admission path with an intentionally tested already-complete
  no-op. Consolidate when the shared recovery tool reshapes setup; there is no
  demonstrated conflicting live route.
- **Fee-observation visibility.**
  [`log_gas_price_updated_at_ms`](../../sequencer/sequencer/src/storage/fee_oracle.rs)
  is persisted, with no production reader. Decide whether operator SQL
  inspection suffices or a real consumer needs exposure before adding an
  endpoint or removing the stamp. The accepted
  [oracle outage policy](../../sequencer/docs/threat-model/README.md#fee-oracle) is an
  economic tradeoff, independent of whether a health field exposes age. The
  oracle rewrites the stamp on every successful poll, unchanged price included,
  so a stale stamp means failing polls. That is one FULL-sync commit per
  successful poll, an estimated (unmeasured) cost under 0.1% of writer time.
- **Recovery across external effects.** Model/storage tests do not replace
  process-level zombie re-injection or a restart between flush completion and
  cascade commit. Before adding harness machinery, identify the missing
  observation: safe nonce consumption must exclude a later original landing,
  and a restarted recovery must rederive facts without reusing the previous
  attempt's flush witness. Use the [recovery model](../../sequencer/docs/recovery/README.md) to
  bound a scenario and assess whether existing component tests suffice.
- **OpenAPI drift.** [`sequencer/openapi.yaml`](../../sequencer/openapi.yaml) is hand-maintained
  beside the [API contract](../../sequencer/docs/api.md). CI lints its structure, but
  nothing checks it against the routes or serde wire types; only the
  change-together rule in [AGENTS.md](../../AGENTS.md#http-endpoints) keeps them
  aligned. Checked 2026-10-04 against the code at `27e55ce`. Next: if a
  generated client or documentation site comes to depend on the file, add a
  test that compares its paths with the routers and validates serialized wire
  types against its schemas.

## Known optimizations

Performance headroom with a known mechanism, not defects. Each entry names its
measurement, or the lack of one, and the trigger for acting. Checked 2026-09-25
at `6b2a233`.

- **Sender index on the chunk commit.** `idx_user_ops_sender_nonce` lets
  `GET /nonce` seek a sender instead of scanning history, but it is the chunk
  commit's costliest index. In the
  [2026-09-25 measurement](2026-09-25-sender-index-commit-cost.md) it raised
  the mean 64-op commit from 0.27 to 1.0 ms and p99 from 1.1 to 9 ms. It stays:
  any sender-keyed durable structure pays about the same once the sender
  population is large, and a derived index needs no recovery maintenance. If
  lane persistence becomes the throughput limit, the alternatives are a
  lane-written sender-to-next-nonce table, cheaper only while the sender
  population fits in a few pages and needing a rewind on invalidation, and
  moving checkpoints off the lane (next entry). Such a table is also where
  rebuilt-baseline nonces could be seeded; see
  [Track 6](../../sequencer/docs/plans/2026-07-coordination-tracks.md#track-6--dump--application-api-redesign).
  On the read side, the lookup walks the sender's invalidated entries above its
  current nonce: about 0.11 µs each, 16 ms at 100,000, bounded by that sender's
  own rolled-back volume. A covering `(sender, nonce, batch_index)` index would
  skip the table fetch per entry. Revisit with a measurement on production-like
  Linux storage, or when lane throughput is the limit. Evidence:
  [`0001_schema.sql`](../../sequencer/sequencer/src/storage/migrations/0001_schema.sql),
  [`storage/ingress.rs`](../../sequencer/sequencer/src/storage/ingress.rs).
- **Checkpoints run inside the lane's commit.** No connection sets
  `wal_autocheckpoint`, so SQLite's default 1,000-page checkpoint runs inline in
  the `COMMIT` of whichever writer crosses it, usually the lane. It is the p99
  tail in the measurement above, with or without the sender index. The candidate
  is to disable autocheckpoint on the lane's connection and run `PASSIVE`
  checkpoints from a background connection; the risk to bound is WAL growth
  while readers hold snapshots. Unmeasured beyond that record. Evidence:
  [`storage/open.rs`](../../sequencer/sequencer/src/storage/open.rs).
- **Per-request read connections.** `/fee`, `/nonce`, `/history`, and the
  finalized-state routes open a fresh read-only connection per request, so each
  pays a file open, a schema parse on its first statement, and cold page and
  statement caches: about 0.2 ms per request against about 2 µs for the nonce
  query itself ([measurement](2026-09-25-sender-index-commit-cost.md#read-cost)).
  A small pool of long-lived read connections would remove that cost. Separately,
  `current_fee_quote` builds a full `WriteHead`, including two `COUNT(*)` scans
  of the Tip's user ops, to return two numbers; that cost is bounded by batch
  size and unmeasured. Evidence:
  [`ingress/api.rs`](../../sequencer/sequencer/src/ingress/api.rs),
  [`storage/queries.rs`](../../sequencer/sequencer/src/storage/queries.rs).
- **Per-batch snapshots run on the lane.** Every batch close writes its
  snapshot before the sealing commit, so admission waits for
  `Application::create_dump` and the sequencer's fsyncs. Closes fire on the fee
  policy's byte target or the batch-open deadline, not on L1 posting, so under
  load several land per L1 block and the stall grows with throughput over target
  size. Exact per-batch snapshots stay: restart, acceptance comparison, and
  recovery select the exact batch's snapshot
  ([lifecycle](../../sequencer/docs/snapshots/lifecycle.md#creation-and-restart)). For a
  large-state native engine, the mitigation is a `create_dump` that clones files
  on a copy-on-write filesystem (XFS with `reflink=1`, btrfs, APFS); see the
  [clone costs](../cartesi-machine.md). Unmeasured beyond the batch-close
  event's `snapshot_ms`. Revisit, per the
  [capacity assumption](../../sequencer/docs/protocol/application-contract.md#5-operational-capacity-for-l1-reconciliation),
  when its p99 on deployment storage exceeds about 250 ms or retained snapshots
  exceed the deployment's disk budget. Evidence:
  [`inclusion_lane/snapshot.rs`](../../sequencer/sequencer/src/ingress/inclusion_lane/snapshot.rs)
  (added 2026-10-13 at `462e4d1`).
- **Bounded ingestion for syncs without a lane** (checked 2026-10-13 at
  `1a9615d`). A reader tick fetches `[cursor, safe]` whole, holds every event in
  memory (decoded event plus raw log, roughly twice the input bytes;
  unmeasured) and commits once; one failed single-block `get_logs` restarts the
  span. In `run` the span stays under `l1_read_stale_after_blocks`. Setup,
  startup syncs after downtime and `setup --recovery` have no bound: a fresh
  database scans every input since the app's deployment, our batches included
  (the InputBox caps an encoded input at 64 KiB). Current histories are
  megabytes, and rerunning on a larger host is the fallback. The known
  mechanism commits per block window without archive state. When the received
  indices are contiguous from the stored count and the last one sits at block
  `b`, the stored and received inputs in blocks before `b` are complete,
  because InputBox indices follow L1 order. Commit those at head `b - 1`, with
  that block's header timestamp and without refreshing `synced_at_ms` (I12),
  and hold the inputs at `b` for the next window; an empty window commits
  nothing; the window that reaches the sampled safe head keeps today's count
  check; reject logs outside the requested window; a later failure still
  returns an error. A window end is never committed on contiguity alone: the
  lane would stamp frames past a dropped tail input. The recovery fold still
  loads every input after its checkpoint. Act when `safe_inputs` payload bytes
  approach a quarter of the recovery host's memory, when a recovery sync fails
  on a transient mid-crawl, or when the reader becomes a crate shared with
  another node. Evidence: [`l1/reader.rs`](../../sequencer/sequencer/src/l1/reader.rs),
  [`l1/partition.rs`](../../sequencer/sequencer/src/l1/partition.rs),
  [`storage/l1_inputs.rs`](../../sequencer/sequencer/src/storage/l1_inputs.rs).

## Verification gaps

These are specific behaviors whose coverage remains incomplete, not a mandate
to build a general fault-injection framework. Add a discriminating assertion
at the smallest useful boundary when working on that behavior.

| Boundary | Existing evidence and remaining check |
|---|---|
| Elapsed-time danger | Storage/procedure coverage exists. Add a process scenario isolating `EstimatedBatchInDanger` from stale-view refusal: retry at exit 20 without a speculative cascade. Start in [recovery](../../sequencer/sequencer/src/recovery/mod.rs) and the [E2E scenarios](../../sequencer/tests/e2e/src/test_cases.rs). |
| Canonical divergence | Storage freeze and startup refusal are covered separately. Compose accepted divergent input, runtime stop, and refusal after respawn in a process test; frontier must remain frozen. See [I15](../../sequencer/docs/invariants.md#i15-divergence-marker-present--acceptance-frontier-frozen). |
| Rebuilt anchor | Anchor unit mechanics and rebuild round-trip are covered. Exercise a later full-tear cascade after a nonzero-anchor rebuild and verify submission resumes at that anchor. See [I16](../../sequencer/docs/invariants.md#i16-the-batch-tree-has-exactly-one-valid-parentless-root-carrying-the-deployments-anchor-nonce). |
| Same-block directs | `multi_deposit_reconciliation_test` accumulates directs in separate blocks. Queue portal sends, mine once, assert equal receipt blocks, and verify canonical/WS order and attribution in the [E2E scenarios](../../sequencer/tests/e2e/src/test_cases.rs). |
| Boot failure exits | Exit 20 now has a process assertion; exits 40/1 still need exact assertions in applicable setup/failure scenarios, so the supervisor receives the intended recovery/retry hint. Start in the [E2E scenarios](../../sequencer/tests/e2e/src/test_cases.rs) and [exit contract](../../sequencer/sequencer/src/commands/error.rs). |
| SDK HTTPS | A test pins that `https://` endpoints open with a TLS ClientHello. Certificate rejection is untested; it relies on reqwest's rustls platform verifier, with no override in the SDK. Add a rejection test if the SDK gains custom roots. See the [client](../../sequencer/sequencer-rust-client/src/lib.rs). |
| Uniswap-mode boot | Source-boundary tests pin setup validation, lazy runtime refresh, and transient quote retention. Existing sequencer E2Es use fixed mode. Decide whether a mock-pool boot scenario warrants its harness cost when changing oracle integration. |

Warm restore already has state/cursor agreement tests and snapshot downloads
have lease/GC coverage. If restart cost becomes a requirement, add an assertion
that distinguishes restoring a dump from a correct but expensive genesis
replay; no new snapshot lifecycle is implied.

## Canonical rules open for the C++ port

The [scheduler spec](../../sequencer/docs/protocol/scheduler-semantics.md) marks these rules
**pending**. Each changes the canonical machine image or its wire format, so
they are agreed with the port's author. The wire-format bump ships first, on
its own, after draining sealed batches and before the first production deploy;
the rest ship in the port's image. Checked 2026-10-14 at `32bf8de`;
evidence: the spec's links and
[`consensus_vectors_v1.json`](../../sequencer/tests/fixtures/consensus_vectors_v1.json).

- **Signature acceptance set.** The guest and `POST /tx` accept every `v ≥ 35`
  and the high-`s` twin, as alloy does. Proposed: `v ∈ {27, 28}` and low `s`
  only.
- **Empty batches** are valid at any age and consume a nonce, though the
  sequencer never sends one. Reject them only if the port forces a new image
  anyway.
- **Wire format.** A fixed 65-byte signature field, with the
  [SSZ overhead](#batch-size-accounting-omits-ssz-overhead) fix; drain sealed
  batches before the switch.
- **Riding the port's image:** the
  [fee table](../../sequencer/docs/plans/2026-07-coordination-tracks.md#track-5--fee-exponentiation-lut),
  the [fridge bound](#bound-the-canonical-direct-input-fridge), and a setup check
  of the guest's compiled `sequencer_address`. With them come versioned gate
  and signature vectors, adding the unpinned `s ≥ n` and `v` from 29 to 34.

## Integration work owned elsewhere

- [Track 3 follow-ups](../../sequencer/docs/plans/2026-07-track3-feed-replay-design.md):
  private-engine snapshot-to-live replication and representative deployment latency,
  including checkpoint creation and complete L1-reconciliation turns.
- [Track 6](../../sequencer/docs/plans/2026-07-coordination-tracks.md#track-6--dump--application-api-redesign):
  external engine/scheduler agreement, application-specific recovery export, independent
  fee-conversion vectors, and consumer-driven ABI/checkpoint decisions.

The [2026-09-16 validation record](2026-09-16-track3-validation.md) supports
those integration decisions within its stated scope. It is not proof of
private-engine conformance or deployment capacity.

## Sling node

The node arrived from cartesi/dave in December 2026, and these entries came
with it from that repository's to-do list, where each was agreed work. They are
carried as written there on 2026-12-08, with paths and recipe names changed to
this repository's, and were not rechecked against the code here. The entries
under The node's tests are the exception: they were written at the arrival,
against the tests that are here. So is an entry that gives a date of its
own: it was written here, against this code. A document named
in parentheses owns the entry's reasoning: the node's are under `sling/docs/`,
and the ones marked cartesi/dave stayed there.

### Before a release that is audited

- Measure the node on validator-grade hardware and on Linux. Every figure so
  far is from one macOS laptop on APFS, and a Linux clone writes back the
  source's dirty pages first. Time one root response and one leaf build while
  a runner batch of stress inputs runs (the two share cores with no priority),
  and count one re-preparation of a leaf proof still pending at the next tick
  in the fallback latency. On Linux XFS on a cloud volume, measure the
  runner's whole time per input (15 to 18 ms accepted and 22.6 ms rejected on
  macOS with v0.23, echo, against the 36 ms threshold; time it on local NVMe
  and on the cloud volume at baseline provisioning), the clone's latency and
  bytes written per input with a dirty source, the runner's sustained inputs
  per second for accepted, rejected and alternating inputs (a fixture that
  rejects by payload), and the disk per snapshot at the default gap. Rerun
  `just sling measure-node-vs-emulator`, last run on emulator v0.22. The
  baseline that `just sling measure` writes
  (`sling/docs/measurements/measurements.md`) does not say where it ran: have
  it print the host, the thread count and the emulator's version, as the
  other report does, before it is regenerated. The
  default gap and the aggregate-throughput price follow from these. A lead to
  verify there, the emulator team's figures on their host and echo image, not
  ours: on XFS with v0.23 a load takes 2.2 ms, the first root hash 3.0 ms, the
  root hash after the input 10.0 ms, and the input itself about 40 ms on a
  fresh reflinked clone against about 10 ms once the clone is in memory. If
  ours agree, a Linux input is over the 36 ms threshold. (cartesi/dave:
  `docs/measurements/constants.md`, `docs/dimensioning.md`, which keep the
  geometry's own confirmation.)
- On the release candidate's staging, the first on two levels, stop and
  restart the node mid leaf build: three-level releases never took the
  span-by-span, resumable tall build, which only the spec and engine-machine
  tests exercise. Record how long the restart takes from the process start to
  the first action sent (startup, the refold of the tournament's logs,
  re-preparation): the case for stopping as a crash rests on it staying well
  under `G`, and it is unmeasured. Take a dispute there through the height-38
  leaf seal (an even height, so commitment two seals), the step proof and
  settlement, since the one dispute on the canonical table
  node-against-chain is the harness's, with the node's workers, on a devnet
  and over a guest that works for one big cycle
  (`the_node_wins_a_leaf_match_under_the_production_table`).
  Run it on Linux XFS with `reflink=1`, operated from the README by someone
  who did not write the node, and run that harness dispute on the canonical
  devnet bundle first (`just sling test-harness`).
  Fill a small XFS volume once, during a runner batch and during a crossing,
  and check that the node stops cleanly and settles the same root after space
  returns. (`computation-hash.md`; cartesi/dave, `docs/dispute-game.md`)
- Have someone who did not write them review the commitment and proof paths
  (`engine/ruler.rs`, `engine/machine_stf.rs`, `engine/dispute.rs`,
  `storage/rollups_machine.rs`, `storage/advance.rs`), with
  `computation-hash.md` as the guide, preferably from the machine team: the
  budget-seam leaf bug of September 2026 was shared by the Lua oracle, so the
  oracles share blind spots. (`computation-hash.md`)

### Before mainnet funds

- Rehearse the backstop for an undetected node bug: on a throwaway Sepolia
  application, hold the node out past join closure, let a fabricated claim
  win, and have the guardian foreclose inside the claim staging period. Then
  tell integrators that the staging period must exceed the guardian's reaction
  time, to run two or more nodes on independent providers, to keep the sentry
  set from being all one implementation, and to route the nodes' ERROR and
  restart alerts to the guardian. The guardian and the staging period are the
  consensus contract's (cartesi/rollups-contracts); the node held out and the
  alerts are the node's. (`epoch-lifecycle.md`, `detection.md`)
- Build the detector: the chain-only checks, one tick per scheduled run,
  sharing no code, host or provider with the node. It computes no state. A
  defect every node shares is seen by a second implementation run as a
  validator or a sentry; an independent replay is a lead for where none runs.
  Where it lives is not decided. (`detection.md`)

### The node

- At a sealed leaf the node claims a timeout only once one has occurred, and
  otherwise sends the proof. It does not plan the claim instead of the proof
  when the opponent's clock cannot outlive the proof. This is the one place
  where the node does not follow the strategy that cartesi/dave's
  honest-survival argument is conditional on (cartesi/dave,
  `docs/dimensioning.md`, "Honest survival under the budgets"). The contracts'
  composition contract for the honest node (cartesi/dave,
  `docs/reviews/2026-10-13-prt-cyber-verification/HONEST-NODE-CONTRACT.md`) is
  the brief for closing it, with the two planner leads recorded there.
  (`node-architecture.md`)
- Before a heavy application runs at a low snapshot gap in production: publish
  a boundary once a batch's executed work reaches the contract's replay budget
  as well as at the gap's count, whichever comes first, so a heavy application
  keeps the default gap and a cheap-input flood keeps one snapshot per gap
  inputs. Append-only and deterministic (the work is the machine's mcycle). A
  count cap that thins old boundaries (about 2^14 per epoch) also bounds disk,
  but adds a deletion path in a live epoch. (cartesi/dave,
  `docs/dimensioning.md`, the per-input contract)
- Measure and write down the node's supported workload envelope (inputs, live
  tournaments, provider capacity, action latency), in the steady state and
  under the dimensioned attack, the post-closure staggered-release regime
  included. (`plans/provider-requirements.md`; cartesi/dave,
  `docs/dimensioning.md`, `docs/prt-delay-bound.md`)
- Whether the Hero reads the standings on its own path before the others
  waits on a measurement: how often a provider refuses part of a burst of
  sixteen calls. Recorded on 2026-12-16; nothing is built. Today one refused
  standing off the path stops a move it could not have changed.
  (`plans/provider-requirements.md`, "What to measure")
- Find a relay with a short hold or same-nonce admission, so that the L1 cost
  protection the node recommends draws nothing on C: qualify Flashbots Protect
  (default and `/fast`, with `blockRange`) and MEV Blocker `/noreverts` on
  mainnet with a small dedicated funded key, record the results and update the
  node README's candidate list: no relay is measured yet.
  (`runbooks/submit-relay.md`)
- Have the node say when it is falling behind. The runner logs its rate and
  its backlog with no verdict. With a sealed epoch whose root the node has not
  joined, compare the time the backlog takes at that rate with the time left
  before the root's closure, and log an error once the first exceeds the
  second.
- Coordinate reference-node validity: accepted-yield lengths, unknown
  automatic notifications, declared outputs roots and pending accepted yields
  at the cycle boundary. The consensus facts are cartesi/rollups-contracts'.
  (`epoch-lifecycle.md`)
- Coordinate reference-node capped epoch rollover: select inputs by sealed
  index bounds, including inputs carried from earlier blocks. The consensus
  facts are cartesi/rollups-contracts'. (`epoch-lifecycle.md`)
- Track machine-emulator pull request 390 (a new pristine uarch hash and proof
  format) as its own coordinated generation; cartesi/dave tracks it too.
- On Arbitrum the node fails at startup with exit 1, the status its
  supervisor policy restarts, and no restart changes the outcome: contracts
  there record the parent chain's block numbers, so the node looks for epoch
  0's seal in the wrong block. A supervisor that follows the policy restarts
  the node without end, and the operator sees only a restart loop. A failure
  that is permanent should end with a terminal status. (the node's README,
  operator notes; `node-architecture.md`)
- The first ERROR of a failure that is slow to fail can come one tick and
  its sleep late. Read in the code on 2026-12-16 (a lead from a reader of an
  outside review); nothing is built. `Persistence::failed`
  (`sling/node/src/escalation.rs`) dates a failure when a worker records it,
  after the failing reads have returned, so the five minutes before ERROR
  count from the end of the first slow failure. It matters when block reads
  answer and every log query runs to the 20 s timeout: `logs_bisecting`
  (`sling/node/src/chain.rs`) then asks one query after another, 7 for a
  dispute's latest tail on Ethereum and 14 for a 10,000-block ingestion
  chunk. The lead: date the failure from the start of its tick. With the
  tail's 140 s and the default sleep of 30 s that puts the first ERROR at
  310 s from the start, for 480 s today; with the chunk's 280 s it changes
  nothing (590 s either way), since a worker logs only where a failure
  returns. No cap on the slow failure is wanted: while log queries hang the
  node cannot act, so only the time of the page is off. For when the module
  or a worker's loop is next touched.
- Open: a `--version` flag; the startup line, which names the release tag,
  stands in for it. (the node's README, operator notes)

### The node's tests

- The Lua client and the end-to-end scenarios the node had in cartesi/dave
  were not brought here. One end-to-end test (`sling/e2e/`) and the harness's
  disputes in an epoch with inputs took over part of what they held. The
  rest has no test here: kills of the process at moments nobody chose, an
  opponent that shares no code with the node and can be aimed at a
  transition, a second implementation of the commitment at every level of
  a dispute (the end-to-end test compares each epoch's final state and
  root commitment with the emulator's command line, and nothing under the
  root), and disputed epochs in a row by the built node (the harness
  disputes two in a row with the node's workers; the end-to-end test
  disputes one, which starts on the template).
  (`test-harness.md`, Known coverage gaps)
- A dispute on the two-level tournament table of a production deployment
  by the built node, and one over a guest that works. The end-to-end crate
  settles two undisputed epochs on the release's devnet state that carries
  it; its dispute runs on the three-level test table. The harness disputes
  once on that state with the node's workers
  (`the_node_wins_a_leaf_match_under_the_production_table`), over a guest
  that works for one big cycle: the proof the contracts open at the seal
  joins equal subtrees from height 20 to 32, so they judge the leaf's
  position below 2^20 and from 2^33 up, and not between. A guest that
  works across a leaf of the second level keeps the node building for the
  leaf's 2^18 big cycles, about 26 minutes in
  `sling/docs/measurements/node-vs-emulator.md`. In cartesi/dave the
  node's proofs were pinned to a fixture that PRT's `Commitment` library
  opened in a Foundry test, which was carried nowhere; a fixture opened
  that way reaches the heights between without a dispute.
  (`test-harness.md`, The end-to-end test and Scenario inventory)
- CI's step "Computation-hash corpus through the released command line"
  (`just sling test-computation-hash-corpus-cli`) has the emulator's release
  as its subject, not the node: it runs the corpus that release published
  through the installed `cartesi-machine` and compares the answers with the
  manifest published beside it. The node's own run of that corpus is another
  recipe (`test-computation-hash-corpus-node`), and the reference goldens
  also run the command line. Decide whether the first belongs on every pull
  request here; removing it takes the step, the recipe, the script's
  `test-cli` mode and the test
  (`computation_hash_corpus_cli_matches_release_manifest`).
- The first full-stack test: a withdrawal on the example application, settled
  by the node and its voucher executed on chain. It needs the sequencer's
  harness, a devnet state with a Dave consensus, and the voucher's output
  proof, which is its largest new piece.
- Reach the input cap in a node-against-chain run. The cap is a compile-time
  constant on every side, so it takes a devnet and builds at a small one.
  Sealing at the cap, the last input slot's opening and the last stride are
  pinned below that. (`test-harness.md`)
- Identify the reference CLI by package digest instead of its version string,
  which cannot tell the release from its pre-releases or from an unreleased
  upstream build. (`test-harness.md`)
- Two honest nodes on different keys defending one epoch against one
  adversary, in the harness: no test has run two sling nodes at once.
  (`test-harness.md`)

## Code the sequencer and the sling node share

The node arrived with its own copies of code the sequencer also has: both read
InputBox logs from an L1 provider, split ranges, retry, redact endpoint URLs
and submit transactions. This is the kept list of what to share, in the order
to do it. It was made by reading both programs in one tree on 2026-12-05;
sizes are estimates, and each entry is to be rechecked before it is acted on.
The three copies of the range split (the sequencer's reader, its watchdog and
the node) name each other in comments until then.

### Small ports, no crate

Each is a fix one program has and the other lacks.

- Mempool answer wordings, each way: the sequencer gains the node's
  replacement wordings (Erigon's among them), the node gains two of
  Nethermind's. The sequencer's `is_pending_tx_conflict`
  (`l1/submitter/poster.rs`) matches "known transaction" anywhere, which also
  matches "unknown transaction type 0x7e"; the node anchors the match and
  tests that case (`provider.rs`). Keep the anchored form.
- The sequencer stops taking its private key as a command-line flag
  (`commands/config.rs`). The node removed its own because any local user can
  read a process's arguments.
- The node takes the sequencer's rule for remote endpoints: https unless
  loopback or explicitly allowed, and no redirects (`l1/provider.rs`). A lead
  to verify: the node's URL redaction leaks the key when a server echoes only
  the path or the query.
- The sequencer's supervisor recipe (`sequencer/docs/running.md`) prevents a
  restart on 30 and ABRT only. A restart cannot help its 2 (a usage error) or
  its 40 (wipe the data directory and run `setup --recovery`) either. The
  node's README has `2 30 40`.
- The sequencer's test Anvil keeps block states on disk; the node's harness
  starts Anvil with `--max-persisted-states 0`.

### One shared crate for reading L1, in three steps

The owner decided that the input reader becomes a crate both programs link,
after the arrival. The crate gets a top-level directory named for its
subject, as `machine/` is, which already holds the code that belongs to
neither product. It goes under neither `sequencer/` nor `sling/`, and into no
general `crates/` or `shared/`.

1. The client code that carries no policy: the retry rule, URL redaction,
   error text, and the order of the client's layers (about 230 to 320 lines
   out of the sequencer's `l1/provider.rs`; the node deletes about 115 of its
   own). No parameters. Timeout, HTTP version, idle pool, redirects and the
   https rule stay in each program: each is argued differently on each side.
2. The ordered ranged log fetch, for any event type (60 to 150 lines). It
   replaces the sequencer's `bisect` and `into_l1_order` and the node's
   `logs_bisecting`. It refuses a log without a block position, and it cuts a
   range as the sequencer does (an odd range's extra block to the left half,
   and no query for an empty range), so the vector shared with the watchdog
   checks it. It needs one test the copies do not have: that the sub-ranges
   asked cover the range exactly under random failures.
3. The input reader's window: the fetch plus the completeness check (index
   contiguity, the count at the head, and the rule for a window's end), with
   the dense index as a parameter so that it also serves the node's
   `EpochSealed` (150 to 300 lines). The caller gives the window's end: the
   sequencer the head, the node its chunk. Neither program changes behaviour.

Not planned: one ingestion core that both reading loops are written around.
Their storage, error models and work after the fetch differ. Revisit after
step 3 has run in both programs.

Open with it: what the node does on a log without a block position (fail the
tick and page, or exit), and whether the node takes the sequencer's refusal of
an InputBox below version 3.

### On a named event

- A test-support crate under a top-level `tests/`, made with the first
  full-stack test and from what that test needs: the Anvil starter over a
  dump, address reads, the key list, the binary lookup, a bounded wait, a
  process wrapper. It must not depend on the wallet, `sequencer-core` or the
  node.
- A signer crate (key from the environment or a file, KMS behind a feature):
  when a sequencer binary meant to be deployed exists.
- The sequencer's funding check (the node warns before its key runs dry, the
  sequencer does not) and the node's single retry with the tip raised: at the
  first deployment. The second is a fee policy decision.

### Stays apart

The two transaction lanes with their replacement arithmetic, gas headroom and
fee oracle (the node is under deadlines, the sequencer under cost and
recovery); the HTTP client's settings, block tags, the chain id check and the
submit endpoint; logging and error style; exit-code constants, data directory
locks and transaction helpers; each harness's own subject. There is no merged
operator page either: exit 40 asks for an operator in both, with opposite
procedures (the sequencer's is to wipe the data directory and run
`setup --recovery`; the node's README says never to wipe the only node's
directory in place).

## Build, dependencies and release

Written on 2026-12-08, when the sling node arrived; each entry names what was
read or run.

- Publish the crates, after a review of versioning, release and distribution.
  The facts it starts from: no crate of this repository is on crates.io; on
  crates.io the name `sequencer` is another project's; a published crate
  cannot depend on an unpublished one, so `sequencer` and `sequencer-core` go
  together; today an application depends on a git tag and builds the library
  with its own lock and profiles; the machine bindings are wanted by projects
  outside this repository.
- Set the workspace version at the first tag on the 3.0.0 line. The owner
  agreed on 2026-12-15; nothing is built. The workspace version
  (`[workspace.package]` in the root `Cargo.toml`) is 0.1.0 at every tag
  today. From that tag on the release pull request sets it to the tag's
  number, by hand. One thing reads it: the sequencer's command line prints
  it for `--version` (`sequencer/sequencer/src/harness.rs` and
  `sequencer/c-app-sequencer/src/lib.rs`), so the example a release ships
  and an application built on the library both say `0.1.0` today. The node
  does not read it: it takes its release name from the tag at build
  (`CARTESI_SLING_RELEASE`, set in `.github/workflows/release.yml`), and
  keeps doing so. Nothing checks that the version and the tag agree. Open:
  whether the release workflow refuses a tag that differs; what that would
  protect is the `--version` above. A lead, not tested: a bump of the
  version alone may move the guest image's hash, since the version goes
  into the metadata Cargo gives the compiler for each crate. Measure the
  hashes before and after, before it is done. The API document's version is
  not part of this (the comment beside it in `sequencer/openapi.yaml`).
  This does not replace the entry above: publishing still needs a version
  per crate.
- Bump the Rust toolchain (`rust-toolchain.toml`). A new compiler moves the
  guest image by itself, so it goes in alone, with the image hashes before and
  after.
- sha2 0.11 in the sequencer: it drops the `io::Write` implementation through
  which a snapshot file is hashed (`egress/api/snapshot.rs`), so it is a source
  change in that code. Take it when alloy moves to that line, which is when
  the 0.10 copy leaves the graph.
- The node links two TLS stacks for its KMS signer. `aws-sdk-kms` is built
  with its `rustls` feature, which brings hyper 0.14, h2 0.3, rustls 0.21 and
  rustls-webpki 0.101. `aws-config`'s feature of the same name brings the
  current ones (hyper 1, rustls 0.23), and the signer builds its client from
  `aws-config` (`sling/node/src/kms.rs`). `cargo deny check advisories`
  (0.20.2, run on 2026-12-08 in a container) reports seven advisories on the
  three older crates, certificate verification among them
  (RUSTSEC-2026-0258, -0346, -0349, -0098, -0099, -0104 and -0382); CI
  reports advisories without failing. A lead: dropping the feature from
  `aws-sdk-kms` takes them out of the build. It needs one run against AWS
  KMS over HTTPS, which no test here makes: the KMS test's LocalStack is
  plain HTTP. The same run reports RUSTSEC-2026-0387 on crypto-bigint 0.5,
  which main already has through elliptic-curve 0.13 (the k256 0.13 line).
- The sequencer's rules out of the root `AGENTS.md` into a
  `sequencer/AGENTS.md`, beside `sling/AGENTS.md`, so that work on the node
  does not load the sequencer's invariants.
