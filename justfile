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
anvil_dump_sha256 := "cbdb076f72c28b33c073f2666b6d323ee14f43cc6a9fb177a99a5b80a5403d66"
production_anvil_dump_sha256 := "8e7cfdc184893d47beaca92669334f6c373a1c477aa6e29e7bf2aa4e273e2485"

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

# One Anvil dump of the rollups-contracts release under sequencer/tests/.deps:
# fetched (from the repository if a copy is there), SHA256-verified, unpacked.
# An archive fetched anew replaces what was unpacked under its name before.
[private]
anvil-dump name sha256:
    @mkdir -p {{anvil_dump_deps}}
    @if [[ ! -f {{anvil_dump_deps}}/{{name}}.tar.gz ]]; then rm -rf {{anvil_dump_deps}}/{{name}}; if [[ -f {{root_anvil_dump_dir}}/{{name}}.tar.gz ]]; then cp {{root_anvil_dump_dir}}/{{name}}.tar.gz {{anvil_dump_deps}}/; else wget {{anvil_dump_url}}/{{name}}.tar.gz -O {{anvil_dump_deps}}/{{name}}.tar.gz; fi; fi
    @echo "{{sha256}}  {{anvil_dump_deps}}/{{name}}.tar.gz" | shasum -a 256 -c - >/dev/null || { echo "SHA256 mismatch for {{anvil_dump_deps}}/{{name}}.tar.gz — delete it and re-run 'just setup'"; exit 1; }
    @if [[ ! -f {{anvil_dump_deps}}/{{name}}/state.json ]]; then rm -rf {{anvil_dump_deps}}/{{name}}; mkdir -p {{anvil_dump_deps}}/{{name}}; tar -xzf {{anvil_dump_deps}}/{{name}}.tar.gz -C {{anvil_dump_deps}}/{{name}}; fi

# Rollups-contracts anvil dumps (SHA256-verified) + sequencer/tests/contracts fixtures.
setup-devnet-deps: (anvil-dump anvil_dump_name anvil_dump_sha256) (anvil-dump production_anvil_dump_name production_anvil_dump_sha256)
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
