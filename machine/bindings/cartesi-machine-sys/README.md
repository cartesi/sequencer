# cartesi-machine-sys

This crate offers native bindings for the [cartesi emulator](https://github.com/cartesi/machine-emulator), enabling local manipulation of a Cartesi machine.

The build links an installed emulator and builds none. `LIBCARTESI_PATH`
must name, with an absolute path, the directory that holds `libcartesi.a`:
the library directory of the release package, a Nix store path, or a build
of your own. `INCLUDECARTESI_PATH` can select its `cm.h` and `cm-version.h`
headers with an absolute path; otherwise the conventional sibling
`include/cartesi-machine` directory is used.

The archive is linked statically. When it references libslirp, as the
release package's does, the build links libslirp too, so the machine that
builds and the one that runs both need it installed.
