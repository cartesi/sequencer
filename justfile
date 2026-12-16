set shell := ["bash", "-euo", "pipefail", "-c"]

# Nested justfiles as modules: `just watchdog <r>`, `just canonical <r>`,
# `just bench <r>`, `just programs <r>`, `just sling <r>` (also
# `just <mod> --list`). The curated recipes below are top-level shortcuts for
# the common cross-cutting operations.

# the watchdog: its tests, its native Lua modules, its doctor
mod watchdog 'sequencer/watchdog/justfile'
# the wallet example's guest: its dependencies, machine images and tests
mod canonical 'examples/wallet/canonical-app/justfile'
# the sequencer's benchmarks
mod bench 'sequencer/tests/benchmarks/justfile'
# the stock test programs the node's tests load
mod programs 'machine/test-programs/justfile'
# the sling node: setup, doctor, the ignored tests and the measurements
mod sling 'sling/justfile'

# ── Devnet dependency pins ───────────────────────────────────────────
# The pre-deployed Anvil states published by the rollups-contracts release,
# plus the forge-built MockERC20 fixture. Consumed by sequencer/tests/harness
# (and through it e2e, benchmarks, and the watchdog compare harness) and by
# the node's tests (sling/node, sling/e2e), so the setup recipe lives here at
# the root; the versions come from toolchain-pins.env.
# The release publishes one state per tournament table. The tests load the
# one with PRT's three-level test table, whose clocks are short enough for
# a dispute in a test. The one under the plain name has PRT's production
# table, and one test of the node's end-to-end crate starts on it.
rollups_contracts_version := `grep '^ROLLUPS_CONTRACTS_VERSION=' toolchain-pins.env | cut -d= -f2`
anvil_version := `sed -n 's/^FOUNDRY_VERSION=v//p' toolchain-pins.env`
production_anvil_dump_name := "cartesi-rollups-contracts-" + rollups_contracts_version + "-anvil-" + anvil_version
anvil_dump_name := production_anvil_dump_name + "-three-level"
anvil_dump_url := "https://github.com/cartesi/rollups-contracts/releases/download/v" + rollups_contracts_version
anvil_dump_deps := "sequencer/tests/.deps"
root_anvil_dump_dir := "provisional"
# The release publishes no checksum file, so the hashes are pinned here
# (trust-on-first-use, same model as toolchain-pins.env) to catch a
# replaced/corrupted release asset.
anvil_dump_sha256 := "5d02b4587939262fa1150143029acd8ec62e6a32f1b907a47a2af1b0bae2e169"
production_anvil_dump_sha256 := "d0110751a0a0f6f65d18559a36338a53f547523e5e1dead1f129ef6a9aca3263"

default:
    @just --list

check:
    cargo check --workspace

check-all-targets:
    cargo check --workspace --all-targets

test:
    cargo test --workspace

test-watchdog:
    just watchdog test

test-watchdog-e2e:
    just watchdog test-e2e

# Build the watchdog's vendored native Lua modules (lcurl, lfs) into sequencer/.deps/lua.
watchdog-lua-deps:
    @just watchdog lua-deps

# Anvil + rollups + a set-up wallet-sequencer-devnet; prints endpoints and watchdog exports until Ctrl+C.
devnet: setup ensure-machine-image
    cargo build -p wallet-sequencer --bin wallet-sequencer-devnet
    cargo build -p rollups-e2e --bin devnet-stack
    cargo run -p rollups-e2e --bin devnet-stack

test-watchdog-compare-harness: setup watchdog-lua-deps ensure-machine-image
    cargo build -p wallet-sequencer --bin wallet-sequencer-devnet -p rollups-e2e --bin rollups-e2e
    cargo run -p rollups-e2e --bin rollups-e2e -- watchdog_genesis_compare_test --exact --nocapture

# Run the sequencer crate's tests.
test-sequencer:
    cargo test -p sequencer

# More than one at a time, once this recipe has built everything:
# `cargo run -p rollups-e2e --bin rollups-e2e -- --test-threads 4`. That was
# run on a laptop only, not on CI's runner.
# Run the devnet scenarios, one at a time.
test-rollups-e2e: setup ensure-machine-image ensure-sepolia-machine-image
    cargo build -p wallet-sequencer --bin wallet-sequencer-devnet -p c-wallet-engine --bin c-wallet-genesis -p c-wallet-sequencer --bin c-wallet-sequencer -p rollups-e2e --bin rollups-e2e
    cargo run -p rollups-e2e --bin rollups-e2e

ensure-machine-image:
    @test -d examples/wallet/canonical-app/out/canonical-machine-image || just canonical build-machine-image

ensure-sepolia-machine-image:
    @test -d examples/wallet/canonical-app/out/canonical-machine-image-sepolia || just canonical build-machine-image-sepolia

# One Anvil dump of the rollups-contracts release under sequencer/tests/.deps:
# fetched (from the repository if a copy is there), SHA256-verified, unpacked.
# The recipe leaves nothing for a person to delete. An archive already there
# that is not the pinned one is fetched again, and the state is unpacked
# again unless it came from the pinned archive: `.archive-sha256` beside
# `state.json` holds the hash of the archive it was unpacked from.
[private]
anvil-dump name sha256:
    #!/usr/bin/env bash
    set -euo pipefail
    archive="{{anvil_dump_deps}}/{{name}}.tar.gz"
    state="{{anvil_dump_deps}}/{{name}}"
    source="{{anvil_dump_url}}/{{name}}.tar.gz"
    if [[ -f "{{root_anvil_dump_dir}}/{{name}}.tar.gz" ]]; then
        source="{{root_anvil_dump_dir}}/{{name}}.tar.gz"
    fi
    machine/test-programs/script/fetch.sh "$source" "{{sha256}}" "$archive"
    if [[ "$(cat "$state/.archive-sha256" 2>/dev/null)" != "{{sha256}}" ]]; then
        rm -rf "$state" "$state.unpacking"
        mkdir -p "$state.unpacking"
        tar -xzf "$archive" -C "$state.unpacking"
        echo "{{sha256}}" > "$state.unpacking/.archive-sha256"
        mv "$state.unpacking" "$state"
    fi

# Fails unless the state unpacked under that name came from the pinned archive.
[private]
anvil-dump-ready name sha256:
    @[[ "$(cat "{{anvil_dump_deps}}/{{name}}/.archive-sha256" 2>/dev/null)" == "{{sha256}}" ]] || { \
        echo "doctor: the devnet state {{name}} is missing or is not the pinned one; run 'just sling setup'"; exit 1; }

# Both devnet states of the rollups-contracts release, where the tests load them.
devnet-states: (anvil-dump anvil_dump_name anvil_dump_sha256) (anvil-dump production_anvil_dump_name production_anvil_dump_sha256)

# What `just sling doctor` asks about them.
[private]
devnet-states-ready: (anvil-dump-ready anvil_dump_name anvil_dump_sha256) (anvil-dump-ready production_anvil_dump_name production_anvil_dump_sha256)

# Both devnet states + the sequencer/tests/contracts fixtures.
setup-devnet-deps: devnet-states
    forge build --root sequencer/tests/contracts

# `just sling setup` is the part the node's tests need.
# everything the tests of the whole repository need
setup:
    git submodule update --init
    just canonical download-deps
    just sling setup
    just setup-devnet-deps
    just watchdog-lua-deps

doctor:
    just watchdog doctor

canonical-build-machine-image:
    just canonical build-machine-image

canonical-build-machine-image-sepolia:
    just canonical build-machine-image-sepolia

canonical-test-guest:
    just canonical test-guest

canonical-print-build-hashes:
    just canonical print-build-hashes

clean:
    cargo clean
    rm -rf sequencer-data
    rm -rf sequencer/tests/.deps
    rm -rf sequencer/tests/contracts/out sequencer/tests/contracts/cache
    just canonical clean
    just bench clean

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all --check

clippy:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

verify: fmt-check check test clippy
