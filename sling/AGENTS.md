# The sling node: agent context

Read the root [`AGENTS.md`](../AGENTS.md) first, for what the repository holds
and the rules that hold everywhere. Its sections on the sequencer (the duality
with the scheduler, staleness and recovery, the invariant register) are not
about the node. This file is.

The code is the source of truth. Where a document and the code disagree, trust
the code, and prefer verifying a claim over relying on a document's specifics.

## What the node is, and what a bug in it costs

The node (`sling/node/`, one crate, `cartesi-sling-node`) is the honest
validator. It follows an application's inputs, recomputes its state, settles
epochs, and defends the correct result in disputes. It works for any Cartesi
Rollups application settled by `DaveConsensus`, with or without a sequencer,
and links no sequencer crate.

A node bug does not break the protocol, but it can forfeit a dispute the honest
party should have won: wrong commitments or missed deadlines lose tournaments.
Treat commitment construction and proof generation as correctness-critical, not
just liveness-critical.

## Where knowledge lives

- [`README.md`](README.md) is the operator's document: running, configuration,
  exit statuses, upgrades. [`CHANGELOG.md`](CHANGELOG.md) records what each
  release changes for an operator; add to its Unreleased section with the
  change.
- [`docs/node-architecture.md`](docs/node-architecture.md) covers the workers,
  the database boundary, the dispute engine, and the known debts.
- [`docs/computation-hash.md`](docs/computation-hash.md) covers how the node
  builds commitments and proofs. Read it before touching anything under
  `node/src/engine/` or `node/src/storage/rollups_machine.rs`.
- [`docs/epoch-lifecycle.md`](docs/epoch-lifecycle.md) covers what the node
  does per epoch and in a dispute.
- [`docs/test-harness.md`](docs/test-harness.md) covers the node's tests.
- [`docs/detection.md`](docs/detection.md) covers what a detector outside the
  node must see when the tournament's assumptions fail.
- [`docs/glossary.md`](docs/glossary.md) is the node's vocabulary.
- [`docs/runbooks/`](docs/runbooks/) and
  [`docs/plans/provider-requirements.md`](docs/plans/provider-requirements.md)
  cover operation and what the node requires of a JSON-RPC provider.
- Unresolved work is in the repository's one backlog,
  [`docs/review/register.md`](../docs/review/register.md).
- The node's history before it moved here is in cartesi/dave. This
  repository has the commits of the files that existed at the move, through
  their renames, each with a `Replayed-from:` trailer that names its
  source. A commit that also changed other files is here as its part under
  the node's paths, code that was deleted before the move is not here, and
  no commit before the move builds here: search and bisect that range in
  cartesi/dave.

What the node plays against is defined elsewhere, and the node's documents cite
it instead of restating it. The PRT contracts (the game, the commitment's
definition, clocks, bonds) are documented in cartesi/dave: `docs/dispute-game.md`,
`docs/computation-hash.md`, `docs/dimensioning.md`. The consensus contract is
documented in cartesi/rollups-contracts: `docs/dave-consensus.md`. The node's
contract interfaces come from one pinned release of the
`cartesi-rollups-contracts` crate (root `Cargo.toml`, `toolchain-pins.env`).

## Build and test

The bindings in `machine/bindings/` link an installed Cartesi Machine emulator
and build none: `LIBCARTESI_PATH` names the directory that holds `libcartesi.a`
(the development shell and CI export it).

```bash
cargo test --locked -p cartesi-sling-node   # the default tests; they load the stock programs
just sling                                  # lists the recipes below
just sling test-harness                     # the workers against Anvil
just sling test-engine-machine              # the engine on real machines
just sling test-computation-hash-corpus-node
just sling test-computation-hash-corpus-cli
just sling test-reference-cli-goldens
just sling test-kms                         # needs Docker
just sling test-e2e                         # the built node as a process
```

The recipes need what `just sling setup` prepares: the stock programs in
`machine/test-programs/` and both devnet states. `just sling doctor` says
what is missing, the emulator's library included, and the recipes that load
a program or a state run it first. Every ignored test names the
recipe that runs it, and CI's three `sling-` jobs run the `just sling`
recipes above; `just sling test-live-rpc` runs against third-party
providers and stays out of CI. To run them against a PRT or a
`DaveConsensus` that no release carries,
see [`docs/test-harness.md`](docs/test-harness.md#against-unreleased-contracts).

## Change discipline

- A change to commitment geometry, proof formats or state-transition semantics
  needs validation against another implementation. Here that is the emulator's
  released computation-hash corpus
  (`just sling test-computation-hash-corpus-node`) and the replay of the node's
  witnesses on the deployed step contract (`node/src/harness/witnesses.rs`, in
  `just sling test-harness`). There is no second client here to compare
  with: the Lua client the node had beside it in cartesi/dave was not
  brought (`docs/test-harness.md`, Known coverage gaps).
- The end-to-end tests (`e2e/`) judge the built node from outside: by the
  chain, the exit status, the log, and the emulator's command line, which
  computes the state and the root commitment the node's are compared with,
  epoch by epoch. One wins a dispute on
  PRT's three-level test table; the other settles two undisputed epochs on
  PRT's production table. Their crate links no code
  of the node, of the machine bindings or of the sequencer, and
  `just sling test-e2e` checks that. Besides what `just sling setup` prepares
  they need the `cartesi-machine` command line, and the recipe needs `jq`.
  A release runs them on the packaged binary of each architecture before
  it publishes.
- The node's guards were removed on purpose where the provider, the local disk,
  the contracts or the operator already ensure the property, and every stop is
  a crash that a restart survives. Before adding a check, a retry or a
  fallback, name what it protects that those do not.
- Comments and prose are plain ASCII.
- Do not write commit hashes in tracked files: one written on a branch may name
  nothing on main. Name the change and cite its pull request.
