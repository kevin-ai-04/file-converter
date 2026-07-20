# File Converter Architecture

This document is the persistent engineering knowledge base for File Converter. Keep it current whenever a pipeline, dependency, IPC contract, or performance invariant changes.

## Product definition

File Converter is a Windows-only desktop application with one primary interaction: drop files, choose a compact set of codec controls, and convert them in a batch. The application should feel native, start quickly, remain responsive under full CPU load, and never create intermediate media files.

The first release supports:

- Images: formats decoded by the enabled image crate codecs to lossy WebP, quality 1 through 100, default 80.
- Video: formats FFmpeg can demux from a pipe to HEVC (libx265) or AV1 (libsvtav1) in a streamable Matroska container.

"Any" means any input supported by the bundled decoder build; it is not a claim that every historical or proprietary format is supported. Animated images are currently decoded as a single still frame.

## Non-negotiable constraints

1. Windows 10/11 x64 only. The desktop shell is Tauri v2 and the renderer is the installed WebView2 runtime.
2. The frontend is vanilla HTML, CSS, and JavaScript. No Node.js process or frontend framework ships with the application.
3. Long-running work never executes on the Tauri/UI thread.
4. Independent image jobs use Rayon. Async file/process orchestration uses Tokio.
5. No intermediate media is written to disk. Source reads and final destination writes are unavoidable and are the only normal media I/O.
6. Large video payloads are never accumulated in RAM. Tokio copies bounded chunks through child-process stdin/stdout pipes.
7. Paths cross the Tauri IPC boundary as strings, are converted immediately to PathBuf, and are passed to child processes as individual arguments, not shell command strings.
8. The FFmpeg executable is bundled, version-pinned, checksum-verified during acquisition, and built with libx265 and libsvtav1 support. It is never downloaded silently at runtime.
9. Output files are placed beside their inputs unless an explicit output directory is supplied. Existing outputs are not silently overwritten; a numeric suffix is chosen.
10. A failed conversion removes its incomplete output. Cancellation must terminate the child process and remove its incomplete output when cancellation is added.

## Technology stack

| Layer | Choice | Responsibility |
| --- | --- | --- |
| Desktop shell | Tauri v2 | Window lifecycle, secure IPC, bundling, native drag/drop |
| Renderer | WebView2 | Minimal HTML/CSS/JS interface |
| Async runtime | Tokio | Non-blocking file pipes, process management, bounded video scheduling |
| Data parallelism | Rayon | CPU-wide image batch processing |
| Image decode | image | Decode enabled still-image formats from memory |
| WebP encode | webp / libwebp | Lossy WebP encoding with quality control |
| Video engine | Bundled FFmpeg sidecar | Demux, decode, filter, encode, and mux HEVC/AV1 |
| Serialization | Serde | Typed request/result contracts over Tauri IPC |

Rust owns all filesystem and process access. The webview receives only the custom commands exposed in main.rs; it does not receive a general shell capability.

## Repository layout

~~~text
file-converter/
|-- ARCHITECTURE.md
|-- README.md
|-- package.json
|-- package-lock.json
|-- src/
|   |-- index.html
|   +-- main.js
+-- src-tauri/
    |-- Cargo.toml
    |-- Cargo.lock
    |-- build.rs
    |-- tauri.conf.json
    |-- app-icon.svg
    |-- icons/                  # generated Windows application icons
    |-- capabilities/
    |   +-- default.json
    |-- binaries/
    |   |-- README.md
    |   +-- ffmpeg-x86_64-pc-windows-msvc.exe  # supplied locally; gitignored
    +-- src/
        +-- main.rs
~~~

Keep pipeline code in main.rs only while the foundation is small. When it grows, split it into commands/, pipelines/image.rs, pipelines/video.rs, scheduler.rs, and error.rs without changing the IPC contracts.

## Runtime topology and resource policy

~~~text
WebView2 UI
    | typed Tauri invoke
    v
Tauri command (async, orchestration only)
    |-- Image batch -> spawn_blocking -> Rayon global pool -> libwebp
    +-- Video batch -> Tokio semaphore -> FFmpeg child processes
                                             ^ stdin: source bytes
                                             v stdout: encoded MKV bytes
~~~

Image work is CPU-bound. One Rayon task owns one input and performs read, decode, encode, and final write. Rayon work stealing distributes files over the logical CPUs. libwebp internal threading is enabled, which benefits a single large image; benchmark oversubscription before increasing batch concurrency beyond Rayon defaults.

Video work is both CPU- and pipe-I/O-bound. The scheduler uses at most logical_cores / 4 concurrent FFmpeg jobs (minimum one), divides the logical CPU count across those jobs, and passes that number using FFmpeg's -threads option. This keeps a batch parallel without launching an unbounded number of encoders. Real throughput must be benchmarked per codec and machine; AV1 in particular may prefer fewer simultaneous processes.

Do not wrap CPU-bound image work in plain tokio::spawn; that would occupy async runtime workers. Use spawn_blocking to bridge to Rayon.

## IPC contracts

The frontend invokes two commands:

- convert_images with request fields inputPaths, quality, and outputDirectory.
- convert_videos with request fields inputPaths, codec, crf, preset, and outputDirectory.

Both return an array of results containing the input path, output path, and output byte count. A command-level validation or orchestration failure rejects the invocation. Individual pipeline failures are currently fail-fast; a later batch result model should report per-file success/failure without discarding successful work.

All quality values are validated again in Rust. Frontend constraints are convenience, never a trust boundary.

## Image pipeline: any supported still image to WebP

1. Validate that every source is a regular file and quality is within 1 through 100.
2. Dispatch the batch through tokio::task::spawn_blocking into Rayon's global pool.
3. Read one compressed input into memory. This is the only full-file source buffer.
4. Decode from memory with image, normalize to RGBA8, and release the compressed input buffer when possible.
5. Configure libwebp for lossy output, the requested quality (default 80), method 4, and internal threading.
6. Encode to an in-memory libwebp-owned buffer.
7. Stream that buffer once to the final .webp destination. Do not create a temporary file.
8. If encoding or writing fails, remove any partial destination and return a path-specific error.

Peak memory per active image is approximately compressed input + decoded RGBA (width x height x 4) + encoded output. Very large images therefore need a future decoded-pixel budget or semaphore; Rayon task count alone is not a memory limit.

Metadata policy for the foundation is explicit: EXIF/XMP/ICC metadata is not preserved. Orientation normalization and metadata preservation should be added as separate, tested features.

## Video pipeline: any pipe-compatible input to HEVC/AV1

1. Validate source files and codec parameters.
2. Resolve the bundled ffmpeg.exe beside the Tauri executable. Tauri's externalBin configuration copies the target-triple-suffixed development binary there under the plain name.
3. Start a bounded number of Tokio tasks. Each starts one FFmpeg process without a shell.
4. Open the source asynchronously and copy it in bounded chunks to FFmpeg stdin (pipe:0).
5. FFmpeg demuxes and decodes, maps the first video stream and optional audio streams, encodes video, copies compatible audio, and writes Matroska to stdout (pipe:1).
6. Concurrently drain FFmpeg stdout to the final .mkv destination and stderr to a bounded diagnostic buffer. Draining all pipes concurrently is required to prevent child-process deadlock.
7. Wait for the input pump, output pump, and process. On a non-zero exit code, delete the incomplete output and surface the final diagnostic text.

Codec mappings:

| UI codec | FFmpeg encoder | Default CRF | Default preset | Output |
| --- | --- | ---: | --- | --- |
| HEVC | libx265 | 28 | medium | .hevc.mkv |
| AV1 | libsvtav1 | 32 | 6 | .av1.mkv |

The UI starts with HEVC, CRF 28, and medium. AV1 preset semantics differ from x265; production UI validation should expose codec-specific preset choices.

### Pipe compatibility boundary

stdin is non-seekable. Some containers/codecs require seeking during probing or decoding, and damaged files may exceed FFmpeg's probe window. Such inputs can fail even though FFmpeg could read them by pathname. The no-temporary-file invariant remains intact in either of these future policies:

- strict pipe mode: fail clearly and ask the user to remux externally; or
- path fallback: let FFmpeg read the original source path directly while still piping encoded output and never creating an intermediate file.

The foundation implements strict pipe mode. A fallback must be an explicit product decision and must never interpolate paths into a shell string.

Matroska is chosen because it is streamable to non-seekable stdout and supports HEVC, AV1, and common audio streams. MP4 output would require fragmented MP4 flags or a seekable final output and should be a separate pipeline option.

## Responsiveness, progress, and cancellation roadmap

The first command returns after a batch finishes. The next production increment should add a job registry keyed by UUID and emit throttled progress events (roughly 5-10 updates/second):

- image: queued, decoding, encoding, writing, complete;
- video: parse FFmpeg -progress pipe:2 key/value records rather than scraping human logs;
- cancellation: atomic flag for pending image jobs and a retained kill handle for each FFmpeg child;
- window close: kill all active sidecars and clean partial outputs.

Never emit progress per byte copied; event flooding can make WebView2 and IPC the bottleneck.

## Security and distribution

- Keep the capability file minimal (core:default). FFmpeg is launched only from trusted Rust code, not through a frontend shell plugin.
- Treat paths as untrusted input: require regular files, derive output names with Path APIs, and never invoke cmd.exe or PowerShell.
- Pin the FFmpeg distribution/version and retain its license notices. The legal obligations depend on whether the shipped build is LGPL or GPL and which codec libraries it links.
- Verify the FFmpeg SHA-256 in a repeatable setup script or CI job. Do not commit large third-party binaries unless repository policy explicitly permits it.
- Code-sign the application executable, sidecar, and installer for distribution.
- Release builds use LTO, one codegen unit, symbol stripping, and panic = abort after crash reporting is in place.

## Performance validation

Changes described as optimizations require measurements. Maintain a representative corpus: small JPEG/PNG batches, high-resolution alpha images, short H.264 clips, 4K/10-bit sources, and long videos. Record wall time, CPU utilization, peak working set, read/write bytes, output size, and quality metric where applicable. Compare:

- Rayon thread counts and libwebp internal threading;
- video concurrency and threads per FFmpeg process;
- HEVC/AV1 presets and CRF values;
- pipe buffer behavior on HDD, SATA SSD, and NVMe input sources.

Correctness gates include no UI stalls, no orphaned FFmpeg processes, no intermediate files, deterministic output naming, partial-output cleanup, and useful error messages.
