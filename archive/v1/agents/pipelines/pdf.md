# PDF pipeline

The PDF foundation uses `lopdf` in a blocking worker. It edits object structure; it does not render or recompress page contents.

## Processing flow

1. Validate regular `.pdf` inputs, operation arity, output directory, and page parameters.
2. Load original seekable paths and reject encrypted documents.
3. Materialize inherited page resources and page boxes before rebuilding page trees.
4. Reorder by validating a complete one-based permutation and replacing the root page sequence.
5. Split by cloning the parsed source for each group, selecting its page subset, and removing navigation structures that could target omitted pages.
6. Merge by renumbering each input's object IDs, collecting pages into a new root page tree, and pruning unreachable source catalogs.
7. Write only final outputs beside the first source or into an explicitly selected output directory.
8. Remove partial output after a write failure and remove already-created split outputs after cancellation or a later split failure.

## Operation rules

- Reorder requires exactly one input and every page exactly once.
- Split requires exactly one input and a positive pages-per-output value.
- Merge requires at least two inputs and preserves input order.
- Encrypted/password-protected files are not supported.

## Compatibility boundary

The native implementation is a lean structural foundation, not a guaranteed high-fidelity engine for every PDF. Complex AcroForms, signatures, outlines, navigation, and unusual object graphs need a representative compatibility corpus.

If testing shows unacceptable structural loss, replace the worker with a bundled qpdf adapter while preserving the Tauri request and job contracts. PDF page thumbnails are a separate PDFium concern and are currently type tiles only.

Relevant implementation: `src-tauri/src/documents.rs`, `src-tauri/src/jobs.rs`, and the PDF workflow in `src/main.js`.
