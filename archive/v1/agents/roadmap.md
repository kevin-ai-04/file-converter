# Roadmap and known gaps

This file records architectural follow-ups, not commitments or completed behavior. Move facts into the appropriate current-state document when they are implemented.

## Document workflows

- Bundle PDFium and add bounded page thumbnails.
- Implement Office conversion only after isolated working-directory, output-collision, cancellation, and cleanup policies are designed and tested. LibreOffice detection alone does not enable the feature.
- Build a representative PDF compatibility corpus covering forms, signatures, outlines, navigation, inherited resources, and unusual object graphs; consider a qpdf adapter if `lopdf` fidelity is insufficient.
- Complete JPG/PNG document-conversion UX and backend wiring separately from media-to-WebP conversion.

## Shared jobs, progress, and cancellation

- Extend the job registry contract from PDF work to image and video batches.
- Emit throttled progress at roughly 5-10 updates per second. Never emit one event per byte copied.
- For video progress, prefer FFmpeg `-progress` key/value output over scraping human logs.
- Retain kill handles for FFmpeg and future Office child processes.
- Ensure cancellation during final PDF serialization removes incomplete output.
- On window close, terminate sidecars and clean partial destinations.
- Decide and document job-history retention; the current registry is process-local and unbounded until restart.

## Resource and compatibility work

- Add a decoded-pixel or memory budget for very large images.
- Benchmark Rayon thread counts against libwebp internal threading.
- Benchmark video concurrency and threads per process for HEVC and AV1 on representative hardware.
- Decide whether video remains strict pipe input or gains a safe original-path fallback.
- Treat fragmented MP4 as a separate, explicitly tested output pipeline.
- Add image orientation normalization and metadata preservation only with explicit policy and tests.

## Code organization

When media features make `src-tauri/src/main.rs` difficult to navigate, split commands and image/video pipelines into focused modules while keeping serialized IPC contracts stable during the refactor.
