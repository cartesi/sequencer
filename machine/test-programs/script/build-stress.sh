#!/usr/bin/env bash
set -euo pipefail

script_dir="$(CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
programs_dir="$(CDPATH='' cd -- "${script_dir}/.." && pwd -P)"
readonly programs_dir

CDPATH='' cd -- "$programs_dir"
mkdir -p stress
cartesi-machine --ram-image=./linux.bin --final-hash \
    --flash-drive=label:root,data_filename:./rootfs.ext2 \
    --revert-mode=none --store=./stress/machine-image \
    -- "while true; do yield manual rx-accepted; dd if=/dev/zero bs=1M count=8 2>/dev/null | sha256sum > /dev/null; done"
