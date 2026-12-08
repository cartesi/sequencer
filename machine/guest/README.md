# Guest SDK

The crates an application author uses on the canonical side: to build the
Cartesi Machine guest (`examples/wallet/canonical-app`), to encode its rollup inputs
and outputs, and to test the stored guest image (`examples/wallet/canonical-test`).
The watchdog's test guest (`sequencer/watchdog/test-guest`) uses them too. The client
side of the SDK is `sequencer/sequencer-rust-client`. These crates are workspace members and
are not published.

## Provenance

- **Rust crates:** imported from
  [GCdePaula/cartesi-tools-rs](https://github.com/GCdePaula/cartesi-tools-rs)
  at rev `ed14b98ecfe9796dc3ca7c9b96bfdbf0ef9baf22`
  (`guest/libcmt-sys`, `guest/trolley`, `host/testsi`, and `types`, renamed
  here to `rollups-types`; its examples were not imported). Since then they
  have been updated here for later Cartesi Machine releases. Apache-2.0
  licensed.
- **Guest tools** (`machine-guest-tools/`): a git submodule of
  [cartesi/machine-guest-tools](https://github.com/cartesi/machine-guest-tools)
  at the release `MACHINE_GUEST_TOOLS_VERSION` names in `toolchain-pins.env`,
  which pairs with the emulator release there. It supplies libcmt's sources
  and `cartesi-init`. Fetch it with `git submodule update --init`, which
  `just setup` runs. `scripts/verify-toolchain-pins.sh --upstream` checks that
  its commit is the one the release's tag names.

## Crates

- **`libcmt-sys`**: raw bindgen bindings to libcmt, built from the submodule.
  On `riscv64` targets `build.rs` builds the real library with
  `riscv64-unknown-linux-musl-gcc` (from the pinned `cross` image). On the host
  it builds libcmt's mock I/O backend, so the guest crates still compile and
  lint there.
- **`trolley`**: a safe guest-side rollup API over libcmt: the input loop,
  vouchers, notices, reports and GIO.
- **`testsi`** (with its proc-macro crate `testsi-macros`): a host-side test
  harness that loads a stored machine image and feeds it advance-state inputs.
  It uses the Cartesi Machine v0.23 Rust bindings from
  [cartesi/dave](https://github.com/cartesi/dave), pinned by rev in
  `machine/testsi/Cargo.toml`. These link the prebuilt emulator named by
  `LIBCARTESI_PATH` / `INCLUDECARTESI_PATH`: the dev flake exports both, and so
  does CI when it installs the emulator `.deb`.
- **`rollups-types`**: the Cartesi Rollups ABI types (`EvmAdvance` input,
  vouchers, notices, portal deposit encodings), shared by the guest and host
  crates; `examples/wallet/app-core` decodes portal deposits with it.
- **`xhalt`**: the helper `cartesi-init` calls to halt the machine with a
  failing entrypoint's exit status
  ([why](../../docs/cartesi-machine.md#the-guest-side)).

## Guest image

[`rootfs/mkrootfs.py`](rootfs/mkrootfs.py) writes the root filesystem every
guest image here boots: a static busybox, `cartesi-init`, `xhalt`, the account
files under `rootfs/etc`, and the application, with every entry's metadata
fixed in the script. [Cartesi Machine facts](../../docs/cartesi-machine.md#the-guest-side)
says why it holds nothing else.

## Updating the guest tools

1. Check out the new release's tag in `machine-guest-tools/` and stage the
   submodule.
2. Set `MACHINE_GUEST_TOOLS_VERSION` in `toolchain-pins.env`.
3. Run `scripts/verify-toolchain-pins.sh --upstream`, and review the
   submodule's diff between the two tags: it is the change to the guest.
