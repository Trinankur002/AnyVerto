use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets/anyvert.ico");
    println!("cargo:rerun-if-changed=Cargo.toml");
    #[cfg(windows)]
    {
        let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_string());
        let mut parts: Vec<u32> = version
            .split(['.', '-', '+'])
            .take(3)
            .map(|p| p.parse::<u32>().unwrap_or(0))
            .collect();
        while parts.len() < 4 {
            parts.push(0);
        }
        let ver_comma = format!("{},{},{},{}", parts[0], parts[1], parts[2], parts[3]);
        let ver_dot = format!("{}.{}.{}.{}", parts[0], parts[1], parts[2], parts[3]);
        let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
        let icon_path = manifest_dir
            .join("assets")
            .join("anyvert.ico")
            .to_string_lossy()
            .replace('\\', "\\\\");
        let rc = format!(
            r#"1 ICON "{icon_path}"

1 VERSIONINFO
FILEVERSION     {ver_comma}
PRODUCTVERSION  {ver_comma}
FILEFLAGSMASK   0x3fL
FILEFLAGS       0x0L
FILEOS          0x40004L
FILETYPE        0x1L
FILESUBTYPE     0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "CompanyName",      "AnyVerto"
            VALUE "FileDescription",  "AnyVerto - An all-in-one, offline-first Windows file utility toolkit"
            VALUE "FileVersion",      "{ver_dot}"
            VALUE "InternalName",     "anyverto-ui.exe"
            VALUE "LegalCopyright",   "Copyright (c) 2026 Trinankur002 - PolyForm-Noncommercial-1.0.0"
            VALUE "OriginalFilename", "anyverto-ui.exe"
            VALUE "ProductName",      "AnyVerto"
            VALUE "ProductVersion",   "{ver_dot}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#
        );
        let out_rc = PathBuf::from(env::var("OUT_DIR").unwrap()).join("anyvert_generated.rc");
        fs::write(&out_rc, rc).expect("failed to write generated VERSIONINFO rc");
        let _ = embed_resource::compile(&out_rc, embed_resource::NONE);
    }
}
