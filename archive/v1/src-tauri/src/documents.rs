use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

use lopdf::{Document, Object, ObjectId, dictionary};
use serde::{Deserialize, Serialize};

use crate::jobs::is_cancelled;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineCapability {
    pub available: bool,
    pub engine: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackendCapabilities {
    pub pdf_edit: EngineCapability,
    pub pdf_preview: EngineCapability,
    pub office_conversion: EngineCapability,
    pub image_document_conversion: EngineCapability,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfMetadata {
    pub page_count: usize,
    pub encrypted: bool,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PdfOperation {
    Reorder,
    Split,
    Merge,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfEditRequest {
    pub operation: PdfOperation,
    pub input_paths: Vec<String>,
    pub page_order: Option<Vec<u32>>,
    pub split_every: Option<u32>,
    pub output_directory: Option<String>,
}

pub fn capabilities() -> BackendCapabilities {
    let office_path = resolve_libreoffice();
    BackendCapabilities {
        pdf_edit: EngineCapability {
            available: true,
            engine: "lopdf".into(),
            note: "Reorder, split, and merge are available locally.".into(),
        },
        pdf_preview: EngineCapability {
            available: false,
            engine: "PDFium".into(),
            note: "Page thumbnails require a bundled pdfium.dll.".into(),
        },
        office_conversion: EngineCapability {
            available: office_path.is_some(),
            engine: "LibreOffice".into(),
            note: office_path
                .map(|path| format!("Detected at {}.", path.display()))
                .unwrap_or_else(|| {
                    "LibreOffice was not detected. DOC and DOCX conversion is disabled.".into()
                }),
        },
        image_document_conversion: EngineCapability {
            available: true,
            engine: "image".into(),
            note: "JPG and PNG conversion is available locally.".into(),
        },
    }
}

pub fn pdf_metadata(path: &Path) -> Result<PdfMetadata, String> {
    require_pdf(path)?;
    let document = load_pdf(path)?;
    Ok(PdfMetadata {
        page_count: document.get_pages().len(),
        encrypted: document.is_encrypted(),
    })
}

pub fn run_pdf_edit(
    request: PdfEditRequest,
    cancelled: &AtomicBool,
) -> Result<Vec<PathBuf>, String> {
    if is_cancelled(cancelled) {
        return Err("Job cancelled.".into());
    }

    let inputs = validate_pdf_inputs(&request.input_paths)?;
    let output_directory = validate_output_directory(request.output_directory.as_deref())?;

    match request.operation {
        PdfOperation::Reorder => {
            if inputs.len() != 1 {
                return Err("Reorder requires exactly one PDF.".into());
            }
            let order = request
                .page_order
                .filter(|order| !order.is_empty())
                .ok_or_else(|| "Enter the complete page order, for example 3, 1, 2.".to_string())?;
            let mut document = load_pdf(&inputs[0])?;
            reject_encrypted(&document)?;
            let page_count = document.get_pages().len();
            validate_permutation(&order, page_count)?;
            select_pages(&mut document, &order, false)?;
            let output =
                available_pdf_output(&inputs[0], output_directory.as_deref(), "reordered")?;
            save_pdf(&mut document, &output)?;
            Ok(vec![output])
        }
        PdfOperation::Split => {
            if inputs.len() != 1 {
                return Err("Split requires exactly one PDF.".into());
            }
            let split_every = request
                .split_every
                .filter(|value| *value > 0)
                .ok_or_else(|| "Pages per output must be at least 1.".to_string())?
                as usize;
            let source = load_pdf(&inputs[0])?;
            reject_encrypted(&source)?;
            let page_count = source.get_pages().len();
            if page_count == 0 {
                return Err("The PDF contains no pages.".into());
            }
            let mut outputs = Vec::new();
            for (chunk_index, start) in (1..=page_count).step_by(split_every).enumerate() {
                if is_cancelled(cancelled) {
                    remove_outputs(&outputs);
                    return Err("Job cancelled.".into());
                }
                let end = (start + split_every - 1).min(page_count);
                let pages = (start..=end).map(|page| page as u32).collect::<Vec<_>>();
                let mut part = source.clone();
                select_pages(&mut part, &pages, true)?;
                let suffix = format!("pages-{start}-{end}");
                let output =
                    available_pdf_output(&inputs[0], output_directory.as_deref(), &suffix)?;
                if let Err(error) = save_pdf(&mut part, &output) {
                    remove_outputs(&outputs);
                    return Err(error);
                }
                outputs.push(output);
                if chunk_index > 10_000 {
                    remove_outputs(&outputs);
                    return Err("The split produced too many outputs.".into());
                }
            }
            Ok(outputs)
        }
        PdfOperation::Merge => {
            if inputs.len() < 2 {
                return Err("Merge requires at least two PDFs.".into());
            }
            let mut output = merge_pdfs(&inputs, cancelled)?;
            let output_path =
                available_pdf_output(&inputs[0], output_directory.as_deref(), "merged")?;
            save_pdf(&mut output, &output_path)?;
            Ok(vec![output_path])
        }
    }
}

fn load_pdf(path: &Path) -> Result<Document, String> {
    Document::load(path).map_err(|error| format!("Could not open {}: {error}", path.display()))
}

fn reject_encrypted(document: &Document) -> Result<(), String> {
    if document.is_encrypted() {
        Err("Password-protected PDFs are not supported yet.".into())
    } else {
        Ok(())
    }
}

fn validate_pdf_inputs(input_paths: &[String]) -> Result<Vec<PathBuf>, String> {
    if input_paths.is_empty() {
        return Err("Drop at least one PDF.".into());
    }
    input_paths
        .iter()
        .map(|raw| {
            let path = PathBuf::from(raw);
            require_pdf(&path)?;
            Ok(path)
        })
        .collect()
}

fn require_pdf(path: &Path) -> Result<(), String> {
    if !path.is_file() {
        return Err(format!("Input is not a regular file: {}", path.display()));
    }
    let is_pdf = path
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case("pdf"));
    if !is_pdf {
        return Err(format!("Input is not a PDF: {}", path.display()));
    }
    Ok(())
}

fn validate_output_directory(raw: Option<&str>) -> Result<Option<PathBuf>, String> {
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

fn validate_permutation(order: &[u32], page_count: usize) -> Result<(), String> {
    if order.len() != page_count {
        return Err(format!(
            "Page order must contain every page exactly once. Expected {page_count} numbers."
        ));
    }
    let unique = order.iter().copied().collect::<HashSet<_>>();
    if unique.len() != page_count
        || order
            .iter()
            .any(|page| *page == 0 || *page as usize > page_count)
    {
        return Err(format!(
            "Page order must be a permutation of 1 through {page_count}."
        ));
    }
    Ok(())
}

fn select_pages(
    document: &mut Document,
    page_numbers: &[u32],
    remove_navigation: bool,
) -> Result<(), String> {
    let page_map = document.get_pages();
    let page_ids = page_numbers
        .iter()
        .map(|number| {
            page_map
                .get(number)
                .copied()
                .ok_or_else(|| format!("Page {number} does not exist."))
        })
        .collect::<Result<Vec<_>, _>>()?;

    for page_id in &page_ids {
        materialize_inherited_page_attributes(document, *page_id)?;
    }

    let pages_root = document
        .catalog()
        .and_then(|catalog| catalog.get(b"Pages"))
        .and_then(Object::as_reference)
        .map_err(|error| format!("PDF page tree is invalid: {error}"))?;

    for page_id in &page_ids {
        document
            .get_dictionary_mut(*page_id)
            .map_err(|error| format!("PDF page is invalid: {error}"))?
            .set("Parent", pages_root);
    }

    let root = document
        .get_dictionary_mut(pages_root)
        .map_err(|error| format!("PDF page tree is invalid: {error}"))?;
    root.set(
        "Kids",
        page_ids
            .iter()
            .copied()
            .map(Object::Reference)
            .collect::<Vec<_>>(),
    );
    root.set("Count", page_ids.len() as i64);

    if remove_navigation {
        if let Ok(catalog) = document.catalog_mut() {
            catalog.remove(b"Outlines");
            catalog.remove(b"PageLabels");
        }
    }
    document.prune_objects();
    document.renumber_objects();
    Ok(())
}

fn materialize_inherited_page_attributes(
    document: &mut Document,
    page_id: ObjectId,
) -> Result<(), String> {
    const KEYS: [&[u8]; 4] = [b"Resources", b"MediaBox", b"CropBox", b"Rotate"];
    let inherited = KEYS
        .iter()
        .filter_map(|key| {
            inherited_value(document, page_id, key).map(|value| ((*key).to_vec(), value))
        })
        .collect::<Vec<_>>();
    let page = document
        .get_dictionary_mut(page_id)
        .map_err(|error| format!("PDF page is invalid: {error}"))?;
    for (key, value) in inherited {
        if !page.has(&key) {
            page.set(key, value);
        }
    }
    Ok(())
}

fn inherited_value(document: &Document, start: ObjectId, key: &[u8]) -> Option<Object> {
    let mut current = start;
    let mut visited = HashSet::new();
    while visited.insert(current) {
        let dictionary = document.get_dictionary(current).ok()?;
        if let Ok(value) = dictionary.get(key) {
            return Some(value.clone());
        }
        current = dictionary
            .get(b"Parent")
            .and_then(Object::as_reference)
            .ok()?;
    }
    None
}

fn merge_pdfs(inputs: &[PathBuf], cancelled: &AtomicBool) -> Result<Document, String> {
    let mut merged = Document::with_version("1.7");
    let mut page_ids = Vec::new();

    for input in inputs {
        if is_cancelled(cancelled) {
            return Err("Job cancelled.".into());
        }
        let mut document = load_pdf(input)?;
        reject_encrypted(&document)?;
        for page_id in document.get_pages().into_values() {
            materialize_inherited_page_attributes(&mut document, page_id)?;
        }
        document.renumber_objects_with(merged.max_id + 1);
        page_ids.extend(document.get_pages().into_values());
        merged.max_id = document.max_id.max(merged.max_id);
        merged.objects.extend(document.objects);
    }

    let pages_id = merged.new_object_id();
    for page_id in &page_ids {
        merged
            .get_dictionary_mut(*page_id)
            .map_err(|error| format!("Merged PDF page is invalid: {error}"))?
            .set("Parent", pages_id);
    }
    merged.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => page_ids.iter().copied().map(Object::Reference).collect::<Vec<_>>(),
            "Count" => page_ids.len() as i64,
        }),
    );
    let catalog_id = merged.add_object(Object::Dictionary(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    }));
    merged.trailer.set("Root", catalog_id);
    merged.prune_objects();
    merged.renumber_objects();
    Ok(merged)
}

fn available_pdf_output(
    input: &Path,
    output_directory: Option<&Path>,
    suffix: &str,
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
    for index in 0..10_000_u32 {
        let numbered = if index == 0 {
            String::new()
        } else {
            format!("-{index}")
        };
        let candidate = directory.join(format!("{stem}.{suffix}{numbered}.pdf"));
        if !candidate.exists() {
            return Ok(candidate);
        }
    }
    Err(format!(
        "Could not allocate an output name for {}.",
        input.display()
    ))
}

fn save_pdf(document: &mut Document, output: &Path) -> Result<(), String> {
    if let Err(error) = document.save(output) {
        let _ = std::fs::remove_file(output);
        return Err(format!("Could not write {}: {error}", output.display()));
    }
    Ok(())
}

fn remove_outputs(outputs: &[PathBuf]) {
    for output in outputs {
        let _ = std::fs::remove_file(output);
    }
}

fn resolve_libreoffice() -> Option<PathBuf> {
    [
        PathBuf::from(r"C:\Program Files\LibreOffice\program\soffice.exe"),
        PathBuf::from(r"C:\Program Files (x86)\LibreOffice\program\soffice.exe"),
    ]
    .into_iter()
    .find(|path| path.is_file())
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::{Path, PathBuf},
        sync::atomic::AtomicBool,
        time::{SystemTime, UNIX_EPOCH},
    };

    use lopdf::{Document, Object, dictionary};

    use super::{PdfEditRequest, PdfOperation, pdf_metadata, run_pdf_edit};

    #[test]
    fn reorder_split_and_merge_preserve_expected_page_counts() {
        let root = test_root();
        fs::create_dir_all(&root).unwrap();
        let first = root.join("first.pdf");
        let second = root.join("second.pdf");
        create_pdf(&first, &[101, 102, 103]);
        create_pdf(&second, &[201, 202]);

        assert_eq!(pdf_metadata(&first).unwrap().page_count, 3);

        let cancelled = AtomicBool::new(false);
        let reordered = run_pdf_edit(
            PdfEditRequest {
                operation: PdfOperation::Reorder,
                input_paths: vec![first.to_string_lossy().into_owned()],
                page_order: Some(vec![3, 1, 2]),
                split_every: None,
                output_directory: Some(root.to_string_lossy().into_owned()),
            },
            &cancelled,
        )
        .unwrap();
        assert_eq!(page_widths(&reordered[0]), vec![103, 101, 102]);

        let split = run_pdf_edit(
            PdfEditRequest {
                operation: PdfOperation::Split,
                input_paths: vec![first.to_string_lossy().into_owned()],
                page_order: None,
                split_every: Some(2),
                output_directory: Some(root.to_string_lossy().into_owned()),
            },
            &cancelled,
        )
        .unwrap();
        assert_eq!(split.len(), 2);
        assert_eq!(pdf_metadata(&split[0]).unwrap().page_count, 2);
        assert_eq!(pdf_metadata(&split[1]).unwrap().page_count, 1);

        let merged = run_pdf_edit(
            PdfEditRequest {
                operation: PdfOperation::Merge,
                input_paths: vec![
                    first.to_string_lossy().into_owned(),
                    second.to_string_lossy().into_owned(),
                ],
                page_order: None,
                split_every: None,
                output_directory: Some(root.to_string_lossy().into_owned()),
            },
            &cancelled,
        )
        .unwrap();
        assert_eq!(pdf_metadata(&merged[0]).unwrap().page_count, 5);

        fs::remove_dir_all(root).unwrap();
    }

    fn create_pdf(path: &Path, widths: &[i64]) {
        let mut document = Document::with_version("1.7");
        let pages_id = document.new_object_id();
        let page_ids = widths
            .iter()
            .map(|width| {
                document.add_object(Object::Dictionary(dictionary! {
                    "Type" => "Page",
                    "Parent" => pages_id,
                    "MediaBox" => vec![0.into(), 0.into(), (*width).into(), 200.into()],
                    "Resources" => dictionary! {},
                }))
            })
            .collect::<Vec<_>>();
        document.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => page_ids.iter().copied().map(Object::Reference).collect::<Vec<_>>(),
                "Count" => page_ids.len() as i64,
            }),
        );
        let catalog_id = document.add_object(Object::Dictionary(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        }));
        document.trailer.set("Root", catalog_id);
        document.save(path).unwrap();
    }

    fn page_widths(path: &Path) -> Vec<i64> {
        let document = Document::load(path).unwrap();
        document
            .get_pages()
            .into_values()
            .map(|page_id| {
                document
                    .get_dictionary(page_id)
                    .unwrap()
                    .get(b"MediaBox")
                    .and_then(Object::as_array)
                    .unwrap()[2]
                    .as_i64()
                    .unwrap()
            })
            .collect()
    }

    fn test_root() -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("file-converter-pdf-test-{stamp}"))
    }
}
