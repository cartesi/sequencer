# How the node builds the computation hash

The computation hash (also called the commitment) is the object the whole
dispute protocol argues about. Its definition - where a leaf sits, which
machine transition produces it, and the tournament levels - is in
cartesi/dave, `docs/computation-hash.md`; read that first. This document
says how the sling node builds it: its coordinate code and startup checks,
how it computes leaves at each level and stores them, the transition proofs
it sends, and the tests that hold it to the step. It is the single most
arcane part of the node; read this before touching `sling/node/src/engine/`
or `sling/node/src/storage/rollups_machine.rs`.

> Verify claims against the code. Primary sources:
> `machine/bindings/cartesi-machine/src/constants.rs` and
> `sling/node/src/engine/{structure,ruler,stf}.rs`.

## The meta-cycle coordinate system

The meta-cycle, a position in an epoch's computation carved into input
index, big cycle and ucycle, is defined in cartesi/dave,
`docs/computation-hash.md`. The primitive field widths come from the
emulator's rollup constants; `Structure::PRODUCTION` composes them into the
node's coordinate system.

`Structure::decompose` (`engine/structure.rs`) is the one decoder and
authority for the field layout.

Primitive widths are referenced directly through
`cartesi_machine::constants::rollup`. The node derives the input-window
and ruler widths from them in `Structure` and defines no field masks.

The deployed `CartesiStateTransition` publishes `CM_MARCHID` and
`UARCH_PRISTINE_STATE_HASH` (cartesi/dave, `docs/computation-hash.md`).
Node startup compares the deployed `CM_MARCHID` with
`CM_MARCHID` from the Cartesi Machine header the node was built against,
before opening or initializing local storage; a bindings test keeps that
header and the linked library on one version.

Node startup requires three hashes of the uarch state's node to be equal:
the seed image's (T: the template's, or the settled state's a new data
directory starts from), the deployed `UARCH_PRISTINE_STATE_HASH` (S) and the
linked library's pristine uarch hash (H). Every start refuses S != H beside
the `CM_MARCHID` check, as an incompatible deployment, before opening local
storage; T != H is refused at image inspection (below), which runs only when
a new data directory is seeded; each refusal names the
pair that disagrees. Inspection first refuses a template whose hash tree is
not Keccak-256, under which T cannot equal H and the uarch cannot run. The
emulator's C API exports H (`cm_get_uarch_pristine_hash`) and the node's
coordinates (`CM_UARCH_STATE_START_ADDRESS` 0x400000 and
`CM_UARCH_STATE_LOG2_SIZE` 22), and the Rust bindings read all three from it.
This repository holds no contract source to compare these constants with:
PRT's `CartesiStateTransition` defines them from the emulator's constants
(cartesi/dave, `src/state-transition/CartesiStateTransition.sol`), and its
interface, `ICartesiStateTransition`, which the contracts crate binds,
declares the two getters. The deployed code of the pinned
rollups-contracts release is the reference, and the startup comparison
above is the node's check (`args::discover_deployed_tournament`).
The bindings test
`uarch_pristine_hash_is_what_a_uarch_reset_restores` holds H to what a uarch
reset writes.

## The leaf sequence

The leaf sequence and the three transition shapes are defined in
cartesi/dave, `docs/computation-hash.md`. `Ruler::prove_transition` mirrors
the shapes on the proof side, through the same `Position` predicates the
ruler steps by.

The node's computation source owns transition-proof preparation: it replays
to the disputed position, checks the sealed agree-state hash, generates the
witness, and checks the claimed post-state hash before returning bytes. Hero
selects the position and its side's claimed state from the match. A mismatch
is a local preparation error; no proof action is submitted.

The node carries the padding inside a big cycle as a run's `repetitions`,
held in memory only.

The definition assumes the deployed step's pristine uarch at every
big-cycle boundary. The node relies on it twice: the big
machine runs whole cycles without touching the uarch, and one captured idle
span stands for every later one.
The node refuses a template with custom uarch code at
startup, before it touches the data directory: a template is a big-cycle boundary, so the
hash of its uarch state's node must be the linked emulator's pristine uarch
hash (T == H above). Startup also requires the deployed step's
`UARCH_PRISTINE_STATE_HASH` to be that hash (S == H), so the template
carries the uarch every on-chain reset restores.

## Checkpoint and revert

Rejected-input substitution, the uarch reset's replacement of the machine
root by the recorded pre-input root, is defined in cartesi/dave,
`docs/computation-hash.md`. The logged reset returns the canonical
substituted root but leaves the physical emulator with only its uarch
reset. The node reloads the pre-input snapshot after logging or executing
a rejected reset. Its equivalent big-machine run shortcut performs the same
reload when it observes `RX_REJECTED`, so subsequent execution begins at
the canonical state.

Off-chain, `MachineStf` mirrors this with a pre-feed snapshot per fed input;
its reset, logged-reset, big-run and bulk-collection paths all apply the
conditional physical reload. The bulk collector reports a rejection itself
from a revert tail, the idle period the node collects from the pre-feed
machine.

## Building the levels

The tournament levels, each with a leaf stride (`log2step`) and a tree
height, and the deployed two-level and devnet three-level tables are
defined in cartesi/dave, `docs/computation-hash.md`. So is the fact that a
nested join costs, irreducibly, one full replay of the gap computing every
leaf at the child stride. The node's engine changes only what happens after
that build: it keeps 8 levels of the tree and recomputes sub-slices of the
same leaves on deeper descents - a disk/recompute trade below the
root, never a cheaper root.

The node's ruler (`sling/node/src/engine/ruler.rs`) generates leaves in two
regimes:

- Coarse sampling (`log2_stride >= 20`): run the big machine
  `stride / 2^20` big cycles at a time, one leaf per stop; when it reaches an
  input boundary or terminal state, pad the rest.
- Uarch sampling (`log2_stride < 20`; the leaf level's is 0): run uarch
  spans: one leaf
  per uarch step until uarch halt, pad to 2^20 - 1, append the post-reset
  state as the span's last leaf. Rejected-input substitution is already part
  of that reset state.

A stride-0 quartet tall enough that its 8 stored levels stay above big-cycle
granularity (a two-level leaf commitment is 2^38 transitions) is built from
one root per big cycle. The node takes the active cycles' roots from the
emulator's uarch collector (`cm_collect_uarch_cycle_root_hashes` bundled at
2^20, so each mcycle's entries end with its cycle's root), and an idle
stretch steps one captured span and repeats its root. The tree is the one
stepping every span would build. It is built span by span over the bottom
stratum of its stored fanout (256 spans, 1024 big cycles each at height 38),
storing each span's row as it completes, so a killed build keeps its
finished spans and the next one resumes after them; those rows are ones a
whole build stores anyway. Only such tall quartets use the collector, so
only the two-level table's leaf level does, at its top two fanout strata
(height 38, and height 30 when a descent rebuilds below the stored fanout):
every other quartet, every leaf of the three-level table (height 27)
included, is stepped through
`Ruler::collect`. `Collector::Stepped`, which steps a tall build as well, stays
permanently as the collector's test reference. An input delivered at mcycle
2^64 - 1 (a template preset there, or centuries of machine time) leaves no
cycle to run: its saturated budget makes the fed machine an overflow fixed
point, and the collector returns that fixed point's opening period, as it
does for a template preset halted with an input yield pending. The release
corpus carries the case (`uarch-budget-seam-accept-input-1`). Memory is one
collection call's roots, one span's roots and the 256 span roots, and an idle
stretch costs one captured big cycle per stratum span it covers (at most 256
per build) however long it is.

The node computes level-0 leaves eagerly while processing
inputs, at the root stride of the deployed tournament table (pinned at
initialization; 2^44 under three levels, one leaf per 2^24 big cycles, and
2^38 under two, one per 2^18) and
folds each closed window's runs into its window-root quartet row as
it commits - the unfolded runs are never persisted. At dispute time
the dispute source (`engine/dispute.rs`) serves level 0 at or above window
granularity from those
rows plus fixed-point padding math; everything below window
granularity - and every deeper level - is computed lazily by
re-running the machine, and cached as merkle nodes in the quartet
cache (`sling_nodes`, keyed by epoch, stride, height, and shift).

Before opening its database, the node reads the deployed tournament
factory's whole level table and refuses to start unless it passes the
geometry validator (the root spans this 92-bit ruler, levels tile, the leaf
stride is zero); it compiles in no stride. Initialization pins the table, and
level-0 sampling uses the pinned root stride. Each clone's immutable
descriptor is checked against its pinned row when the recursive dispute
reaches it ([node-architecture.md](node-architecture.md) has the startup
detail).

One subtlety (the ruler's fused feed transition): a machine snapshot taken at
an input boundary sits awaiting input. That boundary state is the implicit
hash for the next span, not its first leaf; the builder must feed the pending
input before executing the first ustep.

## Where implementations must agree

The same leaf sequence is computed by:

1. the node (`sling/node`: level 0 eagerly in the machine
   runner, `Ruler::collect` folded per window in `storage/advance.rs`, and
   dispute levels lazily in `engine/`; its tall leaves, two-level only,
   come from the emulator's collector, the lineage the CLI shares, while
   stepping, everywhere else and as `Collector::Stepped` in tests, stays
   independent of it), and
2. implicitly, the on-chain state transition (one leaf transition at a
   time).

Roles: Solidity is the authority for one transition (cartesi/dave,
`docs/computation-hash.md`). The release corpus is immutable conformance
evidence; the release CLI replays it through the emulator's collectors, so it
is not independent of the node's bulk path. The node's stepped path is the
lineage independent of those collectors. The toy spec (`engine/spec.rs`)
checks the node's geometry against a literal oracle.

Until the node left cartesi/dave, a second client there, written in Lua,
computed the same sequence, and end-to-end scenarios compared the node's
commitment with its own every epoch. Neither was brought to this
repository. No test here compares the node's whole commitment with one built
by other code, except through the emulator's command line
(`sling/node/tests/engine_machine.rs`).

The node's Merkle container is a port of that Lua client's builder, so the
emulator's frontier, through the release corpus, is the independent check on
how repeated runs fold into roots; that is one reason the node keeps its
persisted quartet rows rather than porting the emulator's frontier forest,
which holds the same tree in memory.
Agreement alone is not evidence (at seam 2 the node and an earlier release
CLI once agreed and were both wrong), so a golden is regenerated only
after its differential passes.

The emulator's collector and its CLI follow the step at both input-budget
seams since v0.22 (cartesi/dave, `docs/computation-hash.md`). The release
corpus carries both seams with a later input, which the node's
builds match. Where the release CLI still disagrees with the step, the step
wins and the case is named here and kept out of the reference answers, until
a tagged release carries the fix (cartesi/dave, `docs/todo.md`, Upstream,
tracks the second):

- A uarch at its last cycle with the halt flag clear: the CLI refuses the
  machine, where the step defines an identity step.
- A template preset halted with an RX_ACCEPTED yield pending: the CLI does
  not deliver the input, where the step does, and the state after differs
  (observed on v0.23.0).

A third disagreement changes no commitment: at the first position of an
input on a machine that has halted or thrown, the CLI logs no delivery of
the input, so its proof differs while the states before and after agree.

The node's own seam tests and their replay through the deployed step
(`sling/node/src/harness/witnesses.rs`) stay as the evidence that does not pass
through the emulator's collectors.

One node setting shapes the node's leaf builds without changing any value:
per-step leaf hashing runs with the hash tree serial (`runtime_config`,
`engine/machine_stf.rs`). It answers v0.22, whose hash tree went parallel by
core count rather than by work, which made a per-step hash about nine times
slower (about 110 us against 12 us on 18 cores). v0.23 sizes its thread pool
by work: the least of the configured concurrency, the hashes to do divided by
300, and the block count. Measured on v0.23 (macOS, 18 cores), a ustep with
its root hash takes about 12 us with the setting or without it, so whether
leaf builds still need it is a lead, open until a Linux run without it.

Any divergence between (1) and (2) means an honest node loses a
dispute it should have won.

A change to leaf values or transition shapes (terminal rule, feed and revert,
sampling, strides) must bump `COMMITMENT_SEMANTICS` in
`sling/node/src/storage/sql/schema.rs`, so stores built under the
old rules are refused instead of reused.

The ruler's unit tests use a small scripted machine to enumerate complete
epochs. A literal window/cycle/slot oracle checks stepping and sampling;
cache and proof tests also use trees built from those checked runs. This
separates geometry errors from machine behavior, but does not establish that
the script models Cartesi correctly. The real-machine differentials
(`sling/node/tests/engine_machine.rs`) and the replay of the node's witnesses on the
deployed step (`harness/witnesses.rs`) provide that separate evidence. The
scripted
machine and its proof markers are compiled only for unit tests.
