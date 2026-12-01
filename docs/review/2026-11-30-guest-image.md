# Guest image rebuild, 2026-11-30

**Consumer:** the release notes of the next canonical guest image, and the next
change that moves the template hash, which compares against these values.
**Retire** this record once that change records its own hashes.

Three changes move the template hash together: Cartesi Machine v0.23.0 with
guest tools v0.18.1, rollups-contracts 3.0.0-beta.1 (the portal address is
compiled into the wallet), and the image itself, now a static binary in a root
filesystem that holds no distribution and is mounted read-only. What moves the
hash, and why the image is built this way, is in
[`docs/cartesi-machine.md`](../cartesi-machine.md#versions-are-all-or-nothing).

## Method

- Hashes: `just canonical-build-machine-image`,
  `just canonical-build-machine-image-sepolia` and the test guest's
  `build-image` at `8fab005f`, each printing its hash; cartesi-machine 0.23.0,
  kernel `6.18.56-ctsi-1`, cross 0.2.5, xgenext2fs 1.5.6, on macOS arm64.
- Reproduction: a fresh clone at another path, with no `target/` and no build
  outputs, gave the same three hashes and the same SHA-256 for the rootfs tar,
  the ext2 image, both dapps and `xhalt`.
- Behavior: [`tests/fixtures/consensus_vectors_v1.json`](https://github.com/cartesi/sequencer/blob/8fab005f54f09f3bc83b2fb402bf83a89cd845a3/tests/fixtures/consensus_vectors_v1.json)
  is byte-identical, and `just canonical-test-guest` checks it in the built
  image (17 cases, 5 golden, 1 of hostile inputs against the native scheduler).
  The devnet and watchdog e2e suites pass on these images.

## Results

| Image | Initial hash | Cycles to the first yield |
|---|---|---|
| Devnet | `0x95e16d25c969ddb0e7532b9f1dd6dde458d73fb15910576f8e5f49745407f854` | 43354472 |
| Sepolia | `0x08c50601608426a578d6f33895f95bd3151536b7801f4c0e2d3f63780a391b43` | 43354472 |
| Watchdog test guest | `0x78fe81c7d67b5acb66f901b57c6c539609ec8941a19a253468c19dc6a1734a02` | 46672389 |

| Artifact | SHA-256 |
|---|---|
| Devnet dapp | `e01c7836d1678977e24f1f852998b3124f7d552eac50a2d87470b7433c039e8a` |
| Sepolia dapp | `34b136ccf4512d896fe2e9bf22a1ce0b1bcf22c4856a8565b3dc0b4d8abf7ce1` |
| `xhalt` | `ca44bba13aac39cbace04ba35046331e052281df9cfd26025adaa9cffe80db45` |
| Test guest dapp | `06ff0a166eea452da864e84377f82e47702262e62554079e0a7d4625beb4b59c` |

The root filesystem is 2.4 MB, where the Alpine one was 25.7 MB, and the boot
takes 43.4M cycles, where it took 54.0M.

## Why earlier hashes do not compare

The hashes of the 2026-10-14 record, which this one replaces, held on one
machine only. busybox `adduser` wrote the build day into `/etc/shadow`, and
Docker's layer cache kept the day that layer was first built on each machine.
That record's cold builds cleared `target/` and not the layer cache, so they
agreed with each other and with no other machine.

## Limits

Both builds ran on one host, with one Docker and one Nix shell. CI and the
release build on linux/amd64; the release manifest records the hashes they
get. The vectors are samples: equivalence beyond them rests on `canonical-test`
and the devnet e2e suite. Guest report text and cycle counts are not consensus.
A warm `target/` built partly before `rust-src` arrived gives a hash no cold
build reproduces; measure hashes cold.
