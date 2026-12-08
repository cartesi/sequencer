// (c) Cartesi and individual authors (see AUTHORS)
// SPDX-License-Identifier: Apache-2.0 (see LICENSE)
use std::{
    env,
    path::{Path, PathBuf},
};

const C_API_HEADER: &str = "cm.h";
const C_API_VERSION_HEADER: &str = "cm-version.h";

fn main() {
    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    // The bindings link an installed emulator and build none: the release
    // package, a Nix store path, or any directory that holds libcartesi.a.
    let lib_dir = env::var_os("LIBCARTESI_PATH")
        .map(PathBuf::from)
        .expect("set LIBCARTESI_PATH to the directory that holds libcartesi.a");
    assert!(
        lib_dir.is_absolute(),
        "LIBCARTESI_PATH must be an absolute directory, found `{}`",
        lib_dir.display()
    );
    link_external(&lib_dir, &out_path);
    let include_path = external_include_path(&lib_dir);

    // Static link. The upstream release package's archive references
    // libslirp; `link_external` adds that dependency when it is referenced.
    println!("cargo:rustc-link-lib=static=cartesi");

    // OpenMP linker configuration (cross-platform)
    if cfg!(target_os = "macos") {
        // macOS: Try Homebrew first, then MacPorts
        let homebrew_libomp = PathBuf::from("/opt/homebrew/opt/libomp");
        if homebrew_libomp.exists() {
            println!("cargo:rustc-link-search={}/lib", homebrew_libomp.display());
            println!("cargo:rustc-link-lib=omp");
        } else {
            let macports_libomp = PathBuf::from("/opt/local/lib/libomp");
            if macports_libomp.exists() {
                println!("cargo:rustc-link-search=/opt/local/lib/libomp");
                println!("cargo:rustc-link-lib=gomp");
            } else {
                // Fallback: let system linker find it
                println!("cargo:rustc-link-lib=omp");
            }
        }
    } else {
        // Linux and other Unix-like systems: libgomp comes with GCC
        println!("cargo:rustc-link-lib=gomp");
    }

    let api_header = include_path.join(C_API_HEADER);
    let api_version_header = include_path.join(C_API_VERSION_HEADER);
    assert!(
        api_header.is_file(),
        "Cartesi Machine C API header not found at `{}`; set `INCLUDECARTESI_PATH` to the directory containing `{C_API_HEADER}`",
        api_header.display()
    );
    assert!(
        api_version_header.is_file(),
        "Cartesi Machine version header not found at `{}`; `{C_API_HEADER}` includes `{C_API_VERSION_HEADER}`",
        api_version_header.display()
    );
    println!("cargo:rerun-if-changed={}", api_header.display());
    println!("cargo:rerun-if-changed={}", api_version_header.display());

    let machine_bindings = bindgen::Builder::default()
        .header(api_header.to_str().unwrap())
        .allowlist_item("^cm_.*")
        .allowlist_item("^CM_.*")
        .merge_extern_blocks(true)
        .prepend_enum_name(false)
        .translate_enum_integer_types(true)
        .generate()
        .expect("Unable to generate machine bindings");

    machine_bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write machine bindings");

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo::rerun-if-env-changed=LIBCARTESI_PATH");
    println!("cargo::rerun-if-env-changed=INCLUDECARTESI_PATH");
}

fn external_include_path(lib_dir: &Path) -> PathBuf {
    env::var_os("INCLUDECARTESI_PATH")
        .map(PathBuf::from)
        .inspect(|path| {
            assert!(
                path.is_absolute(),
                "INCLUDECARTESI_PATH must be an absolute directory, found `{}`",
                path.display()
            );
        })
        .unwrap_or_else(|| {
            lib_dir
                .parent()
                .unwrap_or_else(|| {
                    panic!(
                        "cannot infer the Cartesi Machine include directory from `{}`; set `INCLUDECARTESI_PATH`",
                        lib_dir.display()
                    )
                })
                .join("include/cartesi-machine")
        })
}

// Stage the external static archives into OUT_DIR and search only there.
// Searching the provider's lib dir directly is not safe: it usually also
// contains libcartesi dylibs, and ld64 prefers a dylib over an archive
// even under rustc's `static=` modifier, producing binaries that need an
// rpath into the provider's tree at runtime.
fn link_external(libdir: &Path, out_path: &Path) {
    let cartesi = libdir.join("libcartesi.a");
    println!("cargo:rerun-if-changed={}", cartesi.display());
    stage_archive(&cartesi, out_path);

    println!("cargo:rustc-link-search={}", out_path.display());
    if references_slirp(&cartesi) {
        link_slirp();
    }
}

// An archive built with slirp names slirp's symbols; a `slirp=no` one (Nix's)
// does not, and linking libslirp anyway requires it at build time and loads
// it at run time for nothing.
fn references_slirp(archive: &Path) -> bool {
    let bytes = std::fs::read(archive)
        .unwrap_or_else(|e| panic!("failed to read `{}`: {e}", archive.display()));
    let symbol = b"slirp_new";
    bytes.windows(symbol.len()).any(|window| window == symbol)
}

// ld64 searches neither Homebrew's nor MacPorts' library directory by
// default. Homebrew's keg holds only libslirp; MacPorts' directory is shared,
// but it is searched after OUT_DIR, which already holds the staged archives.
fn link_slirp() {
    if cfg!(target_os = "macos") {
        for dir in ["/opt/homebrew/opt/libslirp/lib", "/opt/local/lib"] {
            if Path::new(dir).join("libslirp.dylib").exists() {
                println!("cargo:rustc-link-search={dir}");
                break;
            }
        }
    }
    println!("cargo:rustc-link-lib=slirp");
}

fn stage_archive(archive: &Path, out_path: &Path) {
    let staged = out_path.join(archive.file_name().unwrap());
    // fs::copy preserves the source mode; a nix-store source stages a
    // read-only copy that the next build-script run cannot overwrite.
    if staged.exists() {
        std::fs::remove_file(&staged)
            .unwrap_or_else(|e| panic!("failed to unstage `{}`: {e}", staged.display()));
    }
    std::fs::copy(archive, &staged)
        .unwrap_or_else(|e| panic!("failed to copy `{}` to OUT_DIR: {e}", archive.display()));
}
