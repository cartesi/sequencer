set shell := ["bash", "-euo", "pipefail", "-c"]

# Nested justfiles as modules: `just watchdog <r>`, `just canonical <r>`,
# `just bench <r>`, `just programs <r>`, `just sling <r>` (also
# `just <mod> --list`). The curated recipes below are top-level shortcuts for
# the common cross-cutting operations.
mod watchdog 'sequencer/watchdog/justfile'
mod canonical 'examples/wallet/canonical-app/justfile'
mod bench 'sequencer/tests/benchmarks/justfile'
mod programs 'machine/test-programs/justfile'
mod sling 'sling/justfile'

# ── Devnet dependency pins ───────────────────────────────────────────
# The pre-deployed Anvil state published by the rollups-contracts release,
# plus the forge-built MockERC20 fixture. Consumed by sequencer/tests/harness — and
# through it e2e, benchmarks, and the watchdog compare harness — so the
# setup recipe lives here at the root; the versions come from toolchain-pins.env.
# The release publishes one state per tournament table. The tests load the
# one with PRT's three-level test table, whose clocks are short enough for
# a dispute in a test.
rollups_contracts_version := `grep '^ROLLUPS_CONTRACTS_VERSION=' toolchain-pins.env | cut -d= -f2`
anvil_version := `sed -n 's/^FOUNDRY_VERSION=v//p' toolchain-pins.env`
anvil_dump_name := "cartesi-rollups-contracts-" + rollups_contracts_version + "-anvil-" + anvil_version + "-three-level"
anvil_dump_dir := "sequencer/tests/.deps/" + anvil_dump_name
anvil_dump_tar := "sequencer/tests/.deps/" + anvil_dump_name + ".tar.gz"
anvil_dump_url := "https://github.com/cartesi/rollups-contracts/releases/download/v" + rollups_contracts_version + "/" + anvil_dump_name + ".tar.gz"
root_anvil_dump_tar := "provisional/" + anvil_dump_name + ".tar.gz"
# The release publishes no checksum file, so the hash is pinned here
# (trust-on-first-use, same model as toolchain-pins.env) to catch a
# replaced/corrupted release asset.
anvil_dump_sha256 := "3152f0ec009342ad98264d01c5706ef1f02dc3d18ad876a9d375db04351419e6"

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

test-rollups-e2e: setup ensure-machine-image ensure-sepolia-machine-image
    cargo build -p wallet-sequencer --bin wallet-sequencer-devnet -p c-wallet-engine --bin c-wallet-genesis -p c-wallet-sequencer --bin c-wallet-sequencer -p rollups-e2e --bin rollups-e2e
    cargo run -p rollups-e2e --bin rollups-e2e

ensure-machine-image:
    @test -d examples/wallet/canonical-app/out/canonical-machine-image || just canonical build-machine-image

ensure-sepolia-machine-image:
    @test -d examples/wallet/canonical-app/out/canonical-machine-image-sepolia || just canonical build-machine-image-sepolia

# Rollups-contracts anvil dump (SHA256-verified) + sequencer/tests/contracts fixtures.
setup-devnet-deps:
    @mkdir -p sequencer/tests/.deps
    @if [[ ! -f {{anvil_dump_tar}} ]]; then if [[ -f {{root_anvil_dump_tar}} ]]; then cp {{root_anvil_dump_tar}} {{anvil_dump_tar}}; else wget {{anvil_dump_url}} -O {{anvil_dump_tar}}; fi; fi
    @echo "{{anvil_dump_sha256}}  {{anvil_dump_tar}}" | shasum -a 256 -c - >/dev/null || { echo "SHA256 mismatch for {{anvil_dump_tar}} — delete it and re-run 'just setup'"; exit 1; }
    @if [[ ! -f {{anvil_dump_dir}}/state.json ]]; then rm -rf {{anvil_dump_dir}}; mkdir -p {{anvil_dump_dir}}; tar -xzf {{anvil_dump_tar}} -C {{anvil_dump_dir}}; fi
    forge build --root sequencer/tests/contracts

setup:
    git submodule update --init
    just canonical download-deps
    just programs download-deps
    just programs build-programs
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
