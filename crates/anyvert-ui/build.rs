fn main() {
    println!("cargo:rerun-if-changed=assets/anyvert.rc");
    println!("cargo:rerun-if-changed=assets/anyvert.ico");
    #[cfg(windows)]
    {
        let _ = embed_resource::compile("assets/anyvert.rc", embed_resource::NONE);
    }
}
