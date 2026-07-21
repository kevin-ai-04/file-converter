# Engineering rules

## Non-negotiable constraints

1. Support Windows 10/11 x64 only unless product scope explicitly changes. Use Tauri v2 and the installed WebView2 runtime.
2. Keep the shipped frontend vanilla HTML, CSS, and JavaScript. No Node.js process or frontend framework ships with the app.
3. Never run long work on the Tauri/UI thread.
4. Use Rayon for independent CPU-bound image jobs and Tokio for async file/process orchestration.
5. Do not create intermediate media files. Source reads and final writes are the only normal media I/O.
6. Never accumulate complete video payloads in RAM; use bounded pipe copies.
7. Convert IPC path strings immediately to path types and never build shell command strings from them.
8. Bundle and pin FFmpeg with `libx265` and `libsvtav1`; verify its checksum during acquisition and never download it silently at runtime.
9. Place outputs beside inputs unless explicitly directed elsewhere, and never silently overwrite existing files.
10. Remove incomplete output on failure. Cancellation-capable pipelines must terminate active work where possible and clean their partial files.

## Security and distribution

- Keep Tauri capabilities minimal. FFmpeg is launched only by trusted Rust code, not a frontend shell plugin.
- Require regular-file inputs, derive destinations with path APIs, and pass process arguments individually.
- Retain FFmpeg version, source URL, SHA-256, build configuration, and license notices. Distribution obligations depend on its linked codec libraries and LGPL/GPL configuration.
- Code-sign the application, sidecar, and installer for release distribution.
- Release builds use LTO, one codegen unit, stripped symbols, and `panic = abort`; revisit crash reporting before changing panic policy.

## Verification expectations

Run checks proportional to the change. For Rust changes, the baseline is:

```powershell
cargo fmt --manifest-path src-tauri\Cargo.toml -- --check
cargo test --manifest-path src-tauri\Cargo.toml
cargo check --manifest-path src-tauri\Cargo.toml
```

For frontend changes, run the app and exercise affected navigation, drop handling, validation, and status states. For packaging or integration changes, use `npm run build`. The local FFmpeg sidecar is required for Tauri packaging and video runtime tests.

Optimization claims require measurements on a representative corpus: small image batches, high-resolution alpha images, short H.264 clips, 4K/10-bit sources, long videos, and structurally varied PDFs where relevant. Record wall time, CPU utilization, peak working set, I/O bytes, output size, and a quality/correctness measure.

Correctness gates include no UI stalls, no orphaned child processes, no unintended intermediate files, deterministic collision-free naming, partial-output cleanup, and actionable errors.

## Documentation responsibility

Treat [README.md](README.md) as part of the implementation. When a change affects project knowledge, update the narrow relevant file and the index if needed. Do not append a changelog to these documents; Git already records history.
