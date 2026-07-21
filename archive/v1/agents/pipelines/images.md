# Image pipeline

The current pipeline converts enabled still-image formats to lossy WebP.

## Processing flow

1. Validate that every source is a regular file and quality is 1-100.
2. Bridge from the async command with `tokio::task::spawn_blocking`.
3. Distribute inputs across Rayon's global pool.
4. Read one compressed input into memory and decode it with the enabled `image` crate codecs.
5. Normalize pixels to RGBA8.
6. Configure libwebp for lossy output, requested quality (default 80), method 4, and internal threading.
7. Encode into a libwebp-owned memory buffer and write it once to the final `.webp` path.
8. Remove the partial output if creation or writing fails.

## Resource and format boundaries

Peak memory per active image is approximately compressed input plus `width * height * 4` decoded bytes plus encoded output. Rayon task count is not a memory budget; very large images will eventually need a decoded-pixel budget or semaphore.

Animated images currently become one still frame. EXIF, XMP, and ICC metadata are not preserved. Orientation normalization and metadata preservation must be separate, tested features rather than implicit behavior changes.

Do not place CPU-bound decode or encoding work directly on Tokio workers, and benchmark oversubscription before increasing concurrency beyond Rayon/libwebp defaults.

Relevant implementation: `convert_images` and `convert_one_image` in `src-tauri/src/main.rs`.
