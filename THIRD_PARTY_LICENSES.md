# Third-Party Licenses

Anyvert itself is dual-licensed under `MIT OR Apache-2.0`.

## Direct Workspace Dependencies (Phase 0–1)

| Crate | Version | Purpose | License |
| :--- | :--- | :--- | :--- |
| `gpui` / `gpui_platform` | `=0.3.0` | GPU-accelerated native desktop UI | Apache-2.0 |
| `image` | `=0.25.10` | Pure-Rust raster image decoding & encoding (`png`, `jpeg`, `webp`) | MIT OR Apache-2.0 |
| `jiff` | `=0.2.46` | Local timestamp formatting | MIT OR Unlicense |
| `serde` / `serde_json` | `=1.0.230` / `=1.0.157` | Serialization & config | MIT OR Apache-2.0 |
| `tempfile` | `=3.27.0` | Atomic temporary staging files | MIT OR Apache-2.0 |
| `thiserror` | `=2.0.27` | Structured error types | MIT OR Apache-2.0 |

*(Note: Full transitive license inventory can be generated with `cargo-about` in Phase 6.)*

## Deferred External Tools (Not Bundled)

Future phases may optionally invoke user-installed unmodified CLI tools as isolated subprocesses:
- **FFmpeg / FFprobe** — LGPL-2.1+ or GPL-2.0+ (depending on build configuration)
- **7-Zip** — LGPL-2.1+ / BSD + unRAR restriction (extract-only for RAR)
- **Pandoc** — GPL-2.0+
- **LibreOffice** — MPL-2.0
