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

`just sling setup` (and the root `just setup`) takes both archives from
here instead of downloading them. The archives keep their names when they
are built anew; the recipe then replaces the earlier ones under
`sequencer/tests/.deps` and what was unpacked from them, and until it has
run, `just sling doctor` and the node's test recipes stop and say so.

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

First, the replayed history. The commits under this branch's own were
replayed from cartesi/dave's main of 2026-12-10, and each names its source
in a `Replayed-from:` trailer. cartesi/dave's own pull request deletes the
node there, and until it lands a change to the node can still merge on
cartesi/dave's main, where this branch would not have it and no gate here
would fail. So the rebuild begins by running the replay again, with the
same list of paths, from the parent of the commit that deletes the node on
cartesi/dave's main (`chore: delete the rollups node`): no earlier commit
of that pull request touches a replayed path. The replay is deterministic.
If nothing touched a replayed path in between, it gives the same commits
and this step changes nothing. If something did, it arrives as a replayed
commit, this branch's own commits are put back on the new replay, and a
file both changed is resolved by hand, in the commit of this branch that
changed it. The replay's script, its list of paths and the script that
puts the own commits back are kept with the notes of this pull request,
outside the repository.

Dropped whole: every commit whose subject begins `provisional:` or
`docs(provisional):`. They touch only this directory, with two exceptions
that go with them: the first creates `.gitattributes`, which main does not
have, for this directory's two lines, and one sets the two hashes in the
root `justfile` that step 3 sets again.

Folded: `build: the tests load the three-level devnet state`. The bump
commit pinned the state under the plain name, which held the three-level
table until the middle of this branch and holds the production table in
the release; the commits between the two, which carry the node's disputes
from its join to the workspace on, would load a state those disputes
cannot run on. So the bump commit names the three-level asset and pins its
hash from the start. The folded commit goes, with its message, and each of
its edits goes to the commit that first writes the line it changes:

- the bump commit: the root `justfile`,
  `sequencer/tests/harness/src/paths.rs` and that file's line in
  `scripts/verify-toolchain-pins.sh`;
- `test(sling): drop the five checks against Solidity sources`: the
  comment in `sling/node/src/args.rs`;
- `build: the sling node joins the workspace`:
  `sling/node/src/blockchain_reader/test_utils.rs` and its line in the
  pins check;
- `test(sling): an end-to-end test of the built node, in a crate that links
  none of it`: `sling/e2e/src/chain.rs` and its line in the pins check;
- `docs(sling): how to try the node against contracts no release carries`:
  step 1 of "Against unreleased contracts" in `sling/docs/test-harness.md`.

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
   `cargo update -p cartesi-rollups-contracts`, which reads the registry's
   index over the network, so `Cargo.lock` names the registry and its
   checksum.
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
   uses it. The later commit that makes the recipe replace a stale
   archive reads the same variable and needs no change.
4. The template hashes. The portal constant is built into the example's
   machine image, so both hashes move at the bump commit, and again at the
   two later commits that move them (overflow checks, dependencies to
   latest). The messages of those two state their hashes, on two lines
   that begin `devnet` and `sepolia`; the bump commit's states none.
   Whether or not the portal's address moved, measure at the bump commit
   (`just canonical-print-build-hashes`) and add its two lines to its
   message. If the address moved, measure at the two later commits as
   well and correct their lines; if it did not, they stand. No living
   document holds the hashes, since a release computes them
   (`scripts/generate-release-manifest.sh`).
5. The dated record. `docs/review/2026-11-30-guest-image.md` holds the
   hashes main had before this branch, and asks the next change that moves
   them to record its own and retire that record. This branch is that
   change whether or not the portal moved. `build: dependencies to their
   latest releases`, the last of the three commits, deletes the record and
   says so in its message. One sentence links to the record, in
   `docs/review/2026-10-13-whole-repo-review.md`; the same commit makes it
   name the release manifest's script. A later commit, `docs: corrections
   from a review of the documents after the contracts rebuild`, edited a
   link inside the record: it loses that edit, and the sentence about it
   in its message.
6. Messages that the steps above leave saying what is no longer so:
   - the bump commit: its last paragraph, which begins "Provisional:",
     goes. In its place, one sentence says that the release carries the
     three-level table under the `-three-level` name and that this commit
     pins it.
   - `docs(sling): how to try the node against contracts no release
     carries` names this directory twice, as what the branch does.
   - `test(sling): the built node settles two epochs on the production
     table` says the plain name held the three-level state until this
     branch moved the tests, which after the fold no commit shows; it is
     true of a checkout made before the release.
   - `build: make anvil-dump replace a stale archive and its unpacked
     state` names "the provisional archives".

   When they are reworded, this prints nothing, with the last replayed
   commit for `<replay>`:
   `git log --format=%B <replay>..HEAD | grep -n -i provisional`.
7. Check the result and run the gates at the new head. No commit holds
   this directory: `git log --format=%h main..HEAD -- provisional` prints
   nothing. Every commit is signed. Then
   `bash scripts/verify-toolchain-pins.sh`, `just setup`, `just verify`,
   `just sling test-harness`, `just sling test-e2e` and
   `just test-rollups-e2e`. A change in a binding or in an address fails
   one of them.

The rebase stops on a conflict in five places, each on lines of this
arrangement, and each is resolved to the commit's own change without those
lines:

- at the two later commits that take the fold's lines in
  `scripts/verify-toolchain-pins.sh`: every line stays, each with the
  `-three-level` name;
- at `build: overflow checks in release builds, for the whole workspace`,
  in the root `Cargo.toml`: the patch entry was the context under the
  lines that commit adds;
- at `test(sling): the built node settles two epochs on the production
  table`, in the root `justfile`: that commit's block, with step 3's
  values;
- at the commit of step 5 that edited the record: the record stays
  deleted.

The same rebuild does one thing that touches nothing here, in the message
of the first commit, which lays the repository out by product. It is done
last, since it gives every later commit a new id and nothing else. The
message gains the two template hashes that commit moved to, at its end, on
the two lines of step 4. And one sentence of it claims a rule that three
directories do not keep. "A crate's directory now has its package's name
(sdk/rust-client is sequencer/sequencer-rust-client, bindings/c-app-engine
is sequencer/c-app-engine, and so on)." becomes: "A crate that leaves sdk/
or bindings/ sits in a directory with its package's name (sdk/rust-client
is sequencer/sequencer-rust-client, bindings/c-app-engine is
sequencer/c-app-engine). Three directories carry another name than their
package's, as before: sequencer/tests/e2e holds rollups-e2e,
sequencer/tests/harness holds rollups-harness and
sequencer/watchdog/test-guest holds watchdog-test-guest."

All of this but the measurements and the gates was rehearsed on
2026-12-10. The replay, run from the parent of the deleting commit in
cartesi/dave's branch as it stood that day, gave the same 791 commits.
The rest was done on a copy of the branch, with the crate and the archives
of this directory standing in for the release. The list of the fold's
commits, steps 5 and 6 and the list of conflicts are what that rehearsal
had to work out; they were not written before it. Its result: the 8
`provisional:` commits dropped, 1 folded, 71 of the branch's own commits
left, no commit holding this directory, every commit signed, and the
later commit that changed the fetch recipe carried over with no edit.
