# Provisional: the unreleased rollups-contracts 3.0.0-beta.2

This directory exists only while rollups-contracts 3.0.0-beta.2 is not
released. It never reaches main: when the release exists the branch is
rebuilt without it (the last section).

It holds what this repository will take from that release, built today
from the rollups-contracts branch that adds `DaveConsensus`. No release
exists yet, and the two archive names are that branch's proposal to the
maintainers of rollups-contracts: if a name changes, the names in the root
`justfile`, in `scripts/verify-toolchain-pins.sh` and in the tests'
constants follow.

- `cartesi-rollups-contracts/`: the generated Rust bindings crate, as
  `make rust-bindings` writes it in a clone of that branch. Generated code;
  nothing here is edited by hand. The root `Cargo.toml` points the
  workspace at it with a `[patch.crates-io]` entry.
- `cartesi-rollups-contracts-3.0.0-beta.2-anvil-1.5.1-three-level.tar.gz`:
  the devnet state with PRT's three-level test table and its deployment
  address files, as `make devnet-three-level` writes them in the same
  clone, packed in the shape of the release asset. It is the chain of every
  test here but one.
- `cartesi-rollups-contracts-3.0.0-beta.2-anvil-1.5.1.tar.gz`: the devnet
  state with PRT's production table, as `make devnet` writes it there. Its
  clocks are the ones PRT gives a devnet, not a live network's. One test
  of the node's end-to-end crate starts on it.

`just setup-devnet-deps` takes both archives from here instead of
downloading them. The archives keep their names when they are built anew,
so a checkout that holds an earlier build fails the recipe's hash check:
delete the two archives under `sequencer/tests/.deps` and run it again.

Until the release, a crate outside this workspace that depends on the
sequencer's crates needs the same `[patch.crates-io]` entry: a patch applies
only in the workspace that writes it. `sequencer/c-application-smoke.sh`
builds such a consumer and carries the entry for that reason.

Every address in the two devnet states is provisional. An address follows
its contract's bytecode, the metadata hash included, so it moves if any
source the contract is compiled from changes before the release, and
stays if none does. The three addresses this repository holds (step 2
below) did not move when the states were last built anew; PRT's all did.

## What changes when the release exists

The branch is rebuilt by a rebase, so that no commit of main holds the
generated crate or the archives. Nothing is added on top.

Dropped whole: every commit whose subject begins `provisional:` or
`docs(provisional):`. They touch only this directory, with two exceptions
that go with them: the first adds this directory's two lines to
`.gitattributes`, and one sets the two hashes in the root `justfile` that
step 3 sets again.

Folded into the bump commit: `build: the tests load the three-level devnet
state`. The bump commit pinned the state under the plain name, which held
the three-level table until the middle of this branch and holds the
production table in the release; the commits between the two, which
carry the node's disputes from its join to the workspace on, would load a
state those disputes cannot run on. So the bump commit names the
three-level asset and pins its hash from the start. Where the folded
commit edits a file or a line that a later commit writes
(`sling/e2e/src/chain.rs` is created later), that commit takes the edit.

Changed where they stand, two commits that stay:

- `build: bump rollups-contracts to 3.0.0-beta.2` wrote the
  `[patch.crates-io]` entry and the `exclude` line in the root
  `Cargo.toml`, the same patch entry in the consumer manifest that
  `sequencer/c-application-smoke.sh` writes, the lock entry without a
  registry, the path of the archive under this directory and its hash in
  the root `justfile`, and the three addresses of step 2.
- `test(sling): the built node settles two epochs on the production table`
  set `root_anvil_dump_dir` and `production_anvil_dump_sha256` there.

The steps:

1. In the bump commit, remove the patch entry and the `exclude` line from
   the root `Cargo.toml` and the patch entry from the consumer manifest in
   `sequencer/c-application-smoke.sh`, each with the comment above it. Run
   `cargo update -p cartesi-rollups-contracts`, so `Cargo.lock` names the
   registry and its checksum.
2. In the same commit, take the addresses from the released
   `deployments/31337`: the ERC-20 portal constant in
   `examples/wallet/app-core/src/application/wallet.rs`, the empty wallet
   snapshot in `sequencer/tests/fixtures`, and the InputBox address in
   `sequencer/docs/watchdog/operator-deployment.md`.
3. In the same commit, with the fold above, set `anvil_dump_sha256` to the
   hash of the released three-level asset and take the archive from the
   repository's root, as main does (`root_anvil_dump_tar` there,
   `root_anvil_dump_dir := "."` once the later commit introduces it): the
   recipe then finds no archive in the repository and downloads. In the
   later commit, set `production_anvil_dump_sha256` to the hash of the
   released plain-named asset. The variable `root_anvil_dump_dir` stays,
   since `sling/docs/test-harness.md`, "Against unreleased contracts",
   uses it.
4. The portal constant is built into the example's machine image. If the
   portal's address moved, both template hashes move at the bump commit,
   and with it at the two later commits that move them again (overflow
   checks, dependencies to latest). The messages of those two state their
   hashes, and the bump commit's does not yet: measure at each of the
   three (`just canonical-print-build-hashes`) and state the hashes in
   its message. No living document holds them, since a release computes
   them (`scripts/generate-release-manifest.sh`).
   `docs/review/2026-11-30-guest-image.md` holds the ones main had before
   this branch, and asks the next change that moves them to record its own
   and retire that record. This branch is that change whether or not the
   portal moved: the last of the three commits retires the record.
5. Run the gates at the new head: `bash scripts/verify-toolchain-pins.sh`,
   `just verify`, `just sling test-harness`, `just sling test-e2e` and
   `just test-rollups-e2e`. A change in a binding or in an address fails
   one of them.

The same rebuild does one thing that touches nothing here: the message of
the first commit, which lays the repository out by product, gains the two
template hashes it moved to.
