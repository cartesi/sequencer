#!/usr/bin/env bash
# Fail when an in-tree copy of a toolchain-pins.env version drifts. Files that
# can read the pins (workflows, justfiles) do; this checks those that cannot:
# Cargo.toml and Rust constants.
#
# `--upstream`, run before each release, also checks the pins that pair with
# the emulator: the kernel release and the guest tools must be the LINUX_TAG
# and MACHINE_GUEST_TOOLS_TAG of the emulator's dependencies.lock at
# CARTESI_MACHINE_VERSION, the kernel's SHA-512 the one its release publishes,
# and the guest-tools submodule at the commit that tag names. Nothing in-tree
# can check that pairing, since cartesi/linux tags name the kernel version and
# a submodule records a commit. Needs curl, git and the network.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
pins="${root}/toolchain-pins.env"

# load-toolchain-pins appends KEY=value lines to $GITHUB_ENV verbatim.
if grep -nvE '^(#.*|[A-Z][A-Z0-9_]*=[^[:space:]#]+)?$' "${pins}"; then
  echo "toolchain-pins.env: the lines above are not KEY=value" >&2
  exit 1
fi
# shellcheck disable=SC1090
source "${pins}"

errors=0
fail() { echo "$1" >&2; errors=$((errors + 1)); }
# require FILE TEXT: the repo-relative FILE must contain TEXT verbatim.
require() { grep -qF -- "$2" "${root}/$1" || fail "$1 does not contain: $2"; }

# A cartesi/linux release names its assets after its tag.
[[ "${CARTESI_LINUX_KERNEL_FILENAME}" == "linux-${CARTESI_LINUX_RELEASE#v}.bin" ]] \
  || fail "CARTESI_LINUX_KERNEL_FILENAME must be linux-${CARTESI_LINUX_RELEASE#v}.bin"
[[ "${CARTESI_LINUX_KERNEL_SHA512}" =~ ^[0-9a-f]{128}$ ]] \
  || fail "CARTESI_LINUX_KERNEL_SHA512 must be 128 lowercase hex characters"

require Cargo.toml "cartesi-rollups-contracts = \"=${ROLLUPS_CONTRACTS_VERSION}\""
require sequencer/tests/harness/src/paths.rs \
  "cartesi-rollups-contracts-${ROLLUPS_CONTRACTS_VERSION}-anvil-${FOUNDRY_VERSION#v}-three-level\""
require sling/node/src/blockchain_reader/test_utils.rs \
  "cartesi-rollups-contracts-${ROLLUPS_CONTRACTS_VERSION}-anvil-${FOUNDRY_VERSION#v}-three-level\""
require sling/e2e/src/chain.rs \
  "cartesi-rollups-contracts-${ROLLUPS_CONTRACTS_VERSION}-anvil-${FOUNDRY_VERSION#v}-three-level\""
# The release's other devnet state, with PRT's production table.
require sling/node/src/blockchain_reader/test_utils.rs \
  "cartesi-rollups-contracts-${ROLLUPS_CONTRACTS_VERSION}-anvil-${FOUNDRY_VERSION#v}\""
require sling/e2e/src/chain.rs \
  "cartesi-rollups-contracts-${ROLLUPS_CONTRACTS_VERSION}-anvil-${FOUNDRY_VERSION#v}\""

# The image is named by digest, and the binary it holds by content.
[[ "${BUSYBOX_IMAGE}" =~ @sha256:[0-9a-f]{64}$ ]] \
  || fail "BUSYBOX_IMAGE must name the image by digest (@sha256:...)"
[[ "${BUSYBOX_SHA256}" =~ ^[0-9a-f]{64}$ ]] \
  || fail "BUSYBOX_SHA256 must be 64 lowercase hex characters"

if [[ "${1:-}" == --upstream ]]; then
  lock="$(curl -fsSL "https://raw.githubusercontent.com/cartesi/machine-emulator/${CARTESI_MACHINE_VERSION}/dependencies.lock")"
  linux_tag="$(sed -n 's/^LINUX_TAG?=//p' <<<"${lock}")"
  tools_tag="$(sed -n 's/^MACHINE_GUEST_TOOLS_TAG?=//p' <<<"${lock}")"
  [[ "${linux_tag}" == "${CARTESI_LINUX_RELEASE}" ]] \
    || fail "CARTESI_LINUX_RELEASE is ${CARTESI_LINUX_RELEASE}; emulator ${CARTESI_MACHINE_VERSION} pairs ${linux_tag:-nothing}"
  [[ "${tools_tag}" == "v${MACHINE_GUEST_TOOLS_VERSION}" ]] \
    || fail "MACHINE_GUEST_TOOLS_VERSION is ${MACHINE_GUEST_TOOLS_VERSION}; emulator ${CARTESI_MACHINE_VERSION} pairs ${tools_tag:-nothing}"
  # An annotated tag lists its commit on the peeled (^{}) line, after the tag's own.
  guest_tools=machine/guest/machine-guest-tools
  submodule_commit="$(git -C "${root}" ls-files -s "${guest_tools}" | cut -d' ' -f2)"
  tag_commit="$(git ls-remote https://github.com/cartesi/machine-guest-tools \
    "refs/tags/v${MACHINE_GUEST_TOOLS_VERSION}" "refs/tags/v${MACHINE_GUEST_TOOLS_VERSION}^{}" | tail -n 1 | cut -f1)"
  [[ -n "${submodule_commit}" && "${submodule_commit}" == "${tag_commit}" ]] \
    || fail "${guest_tools} is at ${submodule_commit:-no commit}; v${MACHINE_GUEST_TOOLS_VERSION} is ${tag_commit:-unknown}"
  if ! published="$(curl -fsSL "https://github.com/cartesi/linux/releases/download/${CARTESI_LINUX_RELEASE}/${CARTESI_LINUX_KERNEL_FILENAME}.sha512")"; then
    fail "cannot fetch ${CARTESI_LINUX_KERNEL_FILENAME}.sha512 from cartesi/linux ${CARTESI_LINUX_RELEASE}"
  elif [[ "${published%% *}" != "${CARTESI_LINUX_KERNEL_SHA512}" ]]; then
    fail "CARTESI_LINUX_KERNEL_SHA512 differs from the one ${CARTESI_LINUX_RELEASE} publishes"
  fi
fi

if ((errors > 0)); then exit 1; fi
echo "toolchain pins aligned"
