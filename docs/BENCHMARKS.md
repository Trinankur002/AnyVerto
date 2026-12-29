# AnyVerto — Release Benchmarks (`v0.8.0`)

Measured against stripped release binaries built on Windows 11 x64 (`[profile.release] opt-level = 3, lto = "thin", codegen-units = 1, strip = "symbols"`).

## Binary Sizes & Startup

| Metric | Measurement | Notes |
| :--- | :--- | :--- |
| `anyvert-ui.exe` size | **36.42 MiB** (`38,193,664` bytes) | Self-contained GPUI desktop app |
| `anyvert-cli.exe` size | **22.93 MiB** (`24,041,472` bytes) | Self-contained headless CLI |
| UI cold launch (to HWND) | **360.4 ms** | Measured via `Start-Process` polling `MainWindowHandle` |
| UI idle memory (after 2s) | **89.98 MiB** (`WorkingSet64`) | `0.734 s` total process CPU time |
| CLI cold launch (`engines`) | **314.9 ms** | Cold `anyvert-cli engines` invocation |

## Workload Benchmarks

| Workload | Input Size | Elapsed Time | Throughput / Notes |
| :--- | :--- | :--- | :--- |
| **100-Image Batch** (`512x512 PNG -> WebP`) | 100 files | **410.7 ms** | ~243 images/s across Rayon workers |
| **Streaming Tabular** (`CSV -> TSV`, 1.45M rows) | **112.33 MiB** | **1,326.8 ms** | ~84.7 MiB/s; O(row) `BufReader`/`BufWriter` streaming |
| **Archive Create** (`payload_500mb.bin -> ZIP`) | **500.00 MiB** | **4,765.5 ms** | ~104.9 MiB/s (~2:1 mixed random/zero dataset) |
| **Guarded Archive Extract** (`ZIP -> folder`) | **500.00 MiB** | **529.3 ms** | ~944.6 MiB/s with `ExtractionGuard` + Zip-Slip checks |
| **Lossless Audio** (`44.1 kHz Stereo WAV -> FLAC`) | **100.00 MiB** | **857.4 ms** | ~116.6 MiB/s via native `flacenc` |

## Reliability & Resource Notes

- **Bounded DOM/In-Memory Reads**: Non-streaming DOM/binary formats enforce `DEFAULT_MAX_MEMORY_FILE_BYTES` (`512 MiB`) via `read_file_bounded` / `read_to_string_bounded` rather than risking OOM panics.
- **Cooperative Cancellation**: `PureArchiveEngine`, `NativeAudioEngine`, `RasterImageEngine`, and streaming `DataMarkupEngine` paths check `&AtomicBool` inside extraction, frame, packet, and record loops. (`oxipng` `10.2.1` itself has no mid-deflate abort hook, so PNG optimization checks cancellation before and after each stage.)
- **Zero Telemetry Diagnostics**: Rotating log files (`2 MiB` × 3 backups) + panic hooks write strictly locally under `%LOCALAPPDATA%\Anyvert\logs\anyvert.log`.
