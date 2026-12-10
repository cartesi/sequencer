# Sequencer and sling node

Two products for Cartesi app-specific rollups, the sequencer with its watchdog
and the sling node, the crates both build on, and an example application. They
are one Cargo workspace and are released together, from one commit.

**Security-critical infrastructure.** Handle every change with the care financial systems demand.

## What Is Here

| What | The question it answers | Who runs it | How it ships |
|---|---|---|---|
| [Sequencer](sequencer/README.md), a Rust library | In what order did things happen, before L1 says so? | The application's operator, in a binary the application's author builds. | Its source at a tag. |
| [Watchdog](sequencer/docs/watchdog/README.md), a Lua program | Did the sequencer tell the truth? | Anyone who wants an alarm. | A container image. |
| [Sling node](sling/README.md), a Rust program | Is the state claimed on chain right? | Validators, for any application settled by `DaveConsensus`, with or without a sequencer. | A container image and a tarball. |

The sequencer gives users low-latency soft confirmations and posts their
operations to L1 in batches. The watchdog re-derives the canonical state from L1
and compares it with the sequencer's. The sling node follows an application's
inputs, recomputes its state, settles epochs, and defends the correct result in
disputes.

## Layout

- [`sequencer/`](sequencer/) holds the sequencer's crates, its OpenAPI definition, the watchdog, its tests and its [documents](sequencer/docs/).
- [`sling/`](sling/) holds the sling node (`node/`), its end-to-end test (`e2e/`) and its [documents](sling/docs/).
- [`machine/`](machine/) holds the Rust that faces the Cartesi Machine: the host bindings to the emulator (`bindings/`), the guest SDK (`guest/`), the guest image test harness (`testsi/`) and the stock test programs (`test-programs/`).
- [`examples/`](examples/README.md) holds a toy wallet, the example application the sequencer is developed and tested against. It is not a product.
- [`docs/`](docs/) holds what is about the repository as a whole: the [Cartesi Machine facts](docs/cartesi-machine.md) and the review records.

## Releases

A tag releases all of it from one commit: the sequencer as source, the watchdog
and the sling node as programs, and the example's binary and machine images for
testers. [`.github/release-body.md`](.github/release-body.md) is the text of a
release page and says what each asset is.

## Development

[`AGENTS.md`](AGENTS.md) is the developer guide: what the repository holds, the
sequencer's architecture and rules, and the
[commands](AGENTS.md#shell-and-commands) for building and testing. The sling
node has a guide of its own, [`sling/AGENTS.md`](sling/AGENTS.md). After a
clone, `just setup` fetches the submodule and the pinned dependencies and builds
the two stock test programs the tests need, echo and yield (`just programs
build-stress` builds the third).

## License

Apache-2.0. See [`LICENSE`](LICENSE). Authors in [`AUTHORS`](AUTHORS).
