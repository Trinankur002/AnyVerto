# Anyvert Architecture

## Layering & Workspace Crates

Anyvert separates domain logic, detection, capability discovery, execution, CLI, and UI into focused crates:

```text
anyvert-core      Domain types, formats, operations, safe paths, atomic writes, errors
anyvert-detect    Magic-byte format detection, MIME mapping, extension mismatch checks
anyvert-registry  Capability-based engine registry & compatibility queries
anyvert-app       Orchestration, batch planning, deterministic Smart Actions, image engine wiring
anyvert-cli       Headless CLI for scripting, verification, and CI
anyvert-ui        GPUI 0.3.0 native desktop interface (no hardcoded compatibility rules)
```

Future crates (introduced only when required):

- `anyvert-store` — SQLite persistence for settings, presets, history, and rename undo logs (Phase 5).
- `anyvert-win` — Windows 11 `IExplorerCommand` COM DLL, Sparse Package manifest, and single-instance named-pipe IPC (Phase 3).

## Key Architectural Decisions

1. **Magic-byte detection first:** Imported files are inspected via content signatures before trusting extensions; mismatches are surfaced explicitly.
2. **Dynamic capability registry:** Every engine declares its supported input formats, output formats, operations, arity (single/batch/merge/split), dependencies, and known limitations. UI dropdowns and global selectors query this registry directly.
3. **Atomic safe output planning:** Output paths are collision-resolved before writing, never target the original file by default, handle Unicode/long paths and Windows reserved device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1–9`, `LPT1–9`), write to a unique temporary file in the destination volume, and atomically rename on success. Temporary files are cleaned up on failure or cancellation.
4. **Honest lossiness warnings:** Conversions such as alpha-channel images (`PNG → JPEG`) emit explicit warnings instead of silently discarding data.
5. **Process-isolated external engines (Phase 4+):** GPL/MPL/unRAR-restricted tools (`FFmpeg`, `Pandoc`, `LibreOffice`, `7-Zip`) will run as unmodified external subprocesses — never statically linked.
6. **Disk-conscious dev profiles:** `[profile.dev]` uses `debug = "line-tables-only"` with third-party dependency `debug = false` and `opt-level = 1` to keep debug builds practical on ~67 GB free disk while keeping stack traces and runtime responsiveness usable.
