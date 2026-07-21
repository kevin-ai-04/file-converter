# IPC and job contracts

All Rust request and response structs use Serde camelCase field names unless stated otherwise. Command errors cross IPC as strings. Keep frontend invocations and Rust types synchronized.

## Registered Tauri commands

| Command | Input | Success result | Execution model |
| --- | --- | --- | --- |
| `get_backend_capabilities` | none | engine capability object | synchronous, fast |
| `get_pdf_metadata` | `path` | `{ pageCount, encrypted }` | `spawn_blocking` |
| `start_pdf_edit` | `request` | job ID string | starts background job |
| `get_job` | `jobId` | job snapshot | async registry read |
| `cancel_job` | `jobId` | boolean | sets cancellation flag |
| `preview_file` | `path` | file preview | `spawn_blocking` |
| `convert_images` | `request` | conversion result array | blocking worker + Rayon |
| `convert_videos` | `request` | conversion result array | bounded Tokio tasks |

## Request and response shapes

`convert_images` request:

```text
{ inputPaths: string[], quality: 1..100 = 80, outputDirectory: string | null }
```

`convert_videos` request:

```text
{ inputPaths: string[], codec: "hevc" | "av1", crf: 1..63,
  preset: string, outputDirectory: string | null }
```

Media conversion result:

```text
{ inputPath: string, outputPath: string, bytesWritten: number }
```

`start_pdf_edit` request:

```text
{ operation: "reorder" | "split" | "merge", inputPaths: string[],
  pageOrder: number[] | null, splitEvery: number | null,
  outputDirectory: string | null }
```

`preview_file` result:

```text
{ kind: string, dataUrl: string | null, fileName: string,
  extension: string, sizeBytes: number }
```

Backend capabilities have `pdfEdit`, `pdfPreview`, `officeConversion`, and `imageDocumentConversion`. Each contains `{ available, engine, note }`.

## Job lifecycle

PDF edits currently use the process-local in-memory registry:

```text
queued -> running -> completed
                  -> failed
        -> cancelled
```

A snapshot contains `{ id, kind, state, progress, message, outputPaths, error }`. States serialize as lowercase. Progress is clamped to 0-100. The frontend polls every 200 ms. Restarting the application discards all job history.

Cancellation sets an atomic flag and immediately marks the snapshot cancelled. Workers must check the flag at safe points and remove outputs already created by a cancelled multi-output operation. Do not report a late worker result over a cancelled terminal state.

Media commands do not use the registry yet; they resolve only when their batches finish.

## Filesystem and error contract

- Inputs must be regular files. Explicit output directories must already be directories.
- Default outputs are placed beside the input; PDF merge uses the first input as the naming/location anchor.
- Never silently overwrite. Choose a numeric suffix when the preferred name exists.
- On conversion or write failure, remove the incomplete destination.
- Return path-specific, actionable errors without exposing unbounded child-process logs.

Pipeline-specific details live under [pipelines/](pipelines/).
