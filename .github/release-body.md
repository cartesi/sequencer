## What this release is

The sequencer is a Rust library. Its release is the source at this tag. It is
not published to a registry; an application depends on it through Cargo:

```toml
sequencer = { git = "https://github.com/cartesi/sequencer", tag = "@TAG@" }
sequencer-core = { git = "https://github.com/cartesi/sequencer", tag = "@TAG@" }
```

An application builds the library with its own `Cargo.lock` and its own
profiles. The dependency versions that this repository's `Cargo.lock` pins,
and what its profiles set, reach the application's build only if the
application sets them itself.

One profile setting is about correctness. The library is tested with integer
overflow checks on, and this repository's release builds keep them on, so an
overflow panics and never wraps. An application gets the same arithmetic with
this in its own manifest:

```toml
[profile.release]
overflow-checks = true
```

The watchdog is a program, shipped as a container image:
`ghcr.io/cartesi/sequencer-watchdog:@TAG@` and
`docker.io/cartesi/sequencer-watchdog:@TAG@`.

## The example, for testers

The assets whose names start with `example-` are built from the example
application, a toy wallet (`examples/wallet/`). They are here so that testers
can run a sequencer without writing an application. Run them against a local
devnet or Sepolia and nowhere else: the wallet is not a real application and
was not written to be secure.

- `example-wallet-sequencer-@TAG@-linux-<arch>.tar.gz`: the sequencer library
  composed with the toy wallet, configured for Sepolia.
- `example-canonical-machine-image-<chain>-@TAG@.tar.gz`: the wallet's guest
  as a machine image, for the devnet and for Sepolia.

`release-manifest-@TAG@.json` lists every artifact with the commit and the
toolchain pins it was built from. `SHA256SUMS` covers the files on this page.
