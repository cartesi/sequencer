#!/usr/bin/env python3
# (c) Cartesi and individual authors (see AUTHORS)
# SPDX-License-Identifier: Apache-2.0 (see LICENSE)
"""Write a guest root filesystem as a tar.

It holds what `cartesi-init` needs and nothing else: a static busybox, the
init script, `xhalt`, two account files and the application. Entry order and
metadata are fixed here, so the tar depends on the files' bytes alone.
"""

import argparse
import io
import pathlib
import tarfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = (0, 0)
DAPP = (1000, 1000)  # the `dapp` account of etc/passwd and etc/group


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", help="the tar to write")
    parser.add_argument("--busybox", required=True)
    parser.add_argument("--cartesi-init", required=True)
    parser.add_argument("--xhalt", required=True)
    parser.add_argument("--dapp", required=True)
    parser.add_argument("--bin", action="append", default=[], metavar="NAME=FILE",
                        help="an extra executable for /usr/bin")
    args = parser.parse_args()

    # name -> (type, mode, owner, bytes or link target)
    entries = {
        "bin": ("dir", 0o755, ROOT, None),
        "bin/busybox": ("file", 0o755, ROOT, args.busybox),
        # `su` runs the account's shell, and busybox picks the applet by name.
        "bin/sh": ("link", 0o777, ROOT, "busybox"),
        "dapp": ("dir", 0o755, DAPP, None),
        "dapp/dapp": ("file", 0o755, DAPP, args.dapp),
        "etc": ("dir", 0o755, ROOT, None),
        "etc/group": ("file", 0o644, ROOT, HERE / "etc/group"),
        "etc/passwd": ("file", 0o644, ROOT, HERE / "etc/passwd"),
        "usr": ("dir", 0o755, ROOT, None),
        "usr/bin": ("dir", 0o755, ROOT, None),
        "usr/sbin": ("dir", 0o755, ROOT, None),
        "usr/sbin/cartesi-init": ("file", 0o755, ROOT, args.cartesi_init),
        "usr/sbin/xhalt": ("file", 0o755, ROOT, args.xhalt),
    }
    # Mount points: the root is read-only, so init cannot create them.
    for mount_point in ("dev", "proc", "run", "sys"):
        entries[mount_point] = ("dir", 0o755, ROOT, None)
    entries["tmp"] = ("dir", 0o1777, ROOT, None)
    for extra in args.bin:
        name, _, source = extra.partition("=")
        if not name or not source or "/" in name:
            parser.error(f"--bin takes NAME=FILE, not {extra!r}")
        entries[f"usr/bin/{name}"] = ("file", 0o755, ROOT, source)

    with tarfile.open(args.output, "w", format=tarfile.USTAR_FORMAT) as tar:
        # Sorted names put every directory before its contents.
        for name in sorted(entries):
            kind, mode, (uid, gid), source = entries[name]
            info = tarfile.TarInfo(name)
            info.mode, info.uid, info.gid, info.mtime = mode, uid, gid, 0
            if kind == "dir":
                info.type = tarfile.DIRTYPE
                tar.addfile(info)
            elif kind == "link":
                info.type = tarfile.SYMTYPE
                info.linkname = source
                tar.addfile(info)
            else:
                data = pathlib.Path(source).read_bytes()
                info.size = len(data)
                tar.addfile(info, io.BytesIO(data))


if __name__ == "__main__":
    main()
