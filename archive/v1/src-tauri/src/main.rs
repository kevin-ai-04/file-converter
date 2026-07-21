#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod documents;
mod jobs;

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
};

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use tauri::State;
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWriteExt},
    process::Command,
    sync::Semaphore,
    task::JoinSet,
};
use webp::{Encoder, WebPConfig};

const DEFAULT_IMAGE_QUALITY: u8 = 80;
const MAX_FFMPEG_ERROR_BYTES: usize = 64 * 1024;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ImageBatchRequest {
    input_paths: Vec<String>,
    #[serde(default = "default_image_quality")]
    quality: u8,
    output_directory: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum VideoCodec {
    Hevc,
    Av1,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VideoBatchRequest {
    input_paths: Vec<String>,
    codec: VideoCodec,
    crf: u8,
    preset: String,
    output_directory: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ConversionResult {
    input_path: String,
    output_path: String,
    bytes_written: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FilePreview {
    kind: String,
    data_url: Option<String>,
    file_name: String,
    extension: String,
    size_bytes: u64,
}

#[tauri::command]
fn get_backend_capabilities() -> documents::BackendCapabilities {
    documents::capabilities()
}

#[tauri::command]
async fn get_pdf_metadata(path: String) -> Result<documents::PdfMetadata, String> {
    tokio::task::spawn_blocking(move || documents::pdf_metadata(Path::new(&path)))
        .await
        .map_err(|error| format!("PDF metadata worker failed: {error}"))?
}

#[tauri::command]
async fn start_pdf_edit(
    request: documents::PdfEditRequest,
    registry: State<'_, jobs::JobRegistry>,
) -> Result<String, String> {
    let registry = registry.inner().clone();
    let (job_id, cancelled) = registry.create("pdf-edit").await;
    let worker_id = job_id.clone();
    tokio::spawn(async move {
        registry
            .update(&worker_id, jobs::JobState::Running, 5, "Reading PDF files")
            .await;
        let worker_cancelled = Arc::clone(&cancelled);
        let result = tokio::task::spawn_blocking(move || {
            documents::run_pdf_edit(request, worker_cancelled.as_ref())
        })
        .await;

        match result {
            Ok(Ok(outputs)) if !jobs::is_cancelled(cancelled.as_ref()) => {
                registry
                    .complete(
                        &worker_id,
                        outputs
                            .into_iter()
                            .map(|path| path.to_string_lossy().into_owned())
                            .collect(),
                    )
                    .await;
            }
            Ok(Ok(_)) => {}
            Ok(Err(error)) if !jobs::is_cancelled(cancelled.as_ref()) => {
                registry.fail(&worker_id, error).await;
            }
            Ok(Err(_)) => {}
            Err(error) if !jobs::is_cancelled(cancelled.as_ref()) => {
                registry
                    .fail(&worker_id, format!("PDF worker failed: {error}"))
                    .await;
            }
            Err(_) => {}
        }
    });
    Ok(job_id)
}

#[tauri::command]
async fn get_job(
    job_id: String,
    registry: State<'_, jobs::JobRegistry>,
) -> Result<jobs::JobSnapshot, String> {
    registry
        .get(&job_id)
        .await
        .ok_or_else(|| format!("Unknown job: {job_id}"))
}

#[tauri::command]
async fn cancel_job(
    job_id: String,
    registry: State<'_, jobs::JobRegistry>,
) -> Result<bool, String> {
    Ok(registry.cancel(&job_id).await)
}

#[tauri::command]
async fn preview_file(path: String) -> Result<FilePreview, String> {
    tokio::task::spawn_blocking(move || create_file_preview(PathBuf::from(path)))
        .await
        .map_err(|error| format!("Preview worker failed: {error}"))?
}

fn default_image_quality() -> u8 {
    DEFAULT_IMAGE_QUALITY
}

#[tauri::command]
async fn convert_images(request: ImageBatchRequest) -> Result<Vec<ConversionResult>, String> {
    if request.input_paths.is_empty() {
        return Err("Drop at least one image before converting.".into());
    }
    if !(1..=100).contains(&request.quality) {
        return Err("WebP quality must be between 1 and 100.".into());
    }

    let inputs = validate_inputs(request.input_paths)?;
    let output_directory = validate_output_directory(request.output_directory)?;
    let quality = request.quality;

    tokio::task::spawn_blocking(move || {
        inputs
            .par_iter()
            .map(|input| convert_one_image(input, output_directory.as_deref(), quality))
            .collect::<Result<Vec<_>, _>>()
    })
    .await
    .map_err(|error| format!("Image worker failed: {error}"))?
}

#[tauri::command]
async fn convert_videos(request: VideoBatchRequest) -> Result<Vec<ConversionResult>, String> {
    if request.input_paths.is_empty() {
        return Err("Drop at least one video before converting.".into());
    }
    if !(1..=63).contains(&request.crf) {
        return Err("Video CRF must be between 1 and 63.".into());
    }
    validate_preset(request.codec, &request.preset)?;

    let inputs = validate_inputs(request.input_paths)?;
    let output_directory = validate_output_directory(request.output_directory)?;
    let ffmpeg = resolve_ffmpeg_sidecar()?;
    if !ffmpeg.is_file() {
        return Err(format!(
            "FFmpeg sidecar was not found at {}. See src-tauri/binaries/README.md.",
            ffmpeg.display()
        ));
    }

    let logical_cores = std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1);
    let concurrent_jobs = inputs.len().min((logical_cores / 4).max(1));
    let threads_per_job = (logical_cores / concurrent_jobs).max(1);
    let semaphore = Arc::new(Semaphore::new(concurrent_jobs));
    let mut jobs = JoinSet::new();

    for input in inputs {
        let permit_pool = Arc::clone(&semaphore);
        let ffmpeg = ffmpeg.clone();
        let output_directory = output_directory.clone();
        let preset = request.preset.clone();
        let codec = request.codec;
        let crf = request.crf;

        jobs.spawn(async move {
            let _permit = permit_pool
                .acquire_owned()
                .await
                .map_err(|_| "Video scheduler stopped unexpectedly.".to_string())?;
            convert_one_video(
                &ffmpeg,
                &input,
                output_directory.as_deref(),
                codec,
                crf,
                &preset,
                threads_per_job,
            )
            .await
        });
    }

    let mut results = Vec::new();
    let mut errors = Vec::new();
    while let Some(result) = jobs.join_next().await {
        match result {
            Ok(Ok(conversion)) => results.push(conversion),
            Ok(Err(error)) => errors.push(error),
            Err(error) => errors.push(format!("Video worker failed: {error}")),
        }
    }
    if !errors.is_empty() {
        return Err(format!(
            "{} video conversion(s) failed:\n{}",
            errors.len(),
            errors.join("\n")
        ));
    }

    results.sort_by(|a, b| a.input_path.cmp(&b.input_path));
    Ok(results)
}

fn validate_inputs(input_paths: Vec<String>) -> Result<Vec<PathBuf>, String> {
    input_paths
        .into_iter()
        .map(|raw| {
            let path = PathBuf::from(raw);
            if !path.is_file() {
                return Err(format!("Input is not a regular file: {}", path.display()));
            }
            Ok(path)
        })
        .collect()
}

fn create_file_preview(path: PathBuf) -> Result<FilePreview, String> {
    if !path.is_file() {
        return Err(format!(
            "Preview input is not a regular file: {}",
            path.display()
        ));
    }

    let metadata = fs::metadata(&path)
        .map_err(|error| format!("Could not inspect {}: {error}", path.display()))?;
    let file_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("file")
        .to_string();
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let kind = match extension.as_str() {
        "jpg" | "jpeg" | "png" | "webp" | "gif" | "bmp" | "tif" | "tiff" => "image",
        "pdf" => "pdf",
        "doc" | "docx" => "document",
        "mp4" | "mov" | "mkv" | "avi" | "webm" | "m4v" => "video",
        _ => "file",
    }
    .to_string();

    let data_url = if kind == "image" && metadata.len() <= 64 * 1024 * 1024 {
        let source = fs::read(&path)
            .map_err(|error| format!("Could not read {}: {error}", path.display()))?;
        let decoded = image::load_from_memory(&source)
            .map_err(|error| format!("Could not decode preview for {}: {error}", path.display()))?;
        let thumbnail = decoded.thumbnail(320, 180).to_rgba8();
        let (width, height) = thumbnail.dimensions();
        let encoded = Encoder::from_rgba(thumbnail.as_raw(), width, height).encode(72.0);
        Some(format!(
            "data:image/webp;base64,{}",
            BASE64.encode(&*encoded)
        ))
    } else {
        None
    };

    Ok(FilePreview {
        kind,
        data_url,
        file_name,
        extension,
        size_bytes: metadata.len(),
    })
}

fn validate_output_directory(raw: Option<String>) -> Result<Option<PathBuf>, String> {
    raw.filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
        .map(|path| {
            if !path.is_dir() {
                return Err(format!(
                    "Output directory does not exist: {}",
                    path.display()
                ));
            }
            Ok(path)
        })
        .transpose()
}

fn convert_one_image(
    input: &Path,
    output_directory: Option<&Path>,
    quality: u8,
) -> Result<ConversionResult, String> {
    let compressed_input =
        fs::read(input).map_err(|error| format!("Could not read {}: {error}", input.display()))?;
    let decoded = image::load_from_memory(&compressed_input)
        .map_err(|error| format!("Could not decode {}: {error}", input.display()))?;
    drop(compressed_input);

    let rgba = decoded.to_rgba8();
    let (width, height) = rgba.dimensions();
    let encoder = Encoder::from_rgba(rgba.as_raw(), width, height);
    let mut config = WebPConfig::new()
        .map_err(|_| "The linked libwebp rejected its default configuration.".to_string())?;
    config.lossless = 0;
    config.quality = f32::from(quality);
    config.method = 4;
    config.thread_level = 1;

    let encoded = encoder
        .encode_advanced(&config)
        .map_err(|error| format!("Could not encode {}: {error:?}", input.display()))?;
    let output = available_output_path(input, output_directory, "webp", None)?;

    let write_result = (|| -> Result<(), String> {
        let mut file = fs::File::create(&output)
            .map_err(|error| format!("Could not create {}: {error}", output.display()))?;
        file.write_all(&encoded)
            .map_err(|error| format!("Could not write {}: {error}", output.display()))?;
        file.flush()
            .map_err(|error| format!("Could not flush {}: {error}", output.display()))
    })();

    if let Err(error) = write_result {
        let _ = fs::remove_file(&output);
        return Err(error);
    }

    Ok(ConversionResult {
        input_path: input.to_string_lossy().into_owned(),
        output_path: output.to_string_lossy().into_owned(),
        bytes_written: encoded.len() as u64,
    })
}

async fn convert_one_video(
    ffmpeg: &Path,
    input: &Path,
    output_directory: Option<&Path>,
    codec: VideoCodec,
    crf: u8,
    preset: &str,
    threads: usize,
) -> Result<ConversionResult, String> {
    let (encoder, suffix) = match codec {
        VideoCodec::Hevc => ("libx265", "hevc"),
        VideoCodec::Av1 => ("libsvtav1", "av1"),
    };
    let output = available_output_path(input, output_directory, "mkv", Some(suffix))?;
    let crf_arg = crf.to_string();
    let threads_arg = threads.to_string();

    let mut child = Command::new(ffmpeg)
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-nostdin",
            "-i",
            "pipe:0",
            "-map",
            "0:v:0",
            "-map",
            "0:a?",
            "-c:v",
            encoder,
            "-crf",
            &crf_arg,
            "-preset",
            preset,
            "-threads",
            &threads_arg,
            "-c:a",
            "copy",
            "-f",
            "matroska",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| format!("Could not start {}: {error}", ffmpeg.display()))?;

    let mut source = tokio::fs::File::open(input)
        .await
        .map_err(|error| format!("Could not open {}: {error}", input.display()))?;
    let mut child_stdin = child
        .stdin
        .take()
        .ok_or_else(|| "FFmpeg stdin pipe was unavailable.".to_string())?;
    let mut child_stdout = child
        .stdout
        .take()
        .ok_or_else(|| "FFmpeg stdout pipe was unavailable.".to_string())?;
    let child_stderr = child
        .stderr
        .take()
        .ok_or_else(|| "FFmpeg stderr pipe was unavailable.".to_string())?;
    let mut destination = match tokio::fs::File::create(&output).await {
        Ok(file) => file,
        Err(error) => {
            let _ = child.kill().await;
            return Err(format!("Could not create {}: {error}", output.display()));
        }
    };

    let input_pump = tokio::spawn(async move {
        let copied = tokio::io::copy(&mut source, &mut child_stdin).await;
        let _ = child_stdin.shutdown().await;
        copied
    });
    let output_pump = tokio::spawn(async move {
        let copied = tokio::io::copy(&mut child_stdout, &mut destination).await?;
        destination.flush().await?;
        Ok::<u64, std::io::Error>(copied)
    });
    let error_pump = tokio::spawn(read_bounded_tail(child_stderr, MAX_FFMPEG_ERROR_BYTES));

    let status = child.wait().await;
    let input_result = input_pump.await;
    let output_result = output_pump.await;
    let diagnostic = error_pump
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or_default();

    let conversion_result = (|| -> Result<u64, String> {
        status
            .map_err(|error| format!("Could not wait for FFmpeg: {error}"))?
            .success()
            .then_some(())
            .ok_or_else(|| {
                let message = String::from_utf8_lossy(&diagnostic);
                format!(
                    "FFmpeg could not convert {}: {}",
                    input.display(),
                    message.trim()
                )
            })?;
        input_result
            .map_err(|error| format!("Input pipe task failed: {error}"))?
            .map_err(|error| format!("Could not stream {}: {error}", input.display()))?;
        output_result
            .map_err(|error| format!("Output pipe task failed: {error}"))?
            .map_err(|error| format!("Could not write {}: {error}", output.display()))
    })();

    match conversion_result {
        Ok(bytes_written) => Ok(ConversionResult {
            input_path: input.to_string_lossy().into_owned(),
            output_path: output.to_string_lossy().into_owned(),
            bytes_written,
        }),
        Err(error) => {
            let _ = tokio::fs::remove_file(&output).await;
            Err(error)
        }
    }
}

async fn read_bounded_tail<R>(mut reader: R, capacity: usize) -> std::io::Result<Vec<u8>>
where
    R: AsyncRead + Unpin,
{
    let mut tail = Vec::with_capacity(capacity);
    let mut chunk = [0_u8; 8192];

    loop {
        let read = reader.read(&mut chunk).await?;
        if read == 0 {
            break;
        }
        if read >= capacity {
            tail.clear();
            tail.extend_from_slice(&chunk[read - capacity..read]);
            continue;
        }
        let overflow = tail.len().saturating_add(read).saturating_sub(capacity);
        if overflow > 0 {
            tail.drain(..overflow);
        }
        tail.extend_from_slice(&chunk[..read]);
    }

    Ok(tail)
}

fn available_output_path(
    input: &Path,
    output_directory: Option<&Path>,
    extension: &str,
    codec_suffix: Option<&str>,
) -> Result<PathBuf, String> {
    let directory = output_directory
        .map(Path::to_path_buf)
        .or_else(|| input.parent().map(Path::to_path_buf))
        .ok_or_else(|| {
            format!(
                "Could not determine output directory for {}",
                input.display()
            )
        })?;
    let stem = input
        .file_stem()
        .and_then(|value| value.to_str())
        .ok_or_else(|| format!("Input has no valid file name: {}", input.display()))?;
    let base = codec_suffix
        .map(|suffix| format!("{stem}.{suffix}"))
        .unwrap_or_else(|| stem.to_string());

    for index in 0..10_000_u32 {
        let name = if index == 0 {
            format!("{base}.{extension}")
        } else {
            format!("{base}-{index}.{extension}")
        };
        let candidate = directory.join(name);
        if candidate != input && !candidate.exists() {
            return Ok(candidate);
        }
    }

    Err(format!(
        "Could not allocate a unique output name for {}",
        input.display()
    ))
}

fn validate_preset(codec: VideoCodec, preset: &str) -> Result<(), String> {
    let valid = match codec {
        VideoCodec::Hevc => [
            "ultrafast",
            "superfast",
            "veryfast",
            "faster",
            "fast",
            "medium",
            "slow",
            "slower",
            "veryslow",
        ]
        .contains(&preset),
        VideoCodec::Av1 => preset.parse::<u8>().is_ok_and(|value| value <= 13),
    };
    valid
        .then_some(())
        .ok_or_else(|| format!("Unsupported preset '{preset}' for {codec:?}."))
}

fn resolve_ffmpeg_sidecar() -> Result<PathBuf, String> {
    let current_exe = std::env::current_exe()
        .map_err(|error| format!("Could not locate the application executable: {error}"))?;
    Ok(current_exe.with_file_name("ffmpeg.exe"))
}

fn main() {
    tauri::Builder::default()
        .manage(jobs::JobRegistry::default())
        .invoke_handler(tauri::generate_handler![
            get_backend_capabilities,
            get_pdf_metadata,
            start_pdf_edit,
            get_job,
            cancel_job,
            preview_file,
            convert_images,
            convert_videos
        ])
        .run(tauri::generate_context!())
        .expect("error while running File Converter");
}
