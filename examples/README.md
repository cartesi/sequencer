# Examples

What is under this directory is example code. It shows how an application
is built on the sequencer, and it gives the sequencer an application to be
developed and tested against.

`wallet/` is a toy wallet (deposit, transfer, withdrawal). It is not a
real application and was not written to be secure.

Three facts about it are easy to misread:

- A release ships its binary (`wallet-sequencer`) and its machine images,
  in assets named `example-...`. They are shipped for testers, who can
  then run a sequencer without writing an application. They may end up on
  a local devnet (Anvil) or on Sepolia, and nowhere else. The sequencer's
  own release is its source at the tag, which an application depends on
  through Cargo.
- The sequencer's tests, the watchdog's tests and the benchmarks depend on
  it. They need an application, and this is the one there is.
- Its guest crate (`wallet/canonical-app/`) runs a scheduler inside the
  machine. `src/scheduler/mod.rs` reads the inputs and writes the outputs,
  and the logic is `sequencer_core::scheduler`. Today that scheduler is an
  example. Each application implements its own, following the
  specification (`sequencer/docs/protocol/scheduler-semantics.md`). It is
  not yet a reference implementation for others to link.

None of these makes the wallet a product. The sequencer is the product.
The layout of the repository and its documents are not arranged around
the wallet, and new work should not be.

One caution. `src/scheduler/mod.rs` is example code, and a mistake in it
still makes the wallet's guest disagree with the sequencer. Review a
change to it as protocol code (see `AGENTS.md`), although it sits here.
