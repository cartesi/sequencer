# Changelog of the sling node

What changes for someone who runs the node or builds on it. The node was
released from cartesi/dave up to v3.0.0-beta.1; that repository's
`CHANGELOG.md` holds its history until then. From its next release the node
is released from this repository, under this repository's tags, which
continue the 3.0.0 line.

## Unreleased

### The move to this repository

- The node is released from cartesi/sequencer. A release ships it as
  `cartesi-sling-node-<tag>-linux-<arch>.tar.gz`. The
  archive's name gains `-linux-` and carries the tag as it is, with its
  `v`, where cartesi/dave's carried the version without it. The archive now
  holds a directory of its own name with the binary, a `RELEASE.json` and a
  `RUNNING.md`, where it held the binary alone at its root: a script that
  unpacked the old archive into a directory of executables needs
  `--strip-components=1` and the binary's name. The release's `SHA256SUMS`
  lists each archive.
- The binary is built on Ubuntu 24.04 against the emulator's release
  package, and loads libslirp, libgomp and libstdc++ from the system
  (`libslirp0`, `libgomp1` and `libstdc++6` on Ubuntu). The binary
  cartesi/dave released was built in a Debian 13 container against an
  emulator built from source, so check the three libraries where the
  binary runs.
- The node's contract bindings come from the `cartesi-rollups-contracts`
  crate, pinned to one exact rollups-contracts release, 3.0.0-beta.2, the
  release it is built and tested against. It calls nothing that an
  application deployed from v3.0.0-beta.1 lacks: the functions, events and
  errors it uses are declared the same in both releases (3.0.0-beta.2 adds
  a version getter and a getter on the application factory, and the node
  calls neither), and both are for emulator 0.23.0. This comes from
  comparing the two releases' sources and bindings; the node was not run
  against a v3.0.0-beta.1 deployment.
- The node builds from this repository's one `Cargo.lock`, so the
  libraries under it moved with it: alloy, its JSON-RPC client, from 2.4.1
  to 2.8.0; the AWS KMS SDK from 1.90 to 1.134; rusqlite from 0.31 to 0.43,
  and the SQLite it bundles from 3.45 to 3.54. If a provider, AWS KMS or
  the store behaves differently from v3.0.0-beta.1, look there first.
- The AWS SDK picks the KMS client's defaults by a dated behavior version.
  The node asked for the latest, which the update above moved from
  2025-08-07 to 2026-11-17. As the SDK documents them, the versions in
  between enable retries by default, set a 3.1 second connect timeout,
  shorten the base backoff between retries from 1 second to 50
  milliseconds, and bound the wait for a response's headers at 5 minutes.
  The node now names 2026-11-17, so a later update of the SDK does not
  move these defaults by itself. The node's own bound on one signing call,
  20 seconds over all its attempts, is unchanged.
- The node's version is this repository's. This repository's releases are
  on the 3.0.0 line from the next one on, so the node's versions continue
  from cartesi/dave's v3.0.0-beta.1. The version is the release's tag: the
  startup line names it, as before, and the version in `Cargo.toml` names
  no release.
- Data directories from v3.0.0-beta.1 stay valid: the store's format and the
  commitment rules did not change in the move.

### Node

A simplification of the node: guards that re-checked what the provider, the
local disk, the contracts or the operator already ensure are removed, and
every stop is now a crash. What an honest node computes, its commitments and
proofs, does not change; when and whether it submits changes only as listed
below. Data directories from v3.0.0-beta.1 stay valid.

- SIGTERM and SIGINT end the node at once with status 0, as a crash would;
  the workers are no longer drained, and a restart resumes as after any
  crash. A stop timeout needs no room for a drain. The node logs
  `Listening for stop signals` from when this holds: a signal earlier,
  during startup, takes the default action. A worker that fails ends
  the process at once with its own status, and the other workers are not
  drained either: in a restart loop that the runner or the reader causes,
  the node may send nothing until it is repaired, where one tick used to
  finish per restart. The supervisor policy is unchanged and is now stated
  in one place in the README.
- A revert-protecting relay is recommended on Ethereum L1 as cost
  protection, no longer described as required: without one the node stays
  correct but pays for each honest step another transaction copies first.
  The startup notice for a missing `--blockchain-http-submit-endpoint` is
  INFO, not WARN.
- A call whose gas estimate fails for any reason is skipped and planned
  again on the next tick; the 15M gas limit it used to be sent with is gone.
  The next call of the batch takes its nonce, so a skipped move can find
  that call pending on the next tick and wait for its inclusion, as a move
  does behind any pending claim or refund. A join the signer cannot fund
  now pages after 5 minutes instead of on its first tick.
- A read-only template image is caught by the seed's own open of its copy
  instead of a scan of write bits: it still fails the first start with exit
  30 and names `--template-path`, as does any other failure of that open.
- A snapshot directory that has vanished is reported and pages after 5
  minutes, instead of a panic (exit 101) for the runner or a re-crossing
  for a dispute; rebuild the data directory. The node no longer re-proves
  its stored settlement proofs on every read: DaveConsensus checks them at
  staging.
- A provider whose latest head lags its finalized one no longer fails the
  dispute's tick: the node observes at the finalized head.
- A child tournament is joined once its creation is finalized, with no
  second read of every standing. After a long commitment build every
  dispute action, not only a join, is planned from the view taken before
  the build: a child whose creation finalizes meanwhile is joined, and a
  reorg that drops the node's own move is answered, a polling interval
  later than before.
- A sentry's claim is sent while the epoch is unaccepted, also past the
  claim staging period, so its dissent stays on chain ahead of acceptance.
- Foreclosure is read at one site: on a dispute tick with a consensus step
  due, after that step's own views, where it vetoes the step. It was read on
  every tick once the dispute had a result, and a failed read there failed
  the whole tick, its refunds included.
- A second write of a boundary or settlement row (local damage) is an
  ordinary error, retried and paged after 5 minutes, instead of being
  absorbed when equal or panicking when not.
- Ingestion errors that may come from missing logs name their remedy (a
  complete provider, or a rebuilt data directory) in the error itself, and a
  seal that ends below the stored inputs names both possible causes. The
  dispute's planning errors no longer print a cause twice, and an overdue
  settlement step or refund names its own cost instead of a dispute clock.

### For developers

- The node's Rust tests are run by this repository's recipes: `cargo test`
  for the default tests, and `just sling <recipe>` for each ignored group
  (the harness against Anvil, the engine on real machines, the
  computation-hash corpus, the reference command line's goldens, KMS, the
  end-to-end test). Each ignored test names its recipe, and CI's `sling-`
  jobs run every one except `just sling test-live-rpc`.
- The Lua client and the end-to-end scenarios that ran the node against it
  are not in this repository. One end-to-end test stands where they did
  (`sling/e2e/`, `just sling test-e2e`): it starts the built node against
  Anvil, settles an epoch and wins a dispute while the node is stopped once
  and killed once, compares the state claimed and the commitment posted
  for each epoch with the emulator's command line, and links no code of
  the node. A release runs
  it on the packaged binary of each architecture. The harness gains five
  disputes in an epoch with inputs, and one test that disputes two epochs
  in a row, each starting where the one before left the machine.
  `sling/docs/test-harness.md` lists what the Lua scenarios covered and no
  test here does.
- The five tests that compared the node's constants and witnesses with
  Solidity sources are gone, since no contract source is here. The node's
  witnesses are replayed on the deployed step contract instead
  (`sling/node/src/harness/witnesses.rs`).
- The machine bindings link an installed emulator, named by
  `LIBCARTESI_PATH`, and build none.
- The prototype commitment builder in `sling/node/tests/common` is retired; a
  real-machine test compares the dispute facade with a tree built from an
  independent scratch replay.
- The `measure` example's stress profile, its `--profile` flag and
  `just measure-stress` are gone, with the stale stress report.
