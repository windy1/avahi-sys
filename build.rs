extern crate bindgen;

use std::env;
use std::path::PathBuf;

fn main() {
    if !std::env::var("TARGET").unwrap().contains("-linux") {
        return;
    }

    let mut config = pkg_config::Config::new();
    config.atleast_version("0.8");

    let path_args: Vec<String> = match config.probe("avahi-core") {
        Ok(library) => library
            .include_paths
            .iter()
            .map(|x| ["-I", x.to_str().unwrap()].concat())
            .collect(),
        Err(err) => std::panic!("{}", err),
    };

    println!("cargo:rustc-link-lib=avahi-client");
    println!("cargo:rustc-link-lib=avahi-common");

    bindgen::Builder::default()
        .header("wrapper.h")
        .ctypes_prefix("::libc")
        .size_t_is_usize(true)
        .bitfield_enum("AvahiClientFlags")
        .clang_args(path_args)
        .generate()
        .expect("failed to generate bindings")
        .write_to_file(PathBuf::from(env::var("OUT_DIR").unwrap()).join("bindings.rs"))
        .expect("failed to write bindings to file");
}
