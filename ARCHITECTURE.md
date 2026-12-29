# AnyVerto Architecture

## Layering & Workspace Crates

AnyVerto separates domain logic, detection, capability discovery, native engine execution, Windows IPC, CLI, and UI into seven focused crates:

```text
anyvert-core      Domain types, formats, operations, safe paths, atomic writes, errors
anyvert-detect    Magic-byte format detection, MIME mapping, extension mismatch checks
anyvert-registry  Capability-based engine registry & compatibility queries
anyvert-app       Orchestration, parallel worker pool, Smart Actions, 10 native engines,
                  PDF/archive/audio/image/3D/GIS/font utilities & deep inspectors,
                  SHA-256 dedup, sequential rename, local JSON store
anyvert-win       Per-user single-instance mutex + hardened DACL named-pipe IPC,
                  SHA-256-verified CLI install/PATH helpers & Reveal in Explorer
anyvert-cli       Headless CLI (anyverto-cli.exe) for scripting and verification
anyvert-ui        GPUI 0.3.0 multi-theme desktop interface (Home, Queue, Toolbox,
                  History, Settings, About, Ctrl+K Command Palette)
```

Future crate (introduced only when needed):
- `anyvert-store` — Optional SQLite backend (`rusqlite`) replacing/supplementing JSON storage under `%LOCALAPPDATA%\Anyvert\`.

## Key Architectural Decisions

1. **100% self-contained native engines:** Rather than delegating to external applications (`FFmpeg`, `7-Zip`, `Pandoc`, `LibreOffice`), AnyVerto embeds pure-Rust / statically compiled libraries directly inside the application binaries. Missing format families are built natively.
2. **Magic-byte detection first:** Imported files are inspected via content signatures before trusting file extensions; mismatches are surfaced explicitly with warning badges.
3. **Dynamic capability registry:** Every engine declares its supported input formats, output formats, operations, arity (`single`/`batch`/`merge`/`split`), dependencies, and known limitations. UI dropdowns and global batch selectors query this registry directly — zero hardcoded compatibility rules in UI code.
4. **Atomic safe output planning:** Output paths are collision-resolved before writing, never target the source file by default, handle Unicode/long paths and Windows reserved device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1–9`, `LPT1–9`), write to a unique temporary file on the destination volume, and atomically commit on success. Temporary files are automatically cleaned up on failure or cancellation.
5. **Archive extraction safety:** Both ZIP/TAR and `.7z` extraction validate every entry path against `safe_join_entry` to block Zip-Slip directory traversal attacks.
6. **Honest lossiness warnings:** Conversions such as alpha-channel images (`PNG → JPEG`) emit explicit warnings instead of silently discarding data.
7. **Deterministic Smart Actions:** Rule-based actions derive strictly from selected file formats and registered engines — no AI/LLM or cloud dependency.
8. **Disk-conscious dev profiles:** `[profile.dev]` uses `debug = "line-tables-only"` with dependency `debug = false` and `opt-level = 1`; `[profile.release]` uses `lto = "thin"`, `strip = "symbols"`, and `codegen-units = 1`.
