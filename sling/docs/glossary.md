# Glossary

This is the sling node's vocabulary; terms marked (code) appear verbatim in
the node's identifiers. PRT's vocabulary (ustep, meta-cycle, leaf, level,
stride, and the rest) is defined in cartesi/dave, `docs/glossary.md`, and
the consensus contract's terms (settlement, sentry, guardian, and the rest)
in cartesi/rollups-contracts, `docs/dave-consensus.md` and the interfaces'
NatSpec it names; the entries below use those terms as plain words.

## Machine

- awaiting input: an `RX_ACCEPTED` manual yield. At an input boundary, the
  fused transition feeds the pending input and executes the first ustep.
- snapshot: in this node, always stored in a directory named by the machine
  root hash.

## Commitment

- repetitions (code): how many consecutive identical leaves one run stands
  for (padding after an input boundary or terminal state); builders carry
  runs of equal leaves as (hash, repetitions) in memory.
- boundary, snapshot gap (code: `log2_window_span` names the input
  window's width): a boundary is the machine at a window start; the runner
  keeps one every `--snapshot-gap-inputs` inputs (the snapshot gap) and
  dispute positioning adds the disputed input's.
- quartet (code): (epoch, stride, height, shift), the identifier of one
  Merkle node of a commitment tree; the node's quartet cache (`sling_nodes`)
  is keyed by it. A level root is the quartet of shift 0 at full height.
- seam 1, seam 2: the input budget's last cycle (mcycle == imcyclemax). At
  seam 1 an `RX_REJECTED` yield still reverts at the closing reset; at seam
  2 an `RX_ACCEPTED` yield still takes the next input, because the step
  reads only the pending yield. The node, the emulator's collector and its
  CLI follow the step at both since v0.22 (computation-hash.md, Where
  implementations must agree).
- collect API, bulk collector: the emulator's
  `cm_collect_uarch_cycle_root_hashes` and `cm_collect_mcycle_root_hashes`,
  which run a span and return its sampled roots in one call (wrapped in
  `machine/bindings/cartesi-machine/src/machine.rs`, their results in
  `types/collect.rs`). The node calls only the uarch
  collector (code: `Collector::Bulk`); the mcycle collector is bound but
  unused. It builds tall leaves (stride 0, height 28 or more: the two-level
  table's leaf level, heights 38 and 30) with it, bundled per big cycle;
  every other quartet, every
  three-level leaf included, is stepped. `Collector::Stepped` steps tall
  leaves too, as the collector's test reference. The release CLI is
  built on the same collectors, so it is not an independent oracle.
- span vs mask naming: the primitive field widths come directly from the
  emulator's rollup constants, and `Structure` derives the input-window and
  ruler widths from them. The node defines no field masks: its code speaks
  `Structure` log2 fields and `Position` coordinates.
- stratum, stored fanout (code: `PRECOMPUTE_LEVELS`): when the quartet
  cache misses, it stores the quartet and its descendants down to 8 levels
  below it (511 rows). That block of levels is a stratum, and a descent
  through a tall tree computes once per stratum it enters.
- release corpus: the computation-hash corpus published with the pinned
  emulator release, cases with the roots that release computed. The node's
  hashes are held to it (`just sling test-computation-hash-corpus-node`),
  and so is the release command line
  (`just sling test-computation-hash-corpus-cli`).

## Rollups / node

- input index boundary (code: input_index_boundary): exclusive global
  input index where an epoch ends.
- settles (code: `MachineValidityProof::settles`): whether a final state can
  be staged, the contracts' validity predicate: a manual `RX_ACCEPTED` yield.
- defend, never stage: the node records and defends every epoch's true
  final state, settling or not; only staging asks `settles`, and an epoch
  that cannot settle is held with an error (epoch-lifecycle.md).
- hero / sybil (tests): the honest player under test / a dishonest player
  defending a corrupted commitment. Hero is also the node's name for its
  dispute module (`sling/node/src/hero`): the paper's term for the honest
  validator.
- P1, P2: the node's failure policy
  ([node-architecture.md](node-architecture.md)). P1: an adversary that can halt or stall the honest node deterministically makes N
  honest nodes protect like zero, so no check may reject what the contracts
  can produce or the trusted application can process. P2: spend distrust
  where a lie would be silent, not where it would fail loudly.
- Solid, Foam (code: `Solid` in `tournament/reader.rs`, `foam` in
  `hero/actor.rs`): the tournament reader's two views. Solid is the event
  fold through the finalized block, kept in memory between ticks; Foam is a
  disposable clone extended to the latest block for one tick's
  deadline-sensitive actions. A join goes only to a tournament Solid holds.
- G, T, C: the dispute game's three time budgets (cartesi/dave,
  `docs/dimensioning.md`). G is what one response gets to be included and
  executed, five minutes (`escalation.rs`). T is the supported time to
  build the commitment for one inner tournament. C is the censorship
  budget, cumulative and never refilled, of one root dispute and its
  descendants: a delay past an action's G is charged to it.
- crossing (code: `Positioner::cross`): dispute positioning across whole
  inputs on copy-on-write clones of the runner's chain; a rejection resumes
  from the pre-input clone, and only the disputed input's boundary is stored
  and registered, since every later action of that dispute stays inside
  that input.
- garbage collection (code: `hero/gc_planner.rs`, `gc` in identifiers):
  the node's name for what cartesi/dave's glossary calls elimination,
  removing timed-out matches and expired or no-winner child tournaments,
  which anyone may do, so that a dispute's progress does not depend on
  their claimers. The node plans at most one such call on a tick where it
  has no response of its own to send (epoch-lifecycle.md).
- tail adversary (code: `Tail`, test-only): the anvil harness's adversary,
  the production Hero over a source whose every leaf from one meta-cycle on
  is a fixed wrong value, never stored and unprovable, so it loses by STEP
  or timeout.
- commitment semantics (code: `COMMITMENT_SEMANTICS`): the version of the
  leaf rules a store was built under; bumped on any change to leaf values or
  transition shapes, so an older store is refused, not reused.
- Storage (code): the SQLite-backed storage layer all node workers
  share.
- sling node: the PRT validator node. The name covers the
  `cartesi-sling-node` crate, binary and
  release asset, the `CARTESI_SLING_` prefix of its environment variables,
  and the schema's tables (`sling_config`, `sling_nodes`). The geometry
  module itself is named `engine`.
