# Provisional: the unreleased rollups-contracts 3.0.0-beta.2

This directory exists only while rollups-contracts 3.0.0-beta.2 is not
released. When the release exists, one commit removes it and switches the
repository to the release (the last section). The commits before that one
keep it: no history is rewritten to erase it.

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
- `cartesi-rollups-contracts-3.0.0-beta.2-anvil-1.10.1-three-level.tar.gz`:
  the devnet state with PRT's three-level test table and its deployment
  address files, as `make devnet-three-level` writes them in the same
  clone, packed in the shape of the release asset. It is the chain of every
  test here but two.
- `cartesi-rollups-contracts-3.0.0-beta.2-anvil-1.10.1.tar.gz`: the devnet
  state with PRT's production table, as `make devnet` writes it there. Its
  clocks are the ones PRT gives a devnet, not a live network's. Two tests
  of the node start on it: one of its end-to-end crate and one dispute of
  its harness.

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
its contract's bytecode, the metadata hash included, and that hash covers
the compiler's settings as well as the sources. So an address moves if a
source the contract is compiled from changes before the release, or if a
setting does. Two builds moved every address of rollups-contracts that
way, with no source of a contract changed. One came when the directory
of one of its dependencies was renamed. The other is the last build,
when rollups-contracts and PRT moved to forge-std 1.17.0: Soldeer names a
dependency's remapping by its version, and the list of remappings is in
every contract's metadata, whether the contract imports that dependency
or not. That build moved PRT's addresses as well, so all twenty of each
state. The three addresses this repository holds (step 4 below) moved
both times.

The build between those two, the first with Foundry 1.10.1, moved five
of the twenty: that version's formatter lays out two sources of
rollups-contracts and two of PRT differently, which changes their hash
and nothing they do, and the five are the factories that hold or name
the bytecode of those sources (`ApplicationFactory`, `QuorumFactory`,
`SelfHostedApplicationFactory`, `DaveAppFactory`,
`MultiLevelTournamentFactory`).

## The commit that removes it

When rollups-contracts 3.0.0-beta.2 is released, one commit switches this
repository to it. The commit comes on top of what is there; nothing
before it changes. Outside this directory it touches what
`git grep -i provisional` finds, `Cargo.lock`, the two archive hashes,
and an address if one moved.

1. Delete this directory, and `.gitattributes`, which exists for this
   directory's two lines.
2. Remove the `[patch.crates-io]` entry and the `exclude` line from the
   root `Cargo.toml`, and the patch entry from the consumer manifest that
   `sequencer/c-application-smoke.sh` writes, each with the comment above
   it. Run `cargo update -p cartesi-rollups-contracts`, which reads the
   registry's index over the network, so `Cargo.lock` names the registry
   and its checksum.
3. In the root `justfile`, set `root_anvil_dump_dir := "."`: the recipe
   then finds no archive in the repository and downloads the release's.
   Set `anvil_dump_sha256` to the hash of the released three-level asset
   and `production_anvil_dump_sha256` to the hash of the released
   plain-named asset. The variable `root_anvil_dump_dir` stays, since
   `sling/docs/test-harness.md`, "Against unreleased contracts", uses it.
4. Compare the released `deployments/31337` with the three addresses this
   repository holds, and take the release's where one differs: the ERC-20
   portal constant in `examples/wallet/app-core/src/application/wallet.rs`,
   the empty wallet snapshot in `sequencer/tests/fixtures`, and the
   InputBox address in `sequencer/docs/watchdog/operator-deployment.md`.
   The node's tests hold no address: they read the address files that
   come with each state.
5. The template hashes. The portal constant is built into the example's
   machine image, so if the portal's address moved, both of the image's
   hashes move with it. Then measure them
   (`just canonical-print-build-hashes`) and state them in the commit's
   message, on two lines that begin `devnet` and `sepolia`, as the earlier
   commits that moved them do. No living document holds the hashes, since
   a release computes them (`scripts/generate-release-manifest.sh`).
   Build the Sepolia image again as well
   (`just canonical-build-machine-image-sepolia`). A recipe that loads an
   image builds it only when none is there, so `just test-watchdog-e2e`
   fails on a Sepolia image from before the move and does not say why.
6. Check the result and run the gates. `git grep -i provisional` finds
   the word in two places, neither about this directory:
   `sequencer/sequencer/src/l1/fee_oracle/uniswap.rs` and
   `sling/docs/detection.md`. Then
   `bash scripts/verify-toolchain-pins.sh`, `just setup`, `just verify`,
   `just sling test-harness`, `just sling test-e2e` and
   `just test-rollups-e2e`. A change in a binding or in an address fails
   one of them.

Steps 1 to 3 cannot be tried before the release: no registry has the
crate, and nothing serves the two assets. The list of places was checked
against `git grep -i provisional` on 2026-12-10.
