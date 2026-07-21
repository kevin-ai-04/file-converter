# Agent guide

This folder is the persistent context and instruction set for agents working on File Converter. Start here in every new conversation, then open only the task-specific documents linked below.

## Project brief

File Converter is a local, Windows 10/11 x64 desktop application for PDF editing and media conversion. It uses a Tauri v2 shell, a vanilla HTML/CSS/JavaScript WebView2 frontend, and a Rust backend. PDF reorder, split, and merge run through `lopdf`; images are encoded to WebP with Rayon and libwebp; videos are streamed through a bundled FFmpeg sidecar to HEVC or AV1.

The product prioritizes a responsive native-feeling UI, local processing, bounded resource use, safe path handling, deterministic non-overwriting outputs, and cleanup of incomplete files. Office conversion and PDF page rendering are visible product directions, but are not complete features.

## How to use these docs

1. Read this file first.
2. Read [product.md](product.md) and [architecture.md](architecture.md) for broad feature or structural work.
3. Use the index below to load the smallest set of task-specific documents.
4. Inspect the relevant implementation before changing it. These docs explain intent and invariants; the code establishes the exact current behavior.
5. Update the affected document in the same change whenever a contract, invariant, dependency, layout, supported behavior, or roadmap status changes.

Before editing, check `git status` and preserve unrelated work already in the working tree.

## Documentation index

| Document | Read it when working on |
| --- | --- |
| [product.md](product.md) | Product scope, current capabilities, UX, terminology, or feature boundaries |
| [architecture.md](architecture.md) | Technology choices, repository layout, frontend/backend boundaries, concurrency, or module placement |
| [contracts.md](contracts.md) | Tauri commands, serialized request/response fields, job lifecycle, output naming, or error behavior |
| [pipelines/pdf.md](pipelines/pdf.md) | PDF metadata, reorder, split, merge, compatibility, or cancellation |
| [pipelines/images.md](pipelines/images.md) | Image decoding, WebP encoding, memory use, metadata, or batch parallelism |
| [pipelines/video.md](pipelines/video.md) | FFmpeg, codecs, streaming, scheduling, pipe compatibility, or sidecar packaging |
| [engineering-rules.md](engineering-rules.md) | Non-negotiable constraints, security, verification, performance, builds, or distribution |
| [roadmap.md](roadmap.md) | Known limitations, incomplete features, and planned architectural changes |

## Documentation maintenance rules

- Keep `agents/README.md` brief: project orientation, reading order, and index only.
- Put a fact in the narrowest relevant document and link to it instead of duplicating detail.
- Clearly label current behavior and future plans. Do not describe planned work as implemented.
- Prefer durable decisions and invariants over session history or temporary task notes.
- When adding a new topic, create a focused file or subfolder and add it to this index.
- If code and docs disagree, verify the intended behavior, fix the stale side, and mention the discrepancy in the handoff.
