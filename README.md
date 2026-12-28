# Anyvert

**Anyvert** is an open-source, local-first, lightweight universal file conversion and transformation utility for Windows 11, written in Rust with a native GPU-accelerated interface (GPUI `0.3.0`).

> **Status:** Early active development — Phase 0 validation & Phase 1 foundation.

## Principles

- **Local-first:** Zero cloud dependencies, zero telemetry, zero external AI services.
- **Non-destructive by default:** Never overwrites original files unless explicitly requested.
- **Atomic commits:** Writes outputs to temporary files in the destination directory and renames atomically after success.
- **Capability-based:** The UI derives available actions dynamically from registered engines and detected formats.
- **Lean footprint:** Core pure-Rust engines compile directly into Anyvert; heavy external engines (`FFmpeg`, `7-Zip`, `Pandoc`, `LibreOffice`) remain optional, unbundled, and deferred to Phase 4.

## Requirements (Current Stage)

- Windows 11 x64
- Rust stable MSVC toolchain (`x86_64-pc-windows-msvc`)
- Visual Studio 2022 Build Tools (MSVC C++ x64 + Windows 11 SDK)
- Git

## Building & Running

Initialize the process-local developer shell (does not modify global `PATH`):

```powershell
. .\scripts\dev-shell.ps1
```

Run the read-only environment audit:

```powershell
.\scripts\check-env.ps1
```

Build, test, lint, and run (once Phase 1 crates are scaffolded):

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets
cargo fmt --check
cargo run -p anyvert-cli -- --help
cargo run -p anyvert-ui
```

To reclaim disk space from build artifacts:

```powershell
.\scripts\clean-target.ps1 -IncrementalOnly
.\scripts\clean-target.ps1
```

## License

Dual-licensed under `MIT OR Apache-2.0`. See [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for dependency notices.
