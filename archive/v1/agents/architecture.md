# System architecture

## Technology stack

| Layer | Choice | Responsibility |
| --- | --- | --- |
| Desktop shell | Tauri v2 | Window lifecycle, secure IPC, bundling, native drag/drop |
| Renderer | WebView2 | Minimal vanilla HTML/CSS/JavaScript interface |
| Async runtime | Tokio | Non-blocking file pipes, process management, bounded scheduling |
| Data parallelism | Rayon | CPU-wide image batch processing |
| Image decode | `image` | Decode enabled still-image formats from memory |
| WebP encode | `webp` / libwebp | Lossy WebP encoding with quality control |
| PDF structure | `lopdf` | Reorder, split, merge, metadata, and serialization |
| Video engine | Bundled FFmpeg | Demux, decode, filter, encode, and mux HEVC/AV1 |
| Serialization | Serde | Typed request/result contracts over Tauri IPC |

Rust owns all filesystem and process access. The WebView receives only the commands registered in `src-tauri/src/main.rs`; it has no general shell capability.

## Runtime topology

```text
WebView2 UI
    | typed Tauri invoke
    v
Tauri command (async orchestration)
    |-- image batch -> spawn_blocking -> Rayon -> libwebp
    |-- PDF job    -> registry -> spawn_blocking -> lopdf
    +-- video batch -> Tokio semaphore -> FFmpeg children
                                              ^ stdin: source chunks
                                              v stdout: encoded MKV chunks
```

CPU-bound parsing and encoding must not occupy Tokio async workers. Use `spawn_blocking` to bridge image/PDF work; use Tokio for asynchronous file and child-process I/O.

## Repository layout

```text
file-converter/
|-- agents/                     # canonical agent context and instructions
|   |-- README.md               # start here
|   |-- pipelines/
|   +-- ...
|-- README.md                   # user setup and usage
|-- package.json                # Tauri CLI scripts only
|-- src/
|   |-- index.html              # all application views
|   |-- main.js                 # navigation, state, IPC calls
|   +-- styles.css
+-- src-tauri/
    |-- Cargo.toml
    |-- build.rs
    |-- tauri.conf.json
    |-- capabilities/default.json
    |-- binaries/               # locally supplied, gitignored FFmpeg executable
    +-- src/
        |-- documents.rs        # PDF operations and backend capability reporting
        |-- jobs.rs             # shared in-memory asynchronous job registry
        +-- main.rs             # Tauri commands and media pipelines
```

The `learn/` directory contains standalone Rust learning projects and is not part of the application.

## Frontend/backend boundary

- Frontend state and navigation stay in `src/main.js`; filesystem access stays in Rust.
- IPC paths are strings only at the serialization boundary. Convert them immediately to `PathBuf`/`Path` in Rust.
- Validate every frontend-provided value again in Rust. HTML constraints are convenience, not a trust boundary.
- Pass child-process arguments individually. Never interpolate a path into a shell command.
- Gate incomplete engines through backend capability reporting rather than optimistic UI assumptions.

## Resource policy

- Rayon distributes independent image jobs across logical CPUs. Benchmark before adding another concurrency layer because libwebp can also use internal threads.
- PDF structural work runs in a blocking worker and reports through the shared job registry.
- Video concurrency is at most `logical_cores / 4` jobs (minimum one and capped by input count); logical cores are divided among active FFmpeg jobs.
- Large videos must remain bounded streams. Never accumulate complete video input or output in RAM.

Media code may remain in `main.rs` while compact. When the next media features land, split it into `commands/`, `pipelines/image.rs`, and `pipelines/video.rs` without changing IPC contracts during the move.
