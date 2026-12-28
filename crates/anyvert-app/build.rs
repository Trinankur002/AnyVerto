fn main() {
    // `unrar_sys` on Windows MSVC calls registry and crypto APIs in advapi32.lib.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rustc-link-lib=advapi32");
    }
}
