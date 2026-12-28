# Third-Party Licenses

Anyvert itself is dual-licensed under `MIT OR Apache-2.0`.

Anyvert ships **zero external third-party applications**. All active functionality is compiled directly from the Rust crates listed below.

## Direct Workspace Dependencies

| Crate | Version | Purpose | License |
| :--- | :--- | :--- | :--- |
| `gpui` / `gpui_platform` | `=0.3.0` | GPU-accelerated native desktop UI | Apache-2.0 |
| `image` | `=0.25.10` | Pure-Rust raster images (`png`, `jpeg`, `webp`, `gif`, `bmp`, `tiff`, `ico`, `qoi`, `tga`, `pnm`, `hdr`, `exr`) | MIT OR Apache-2.0 |
| `resvg` / `usvg` / `tiny-skia` | `=0.49.0` / `=0.12.0` | Pure-Rust SVG rasterization | MPL-2.0 / MIT |
| `zip` | `=9.10.1` | Pure-Rust ZIP (`deflate-flate2-zlib-rs`) & Office/EPUB/CBZ containers | MIT |
| `tar` / `flate2` | `=0.4.47` / `=1.2.0` | Pure-Rust TAR / TAR.GZ / GZIP archives | MIT OR Apache-2.0 |
| `lopdf` | `=0.48.0` | Pure-Rust PDF merge, split, inspect, metadata strip, image extract | MIT |
| `calamine` | `=0.41.0` | Pure-Rust XLSX / XLSM / XLSB / XLS / ODS spreadsheet reading | MIT |
| `pulldown-cmark` | `=0.13.6` | Pure-Rust Markdown → HTML / TXT | MIT |
| `base64` | `=0.23.1` | Base64 encoding & decoding | MIT OR Apache-2.0 |
| `toml` / `serde` / `serde_json` | `=1.2.3` / `=1.0.230` / `=1.0.157` | Data serialization, JSON/JSONL/TOML conversion, config/history | MIT OR Apache-2.0 |
| `jiff` | `=0.2.46` | Local timestamp formatting | MIT OR Unlicense |
| `tempfile` | `=3.27.0` | Atomic temporary staging files | MIT OR Apache-2.0 |
| `thiserror` | `=2.0.27` | Structured error types | MIT OR Apache-2.0 |
| `windows-sys` | `=0.61.2` | Single-instance named-pipe IPC | MIT OR Apache-2.0 |

*(Full transitive license inventory can be generated with `cargo-about` in Phase 6.)*
