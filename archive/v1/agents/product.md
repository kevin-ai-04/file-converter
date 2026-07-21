# Product context

## Product definition

File Converter is a Windows-only desktop application with a simple primary interaction: choose a workflow, add files, select a compact set of controls, and process them locally in a batch. It should start quickly, remain responsive under full CPU load, and avoid intermediate media files.

"Any supported format" always means an input supported by the decoder or bundled engine in this repository. It is not a promise to support every historical, damaged, or proprietary format.

## Current user-facing capabilities

- **PDF editing:** reorder all pages, split a PDF into fixed-size page groups, or merge multiple PDFs.
- **Images:** decode enabled still-image formats and encode lossy WebP at quality 1-100 (default 80).
- **Video:** use bundled FFmpeg support to encode the first video stream to HEVC (`libx265`) or AV1 (`libsvtav1`) in Matroska while copying compatible audio streams.
- **Previews:** bounded image thumbnails for supported images; lightweight type tiles and metadata for PDF, Office, video, and unknown files.
- **Appearance:** light and dark themes persisted in WebView local storage.

## Interface model

The app uses view-based navigation inside one WebView document; it has no frontend router.

- Home branches into **Docs** and **Media**.
- Docs branches into **Edit PDF** and **Convert documents**.
- Edit PDF contains Reorder pages, Split, and Merge.
- Convert documents presents DOC, DOCX, PDF, JPG, and PNG choices, but conversion remains disabled until its backend policies are complete.
- Media contains the working image and video pipelines.
- Settings is globally reachable.

Workflow pages use one flat surface hierarchy: heading, controls, drop zone, preview queue, and primary action. Avoid nested cards and avoid loading entire files into the WebView for preview.

## Current boundaries

- Windows 10/11 x64 is the only target.
- Animated images are decoded as a single still frame.
- Image metadata (EXIF, XMP, ICC) is not preserved.
- Encrypted PDFs are rejected.
- PDF page thumbnails require PDFium and are not implemented.
- Office conversion requires more than detecting LibreOffice and is disabled.
- Video input is strict pipe mode; formats that require seekable input may fail.

See [roadmap.md](roadmap.md) before expanding one of these boundaries.
