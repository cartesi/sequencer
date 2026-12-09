# Provisional: the unreleased rollups-contracts 3.0.0-beta.2

This directory exists only while rollups-contracts 3.0.0-beta.2 is not
released. It is dropped from the branch before the branch lands.

Two kinds of commit make the arrangement. Those whose subject begins
`provisional:` are dropped whole: the one that adds this directory, the
ones that brought the two devnet states, and the one that replaced the
crate and both states when the rollups-contracts branch was rebuilt. That
last one also sets the two hashes in the root `justfile`, which step 3
below sets again. The other kind is the bump to 3.0.0-beta.2, which stays:
it loses the lines that point here, and its addresses are taken again from
the release (the steps below).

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
downloading them.

Until the release, a crate outside this workspace that depends on the
sequencer's crates needs the same `[patch.crates-io]` entry: a patch applies
only in the workspace that writes it. `sequencer/c-application-smoke.sh`
builds such a consumer and carries the entry for that reason.

Every address in the two devnet states is provisional. The version string
is part of the contracts' bytecode and the release may still change the
code, so the addresses move once more at the release.

## What changes when the release exists

1. Remove this directory, the `[patch.crates-io]` entry and the `exclude`
   line in the root `Cargo.toml`, the same patch entry in the consumer
   manifest that `sequencer/c-application-smoke.sh` writes, and the line
   for this directory in `.gitattributes`.
2. Run `cargo update -p cartesi-rollups-contracts`, so `Cargo.lock` names
   the registry and its checksum.
3. In the root `justfile`, point `root_anvil_dump_dir` back at the
   repository root and set the two hashes, `anvil_dump_sha256` and
   `production_anvil_dump_sha256`, to those of the released assets.
4. Take the addresses from the released `deployments/31337`: the ERC-20
   portal constant in `examples/wallet/app-core/src/application/wallet.rs`,
   the empty wallet snapshot in `sequencer/tests/fixtures`, and the InputBox
   address in `sequencer/docs/watchdog/operator-deployment.md`. The portal
   constant is built into the example's machine image, so both of its
   template hashes move again. No tracked file records them (a release
   computes them, `scripts/generate-release-manifest.sh`), so the commit
   that takes the addresses states the new ones.
5. Run the gates again. A change in a binding or in an address shows there.
