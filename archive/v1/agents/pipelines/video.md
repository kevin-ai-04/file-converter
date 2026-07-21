# Video pipeline

The video pipeline streams source bytes through a bundled FFmpeg process and streams encoded Matroska bytes directly to the final destination.

## Codec defaults

| UI codec | FFmpeg encoder | Default CRF | Default preset | Output suffix |
| --- | --- | ---: | --- | --- |
| HEVC | `libx265` | 28 | `medium` | `.hevc.mkv` |
| AV1 | `libsvtav1` | 32 | `6` | `.av1.mkv` |

AV1 and x265 presets have different semantics. Keep validation codec-specific.

## Processing flow

1. Validate regular source files, codec, CRF, preset, and output directory.
2. Resolve `ffmpeg.exe` beside the Tauri executable. Tauri's `externalBin` configuration packages the target-triple-suffixed development binary under the plain runtime name.
3. Bound simultaneous jobs with a Tokio semaphore.
4. Launch FFmpeg directly without a shell and pass every argument separately.
5. Copy the source asynchronously in bounded chunks to `pipe:0`.
6. FFmpeg maps the first video stream plus optional audio, encodes video, copies compatible audio, and muxes Matroska to `pipe:1`.
7. Drain stdin, stdout, and stderr concurrently to prevent child-process deadlock. Keep only a bounded diagnostic tail from stderr.
8. Wait for the pumps and process; remove the incomplete destination on any failure.

## Scheduling and compatibility

The scheduler starts at most `logical_cores / 4` jobs (minimum one, capped by input count), divides logical CPUs across those jobs, and passes the result with FFmpeg's `-threads`. Benchmark real throughput per codec and machine; AV1 may favor fewer simultaneous processes.

Input stdin is non-seekable. Containers that require seeking during probing or decoding can fail even if FFmpeg could open the pathname. The current policy is strict pipe mode. A future path fallback may let FFmpeg read the original path while still streaming output, but it must be an explicit product decision and must never use a shell string.

Matroska is used because it is streamable to non-seekable stdout and supports HEVC, AV1, and common audio streams. MP4 needs fragmented-output flags or a seekable destination and belongs in a separate pipeline option.

Relevant implementation: `convert_videos` and `convert_one_video` in `src-tauri/src/main.rs`; acquisition rules are in `src-tauri/binaries/README.md`.
