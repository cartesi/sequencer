#!/usr/bin/env bash
# Emit the release manifest, to --output or to standard output. It ties the
# sling node (tarballs and image), the watchdog image, the example's binary
# and machine images (the toy wallet, shipped for testers; kinds `example_*`),
# and the toolchain pins to one commit.
# The sequencer itself is a library: its release is the source at `release_tag`.
# `--template-hashes FILE` takes `<chain>=0x<hash>` lines and records each
# canonical image's template hash, the value its application deploys with.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
pins="${root}/toolchain-pins.env"

usage() {
  echo "usage: $0 --tag TAG [--git-sha SHA] [--template-hashes FILE] [--output PATH]" >&2
  exit 1
}

tag=""
git_sha=""
template_hashes=""
output=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --tag)
      tag="${2:-}"
      shift 2
      ;;
    --git-sha)
      git_sha="${2:-}"
      shift 2
      ;;
    --template-hashes)
      template_hashes="${2:-}"
      shift 2
      ;;
    --output)
      output="${2:-}"
      shift 2
      ;;
    *)
      usage
      ;;
  esac
done

if [[ -z "${tag}" ]]; then
  usage
fi

if [[ -z "${git_sha}" ]]; then
  git_sha="$(git -C "${root}" rev-parse HEAD 2>/dev/null || echo unknown)"
fi

if [[ ! -f "${pins}" ]]; then
  echo "missing ${pins}" >&2
  exit 1
fi

set -a
# shellcheck disable=SC1090
source "${pins}"
set +a
# rust-toolchain.toml is the only Rust pin.
RUST_TOOLCHAIN="$(sed -nE 's/^channel[[:space:]]*=[[:space:]]*"([^"]+)".*/\1/p' "${root}/rust-toolchain.toml")"
[[ -n "${RUST_TOOLCHAIN}" ]] || { echo "no channel in ${root}/rust-toolchain.toml" >&2; exit 1; }
export RUST_TOOLCHAIN

artifacts_json="$(cat <<EOF
[
  {"name":"example-wallet-sequencer-${tag}-linux-amd64.tar.gz","kind":"example_binary","arch":"amd64"},
  {"name":"example-wallet-sequencer-${tag}-linux-arm64.tar.gz","kind":"example_binary","arch":"arm64"},
  {"name":"example-canonical-machine-image-devnet-${tag}.tar.gz","kind":"example_cm_image","chain":"devnet"},
  {"name":"example-canonical-machine-image-sepolia-${tag}.tar.gz","kind":"example_cm_image","chain":"sepolia"},
  {"name":"ghcr.io/cartesi/sequencer-watchdog:${tag}","kind":"watchdog_image","format":"oci","arch":"multi","registry":"ghcr"},
  {"name":"docker.io/cartesi/sequencer-watchdog:${tag}","kind":"watchdog_image","format":"oci","arch":"multi","registry":"dockerhub"},
  {"name":"cartesi-sling-node-${tag}-linux-amd64.tar.gz","kind":"sling_node","arch":"amd64"},
  {"name":"cartesi-sling-node-${tag}-linux-arm64.tar.gz","kind":"sling_node","arch":"arm64"},
  {"name":"ghcr.io/cartesi/sling-node:${tag}","kind":"sling_node_image","format":"oci","arch":"multi","registry":"ghcr"},
  {"name":"docker.io/cartesi/sling-node:${tag}","kind":"sling_node_image","format":"oci","arch":"multi","registry":"dockerhub"}
]
EOF
)"

emit_manifest() {
  python3 - "${tag}" "${git_sha}" "${artifacts_json}" "${template_hashes}" <<'PY'
import json, os, re, sys

tag, git_sha, artifacts_json, template_hashes = sys.argv[1:5]
artifacts = json.loads(artifacts_json)
if template_hashes:
    hashes = dict(line.split("=", 1) for line in open(template_hashes).read().split())
    for artifact in artifacts:
        if artifact["kind"] == "example_cm_image":
            template_hash = hashes[artifact["chain"]]
            if not re.fullmatch(r"0x[0-9a-f]{64}", template_hash):
                sys.exit(f"{artifact['chain']}: not a template hash: {template_hash}")
            artifact["template_hash"] = template_hash

manifest = {
    "release_tag": tag,
    "git_commit": git_sha,
    "bundle_version": tag,
    "toolchain": {
        "rust": os.environ["RUST_TOOLCHAIN"],
        "xgenext2fs": os.environ["XGENEXT2FS_VERSION"],
        "cartesi_machine": os.environ["CARTESI_MACHINE_VERSION"],
        "machine_guest_tools": os.environ["MACHINE_GUEST_TOOLS_VERSION"],
        "busybox": {
            "image": os.environ["BUSYBOX_IMAGE"],
            "sha256": os.environ["BUSYBOX_SHA256"],
        },
        "cross": os.environ["CROSS_VERSION"],
        "linux_kernel": {
            "release": os.environ["CARTESI_LINUX_RELEASE"],
            "filename": os.environ["CARTESI_LINUX_KERNEL_FILENAME"],
            "sha512": os.environ["CARTESI_LINUX_KERNEL_SHA512"],
        },
    },
    "artifacts": artifacts,
    "alignment": {
        "rule": "All artifacts sharing release_tag were built from git_commit with the same toolchain pins.",
        "watchdog_cm_bootstrap": f"To watch the example, use example-canonical-machine-image-<chain>-{tag}.tar.gz with CARTESI_WATCHDOG_CM_SNAPSHOT_DIR; another application uses its own image. cartesi-machine in the watchdog image matches CARTESI_MACHINE_VERSION.",
    },
}
json.dump(manifest, sys.stdout, indent=2)
sys.stdout.write("\n")
PY
}

if [[ -n "${output}" ]]; then
  emit_manifest > "${output}"
else
  emit_manifest
fi
