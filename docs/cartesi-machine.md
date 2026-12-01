# Cartesi Machine Facts We Rely On

The canonical application runs inside the Cartesi Machine (CM). The watchdog
drives it, the canonical guest is built for it, and setup reads a base
machine's `state` and `scheduler` inspect reports when it rebuilds from one
([cockroach recovery](recovery/cockroach.md);
[reading a stored machine's export](#reading-a-stored-machines-export)).
This page records the CM behavior those components depend on,
especially behavior that is easy to assume wrongly. Everything here holds for
the pinned version (`CARTESI_MACHINE_VERSION` in
[`toolchain-pins.env`](../toolchain-pins.env), currently v0.23.0) and was
checked against the emulator source at that tag. Re-check it, and the Dave pin
under [rollup host semantics](#rollup-host-semantics), on every bump of either.

## Versions are all-or-nothing

A stored machine records a config archive version (9) and the emulator's
machine identifiers (`marchid` 23, and `mimpid`, major × 1000 + minor); loading
rejects any mismatch, and nothing converts a stored machine to another version
(`skip_version_check` skips only the identifiers). A bump to another minor
release therefore invalidates every stored image, release tarball, and
watchdog checkpoint: rebuild the canonical images and the watchdog test guest
(the recipes reuse an image that exists), and start each new deployment's
watchdog from a new state directory
([upgrades](watchdog/operator-deployment.md#upgrades)). A patch release of the
same minor loads them and, by the emulator's design since 0.15.2, keeps the
root hash; the pins name the exact release all the same. The kernel and guest
tools are the ones the emulator release's `dependencies.lock` names, and move
with it: kernels are
[`cartesi/linux`](https://github.com/cartesi/linux/releases) releases named by
kernel version, guest tools are `machine-guest-tools` releases;
`scripts/verify-toolchain-pins.sh --upstream` checks the pairing. The
development shell pins the same emulator through the parent flake.

**A deployed application is pinned to its emulator version.** Its on-chain
template hash is the root hash of a machine built with one emulator release,
and the machine identifiers are part of that hash. A machine rebuilt with a
release of another minor has a different root hash, and the old release's
stored machines do not load; within a minor, only the pins enforce the
release. Every canonical machine for a deployment, the watchdog's
included, must run the release its template was built with; moving to a new
emulator release means a new application deployment.

**What moves the template hash.** The hash covers every byte of the stored
machine, so it moves when any input to the image moves, even when behavior does
not:

- the emulator's minor release, even with every other input fixed (the machine
  identifiers and the microarchitecture's state are part of the root hash, and
  execution fixes change what runs), and its kernel (`toolchain-pins.env`);
- the rootfs: what [`mkrootfs.py`](../sdk/guest/rootfs/mkrootfs.py) puts in
  it (the busybox of `BUSYBOX_SHA256`, `cartesi-init` from the
  `machine-guest-tools` submodule, `xhalt`, and two account files), and
  `xgenext2fs`. Nothing in it comes from a package repository or runs at build
  time, so the rootfs is a function of pinned bytes;
- whether the cross toolchain has `rust-src`: with it, rustc embeds local
  standard-library paths in panic locations instead of the remapped
  `/rustc/<hash>/` ones. cross 0.2.5 adds it only on a run after the one that
  installs the riscv64 target, so the guest recipes install both first
  (`cross-toolchain`) and a cold build is reproducible;
- the dapp binary: the `rust-toolchain.toml` channel, every `Cargo.lock` entry
  in `canonical-app`'s build graph, the cross image digest in
  `examples/canonical-app/Cross.toml`, `CROSS_VERSION`, libcmt's sources in the
  submodule (the cross image's C compiler builds them), and the static-linking
  flag in `.cargo/config.toml`. The build graph
  includes the proc macros and build-dependencies that only run on the host
  (`syn`, `bindgen` for libcmt, `ruint` for the fee table): a version bump
  anywhere in the graph can move the binary, most likely because each crate's
  metadata hash covers its dependencies and feeds symbol names and code
  layout. The host half of
  the graph is `x86_64-unknown-linux-gnu`, cross's container, whatever the
  machine; `cargo tree -p canonical-app --target all -e normal,build` lists a
  superset from any machine, and an update outside it leaves the binary
  byte-identical;
- any source change in a guest crate (`sequencer-core`, `sdk/guest/*`,
  `examples/app-core`, `examples/canonical-app`), even in code the guest never
  calls: recompiling a crate shifts its constants and code layout.

The checkout path does not enter the hash, and `just canonical-print-build-hashes`
prints all four inputs to compare; compare cold builds, since a warm `target/`
can hold crates compiled before `rust-src` arrived. A move that is meant to preserve behavior is
checked against [`tests/fixtures/consensus_vectors_v2.json`](../tests/fixtures/consensus_vectors_v2.json),
which pins the consensus bytes (EIP-712 hashes, signature recovery, SSZ, fee
table, output payloads) natively, and whose guest scenarios `canonical-test`'s
golden cases replay in the built image, comparing every output and inspect
report ([conformance](protocol/scheduler-semantics.md#conformance)). The
fixture is never regenerated: a mismatch is a behavior change to explain. A release that moves the hash says so, and deployed
applications keep their old image, which the watchdog checks against the
on-chain hash.

## Rollup host semantics

The Solidity step defines the per-input transition: Dave treats it as the
authority, and the release CLI as no independent reference (Dave's
`docs/computation-hash.md`). The watchdog follows two pinned implementations of
it: Dave's sling node, `MachineStf` (`feed`, `run_big`, `restore_rejected`,
`terminal_fixed`, `manual_yield_reason`) at dave@v3.0.0-beta.1, and the v0.23.0
CLI's epoch driver without a hash builder (`run_advance_state_epoch` and
`run_advance_state_input`, running `run_to_stop` with the null builder), which
is the test oracle. They differ only at the corners stated below, at the rule
each qualifies; there the watchdog follows the step and sling, apart from the
deliberate differences the
[watchdog README](watchdog/README.md#why-it-is-built-this-way) lists.

| Guest outcome after an input | Host action |
|---|---|
| `RX_ACCEPTED` manual yield | commit the input's state |
| `RX_REJECTED` manual yield | restore the pre-input snapshot |
| `TX_EXCEPTION`, halt, any other manual yield, or mcycle overflow | fixed point: the machine stays there forever, with no revert |

A pending manual yield decides the outcome, as the step reads it: an
`RX_ACCEPTED` yield takes the next input and an `RX_REJECTED` one reverts, even
on the budget's last cycle or on a machine preset halted. A halt or an
exhausted budget is a fixed point only with no yield pending (sling's
`MachineStf::terminal_fixed` at dave@v3.0.0-beta.1).

A host classifies a pending yield as the step does: `iflags.Y`, then tohost's
device, command and reason, never its data field (sling's
`MachineStf::manual_yield_reason` at dave@v3.0.0-beta.1). A guest that
bypasses libcmt can declare any data length, and `receive_cmio_request` clamps
it to the 2 MiB TX buffer, on automatic yields too. The CLI reads every yield
through it: it reverts a rejection and ends the epoch at an exception whatever
length they declare, and aborts at an accept that does not declare the 32-byte
outputs Merkle root. `iflags.Y` under another device or command, which only a
preset template carries, is a fixed point.

The emulator's run break reason ranks a halt first (halt, then manual yield,
then an exhausted budget), and the CLI's epoch loop follows it. The two orders
differ only on a preset image with both `iflags.H` and `iflags.Y` set, which
execution never produces and our image recipes reject
(`--assert-rolling-template` exits 2 on it): the step delivers the next input
and the machine then stays halted, while the CLI ends the epoch at the halt, a
case Dave's `docs/computation-hash.md` lists, as an unverified lead, among the
CLI's named exclusions.

- The host reads the root hash, snapshots, then sends the input together with
  that root as the *revert root hash*. At an `RX_ACCEPTED` yield the emulator
  refuses an advance without a revert root hash or with one that differs from
  the current root, and at any state it refuses a revert root hash on any
  other response. Every other undeliverable response is a silent no-op that
  leaves the machine unchanged, like the logged and proven transition: no
  pending yield, an advance at any yield other than `RX_ACCEPTED` (an
  unreverted rejection included), or data larger than the 2 MiB RX buffer.
  Only delivery clears `iflags.Y`. Sling asserts an `RX_ACCEPTED` header
  before sending, and the CLI trusts the last yield it read; neither checks
  afterwards. At an `RX_ACCEPTED` yield the one undeliverable advance is data
  over the RX buffer, which both take as an accept with the state unchanged.
  No chain input reaches it: the pinned InputBox (rollups-contracts
  `ROLLUPS_CONTRACTS_VERSION` in `toolchain-pins.env`) refuses an encoded
  input over 65,536 bytes (`InputTooLarge`; Dave's
  `LeafTournamentGasFixture` pins the same bound).
- Each delivered advance sets the budget `imcyclemax` to the current mcycle
  plus 2^48 − 1, saturating at 2^64 − 1. Exhausting it with no halt or yield
  pending is a fixed point, not a reject. At realistic speeds this takes days,
  so a stuck guest shows up as a hung host long before the budget ends. A
  machine fed at a saturated cycle counter, which only a preset template
  carries, takes the input and is at that fixed point at once.
- An inspect query is legal only at an `RX_ACCEPTED` yield and runs on a
  snapshot the host discards. Inspect execution is never part of canonical
  history, and its single report is bounded by the 2 MiB CMIO TX buffer. The
  emulator itself delivers an inspect at any pending manual yield; the host
  enforces `RX_ACCEPTED` (the CLI asserts it).

A fixed point is permanent: once the canonical machine reaches one, no later
input is ever processed for that application. The inputs still arrive: sling
records each later input as a window that carries the frozen state and
defends the epoch, which can never be staged (Dave's `docs/epoch-lifecycle.md`),
and the CLI ends the epoch at the fixed point. Both hold the same state.

Epochs change no machine state. Under Dave each epoch starts from the previous
one's final state (`DaveConsensus` instantiates the next tournament from it;
sling's `roll_epoch` re-registers it as the next epoch's first snapshot) and
at the input after its last: sealing takes at most 2^24 pending inputs and
leaves the excess to later epochs (Dave's `docs/epoch-lifecycle.md`). So the
uninterrupted InputBox sequence is the machine's history.

An epoch's inputs are an InputBox index range, not a block range.
`DaveConsensus` seals each epoch at the input count read in the transaction
that seals it (its constructor for epoch 0, `acceptStagedTournamentResult` for
every later one), so an epoch can end inside an L1 block. The last finalized
machine, whose root `getLastFinalizedMachineMerkleRoot` returns (zero before
the first acceptance), has consumed exactly the inputs below the current sealed
epoch's `inputIndexLowerBound`, read when the previous epoch was sealed. Take
that position from the chain. The machine keeps only the last input it took,
in the receive buffer ([the guest side](#the-guest-side)), so for a guest that
never rejects, as ours (a batch the scheduler drops is still accepted), that
input's `index` plus one cross-checks the position. After an `RX_REJECTED`
input or at a fixed point the buffer lags, and no root locates a state either,
since both repeat roots. Sling keeps only the newest finalized machine, ingests
only L1-finalized blocks, and serves stored machines only as files.

## Storage, sharing, and snapshots

- **Loading** defaults to `SHARING_NONE`: every backing file is mapped
  privately and never modified, under a shared `flock`. `SHARING_ALL` maps the
  files shared and runs the machine in place on disk, under an exclusive
  `flock` on each writable file (read-only ranges keep a shared one), so one
  directory cannot be open both ways at once. `SHARING_ALL` refuses a writable
  range whose backing file has no write permission or more than one hard link.
- **`store`** writes every range in full as sparse files and `config.json`
  last, refuses an existing directory, and does **not** fsync. Durable
  publication uses `sync_stored` (fsyncs files, the directory, and its
  parent), then `rename_stored` (atomic, no-replace, fsyncs both parents).
  `sync_stored` fails while a running machine maps any of the files for
  writing; a `SHARING_NONE` machine does not block it.
- **`remove_stored`** takes a mode and syncs the parent. `REMOVE_STORED`, the
  Lua default, removes an empty directory or one that holds only the files its
  `config.json` names. `REMOVE_FORCED` removes any regular files, which an
  interrupted store or clone needs: it has no `config.json` yet.
- **`clone_stored`** reflinks writable files (`clonefile` on macOS APFS,
  `FICLONE` on Linux btrfs/XFS) and hard-links read-only ones. It falls back
  to a sparse copy where the filesystem cannot link: on `ENOTSUP` or `EXDEV`
  for any file, and on `EPERM` or `EMLINK` for a read-only one. Any other
  refusal fails the clone. It is cheap only on copy-on-write filesystems. It
  hard-links only files without write permission, so a clone still loads with
  `SHARING_ALL`; a copy hard-linked by hand (`cp -l`) does not.
- **A directory a machine ran in place** is valid once `destroy` succeeds and
  durable only after a later `sync_stored`; discard it if the process stops
  first. A clone taken before that sync is valid only if the filesystem clones
  changes not yet written to disk. The watchdog's per-input snapshot is such a
  clone, and its restore checks the root hash.
- **Snapshots come in two families.** An in-place (`SHARING_ALL`) machine
  snapshots by destroying the machine, cloning its directory, and loading
  again. The CLI's `--revert-mode=stored` keeps one synced backup,
  `<directory>.revert`, replaced after every accepted input and cloned back
  over the directory on a rejection or an inspect query. Dave's sling node
  clones the directory after every accepted input, keeps running on the
  directory it wrote, and holds the clone as the rollback checkpoint. The
  CLI's default `--revert-mode=fork` instead forks a JSON-RPC machine server
  process, which refuses to fork a machine with shared backing stores, its
  hash-tree files included (both processes would see the writes). We run the
  machine in-process and use the clone family only.

Measured with v0.21.0 on APFS (Apple M5 Max) with a machine holding a 1 GiB
NVRAM, 768 MiB of it non-zero:

| Operation | Cost |
|---|---|
| Write 768 MiB in place and compute the root hash | 0.68 s |
| Clone the whole stored machine | ~0.1 s, 64 KiB of new disk |
| Per input: root hash, close, clone, reopen, dirty 16 pages, commit or revert | ~50 ms; 100 inputs grew disk by ~40 MB |

Every revert in that run restored exactly the recorded pre-input root hash. On
a filesystem without reflinks, each clone is a full sparse copy of the
machine.

## Reading a stored machine's export

Setup reads a base through `sequencer::machine::read_machine_export`
([`sequencer/src/machine.rs`](../sequencer/src/machine.rs)), which links the
emulator through the same `cartesi-machine` bindings as `sdk/guest/testsi`.
`canonical-test`'s `export` cases run it against the built image and against
a machine advanced and stored by testsi.

- **Load privately, and the directory stays as it was.** `Machine::load` is
  `SHARING_NONE`: the queries run on a copy-on-write image in memory, which is
  dropped. A machine that another process runs in place (`SHARING_ALL`, as
  sling does) holds an exclusive lock and cannot be loaded meanwhile; read a
  clone.
- **A stored machine is between inputs only at an `RX_ACCEPTED` manual
  yield.** The image recipe stores one there, and so does a node; not every
  machine the watchdog stores does
  ([which ones](watchdog/README.md#machines-a-recovery-can-start-from)). Check it as
  the step does (`iflags.H`, `iflags.Y`, then tohost's device, command and
  reason) before sending anything.
- **What to send.** An inspect is `send_cmio_response` with the
  inspect-state reason, the query bytes, and no revert root hash: the
  emulator refuses one on any response but an advance. An undeliverable
  response is a silent no-op, so check that `iflags.Y` cleared.
- **What the machine yields.** Each report is an automatic `TX_REPORT`
  yield, and `run` returns at each one; the next `run` resumes. The guest
  then ends at `RX_ACCEPTED` again, so one load answers both queries in turn.
  The query moves the in-memory root hash (the RX buffer now holds it), which
  matters only to a host that keeps the machine. Our guest answers each query
  with exactly one report; it emits no outputs and never rejects.
- **The bindings panic on some yields.** `receive_cmio_request` panics on an
  automatic yield with an unknown reason, so classify a yield from the tohost
  registers first and read its data only for a report or an exception.
- **The loader bounds each query itself.** It runs to a fixed mcycle target,
  2^36 cycles past the query, and fails there, so a guest that never answers
  fails setup instead of hanging it.
- **A report is at most 2 MiB.** libcmt copies a report's bytes raw into the
  TX buffer (2^21 bytes) and refuses a longer one with `-ENOBUFS`; the guest
  halts on that error, so the loader sees a halt, not a state. The wallet's
  `state` report holds 52 bytes per balance and 24 per nonce, so it fits up
  to roughly 27,000 accounts that have both. A larger application state
  needs another state source, such as a labeled memory range read with
  `read_memory` ([memory ranges](#memory-ranges-for-application-state)), or a
  guest that splits its answer over several reports.
- **The `state` report is whatever the guest answered.** A guest whose
  encode fails answers `inspect failed: …` instead, which the loader writes
  as the state; the application's `from_canonical_state` refuses those bytes.

## Memory ranges for application state

An application can keep canonical state in a labeled memory range instead of
answering an inspect query:

- **NVRAM** (`--nvram=label:<l>,...`) appears in the guest as `/dev/uioN`. It
  has no filesystem layer and no page cache: guest writes through `mmap` are
  immediately in the machine state. It requires a kernel with UIO
  (`CONFIG_UIO`, `CONFIG_UIO_PDRV_GENIRQ`), which the pinned kernel has.
- **Flash drives** appear as `/dev/pmemN`. Guest writes go through the page
  cache, so the application must flush (`fsync`, `msync(MS_SYNC)`, or
  `O_DIRECT`) before finishing each input; otherwise the drive holds a stale
  mix of pages.
- **A comparison range must be raw.** The CLI formats a flash drive that has no
  data file (`mke2fs`) and mounts one that has; either puts filesystem metadata
  the native engine cannot reproduce into the range. Declare state drives with
  `mke2fs:false,mount:false`, or use an NVRAM.
- **Labels.** User labels are stored in the machine config (`flash_drive[i].label`,
  `nvram[i].label`). The guest's device tree aliases both the user label and the
  automatic name (`flashdriveN`, `nvramN`), but the config holds only the user
  label, and `cartesi.util.find_drive` matches user labels only.
- Read a range with `machine:read_memory(start, length)`. The stored file layout
  (`<start>-<length>.bin`) is an internal format; do not depend on it.

## The guest side

- **The guest–host interface is the same from v0.20 through v0.23.** Yield
  reasons, CMIO buffer addresses, and ioctl numbers match; only the names moved
  to `HTIF_*`. The revert root hash and the per-input cycle budget are
  host-side. libcmt 0.18 bundles its ioctl header, so the guest build needs no
  kernel headers.
- **The guest image holds no distribution.** Its root filesystem is a static
  busybox, `cartesi-init`, `xhalt`, two account files and the application, a
  static musl binary ([`sdk/guest/rootfs`](../sdk/guest/rootfs)): no loader, no
  shared library, and no package. `cartesi-init` runs every command as
  `busybox <applet>` and the image has no applet links, so an entrypoint or a
  helper script names busybox the same way.
- **The root is mounted read-only.** `read_only:true` on the root drive makes
  the CLI boot it `ro`, and nothing in `cartesi-init` writes it. The drive
  stays byte-equal to the `xgenext2fs` output and carries no free space.
- **A crash halts with its exit status only through `xhalt`**, which
  `cartesi-init` calls when the entrypoint fails. Without it every crash halts
  with payload 0, like a clean exit. With it a Rust panic halts with payload
  101. A kernel panic halts with payload 255.
- **Memory is the guest's ceiling.** A 128 MiB machine leaves the kernel about
  109 MiB, and the kernel kills a process at about 103 MiB of heap (exit status
  137): there is no swap, and a killed application is a halt, which is a fixed
  point. RAM length is part of the template, so it is chosen before deployment.
- **The guest tools' label helpers are glibc builds.** The CLI's generated init
  calls `nvram` for every NVRAM and `flashdrive` for drives it formats, mounts,
  or chowns. The upstream binaries do not run in this image, so the watchdog
  test guest ships a shell stand-in for `nvram`.
- **The canonical guest answers two inspect queries.** `state` (or an empty
  query) reports the application's comparison bytes, and `scheduler` reports
  the scheduler's export: six little-endian `u64` (`SchedulerExport` in
  [`sequencer-core/src/scheduler/mod.rs`](../sequencer-core/src/scheduler/mod.rs)).
  Any other query gets the report `unsupported inspect query`, not a halt.
- **trolley has no exception call.** A guest that must raise a CMIO exception
  does it through `libcmt-sys` directly (see `watchdog/test-guest`).
- **The last input stays in the machine.** The CMIO receive buffer keeps it,
  and it is part of the machine state: root hashes agree only for byte-identical
  inputs, metadata included.

## Hashing

- `cartesi.sha256(data)` and `cartesi.keccak256(data)` hash a single Lua string
  in one shot, in place; neither the Lua module nor the C API exports a
  streaming hasher.
- `machine:read_memory(start, length)` fills a native buffer and copies it into
  a new Lua string, so reading a whole range holds it twice for a moment. It
  takes any start and length, so a range can be read in chunks.
- The machine's own hash tree uses keccak256 by default (sha256 is
  configurable), with 32-byte leaves and 4 KiB pages. `get_node_hash(start,
  ceil_log2(length))` returns a range's Merkle root at the cost of rehashing
  dirty pages only, and `get_proof` ties it to the machine root hash. Any party
  comparing against that root must reproduce the same tree.
- A stored machine carries its hash tree, and a load reads the root from it.
  The tree is updated lazily, and a stored tree is never complete: a load
  rehashes every page the tree marks dirty from whatever the page holds. Those
  are the pages written since the last root read and, whenever a machine is
  stored or destroyed, the pages its write TLB references (up to 256). The root
  a load reports therefore does not expose damage to those pages; only a root
  kept apart from the stored machine does.
  `verify_hash_tree` checks each page's stored hash and dirty mark against
  memory, not the tree's inner nodes or root. `clear_hash_tree` (a method and a
  runtime option) discards the stored tree, so the next root is computed from
  memory; the emulator recommends it for a stored machine from another party.
  A machine loaded in place stores the rebuilt tree. Rebuilding costs about
  5 CPU-seconds per GiB of non-zero memory, spread over the host's cores, and
  0.4 s for the wallet image; `verify_hash_tree` takes twice that on one
  thread (v0.23.0, Apple M5 Max).

## The CLI as a test oracle

The CLI is a script, not a module: it parses the global `arg` and ends in
`os.exit`, so it cannot be `require`d. Its building blocks can (`cartesi`,
`cartesi.util`, `cartesi.hash-tree`, `cartesi.filesystem`, `cartesi.jsonrpc`).
When tests run the CLI as a reference:

- `--cmio-advance-state` reads input files `input_file_index_begin` to
  `input_file_index_end`−1 (the end defaults to the begin, so name both) and
  rejects unknown keys. It checks the outputs Merkle root, starting from the
  empty tree unless `last_output_proof` (or, with `resumable:true` and
  `begin_epoch:false`, an `outputs_frontier` file) seeds it; a run resumed
  from a mid-history checkpoint with neither needs
  `check_outputs_merkle_root:false`.
- `--max-mcycle` reached mid-input exits 0 and stores the mid-input state
  (without `resumable`).
- Exit codes do not distinguish outcomes (a halt with payload 0 exits 0); load
  the stored machine and read its state instead, cross-checked with
  `--final-hash`.
- `--assert-rolling-template` runs before `--store`: it requires an
  `RX_ACCEPTED` yield whose TX buffer holds the expected outputs Merkle root
  (by default the empty tree's, which libcmt writes on its first accept) and,
  in a Keccak-256 machine, a pristine microarchitecture state, which a boot
  that never runs the microarchitecture leaves. A failed check exits 2, and
  `--store` still writes the image.
- `--cmio-inspect-state` asserts an `RX_ACCEPTED` yield before the query and
  exits nonzero otherwise; the query's own accept or reject does not set the
  exit code.
- `--remote-spawn` leaves machine servers running unless `--remote-shutdown` is
  also given. `--no-revert` aborts the run at the first rejected input.
