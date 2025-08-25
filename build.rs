extern crate bindgen;

use std::env;
use std::path::PathBuf;

fn main() {
    if !std::env::var("TARGET").unwrap().contains("-linux") {
        return;
    }

    let avahi_client_lib = pkg_config::probe_library("avahi-client").unwrap();

    let include_paths = avahi_client_lib
        .include_paths
        .iter()
        .map(|path| format!("-I{}", path.to_string_lossy()));

    bindgen::Builder::default()
        .header("wrapper.h")
        .ctypes_prefix("::libc")
        .size_t_is_usize(true)
        .clang_args(include_paths)
        .bitfield_enum("AvahiClientFlags")
        .generate()
        .expect("failed to generate bindings")
        .write_to_file(PathBuf::from(env::var("OUT_DIR").unwrap()).join("bindings.rs"))
        .expect("failed to write bindings to file");
}

