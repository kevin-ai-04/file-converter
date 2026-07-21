const tauri = window.__TAURI__;
const invoke = tauri?.core?.invoke;
const getCurrentWebview = tauri?.webview?.getCurrentWebview;

const state = {
  currentView: "home",
  previousView: "home",
  busy: false,
  pdfBusy: false,
  pdfOperation: "reorder",
  pdfMetadata: null,
  backendCapabilities: null,
  files: { media: [], pdf: [], "doc-convert": [] },
  previewCache: new Map(),
};

const views = [...document.querySelectorAll("[data-view]")];
const pipeline = document.querySelector("#pipeline");
const quality = document.querySelector("#quality");
const qualityValue = document.querySelector("#quality-value");
const codec = document.querySelector("#codec");
const crf = document.querySelector("#crf");
const crfValue = document.querySelector("#crf-value");
const imageQualityControl = document.querySelector("#image-quality-control");
const codecControl = document.querySelector("#codec-control");
const crfControl = document.querySelector("#crf-control");
const convertButton = document.querySelector("#convert");
const status = document.querySelector("#status");
const pdfDropHint = document.querySelector("#pdf-drop-hint");
const pdfRunButton = document.querySelector("#pdf-run");
const pdfStatus = document.querySelector("#pdf-status");
const pdfEngineNote = document.querySelector("#pdf-engine-note");
const docEngineNote = document.querySelector("#doc-engine-note");
const pdfPageOrder = document.querySelector("#pdf-page-order");
const pdfSplitEvery = document.querySelector("#pdf-split-every");
const pdfReorderControls = document.querySelector("#pdf-reorder-controls");
const pdfSplitControls = document.querySelector("#pdf-split-controls");
const pdfMergeControls = document.querySelector("#pdf-merge-controls");

const gridByScope = {
  media: document.querySelector("#media-files"),
  pdf: document.querySelector("#pdf-files"),
  "doc-convert": document.querySelector("#doc-files"),
};

function navigate(viewName) {
  if (viewName === "settings") {
    state.previousView = state.currentView === "settings" ? "home" : state.currentView;
  }
  state.currentView = viewName;
  views.forEach((view) => {
    view.hidden = view.dataset.view !== viewName;
  });
  window.scrollTo?.(0, 0);
}

document.querySelectorAll("[data-go]").forEach((button) => {
  button.addEventListener("click", () => navigate(button.dataset.go));
});

document.querySelector("#settings-back").addEventListener("click", () => {
  navigate(state.previousView || "home");
});

function applyTheme(theme) {
  document.documentElement.dataset.theme = theme;
  document.querySelectorAll("[data-theme-choice]").forEach((button) => {
    const active = button.dataset.themeChoice === theme;
    button.classList.toggle("active", active);
    button.setAttribute("aria-checked", String(active));
  });
  try { localStorage.setItem("file-converter-theme", theme); } catch {}
}

let savedTheme = "dark";
try { savedTheme = localStorage.getItem("file-converter-theme") || "dark"; } catch {}
applyTheme(savedTheme === "light" ? "light" : "dark");

document.querySelectorAll("[data-theme-choice]").forEach((button) => {
  button.addEventListener("click", () => applyTheme(button.dataset.themeChoice));
});

function setPdfStatus(message, isError = false) {
  pdfStatus.textContent = message;
  pdfStatus.classList.toggle("error", isError);
}

function updatePdfControls() {
  const operation = state.pdfOperation;
  const pathCount = state.files.pdf.length;
  const available = state.backendCapabilities?.pdfEdit?.available === true;
  const validSelection = operation === "merge" ? pathCount >= 2 : pathCount === 1;
  const labels = {
    reorder: "Reorder pages",
    split: "Split PDF",
    merge: "Merge PDFs",
  };

  pdfReorderControls.hidden = operation !== "reorder";
  pdfSplitControls.hidden = operation !== "split";
  pdfMergeControls.hidden = operation !== "merge";
  pdfRunButton.textContent = state.pdfBusy ? "Working..." : labels[operation];
  pdfRunButton.disabled = state.pdfBusy || !available || !validSelection;
}

document.querySelectorAll("[data-pdf-operation]").forEach((button) => {
  button.addEventListener("click", () => {
    state.pdfOperation = button.dataset.pdfOperation;
    document.querySelectorAll("[data-pdf-operation]").forEach((item) => {
      item.classList.toggle("active", item === button);
    });
    const hints = {
      reorder: "Add one PDF to reorder its pages",
      split: "Add one PDF, then choose the output size",
      merge: "Add two or more PDFs in the order you want",
    };
    pdfDropHint.textContent = hints[state.pdfOperation];
    setPdfStatus("");
    updatePdfControls();
  });
});

pdfPageOrder.addEventListener("input", updatePdfControls);
pdfSplitEvery.addEventListener("input", updatePdfControls);

function setStatus(message, isError = false) {
  status.textContent = message;
  status.classList.toggle("error", isError);
}

function fileName(path) {
  return path.split(/[\\/]/).pop() || path;
}

function extension(path) {
  const name = fileName(path);
  const dot = name.lastIndexOf(".");
  return dot > -1 ? name.slice(dot + 1).toLowerCase() : "file";
}

function formatBytes(bytes) {
  if (!Number.isFinite(bytes) || bytes <= 0) return "Local file";
  if (bytes < 1024) return bytes + " B";
  if (bytes < 1_048_576) return (bytes / 1024).toFixed(1) + " KB";
  return (bytes / 1_048_576).toFixed(1) + " MB";
}

function acceptedPaths(scope, paths) {
  const allowed = {
    pdf: new Set(["pdf"]),
    "doc-convert": new Set(["doc", "docx", "pdf", "jpg", "jpeg", "png"]),
  };
  const filter = allowed[scope];
  return filter ? paths.filter((path) => filter.has(extension(path))) : paths;
}

function createPreview(path, preview) {
  const item = document.createElement("article");
  item.className = "file-preview";
  item.title = path;

  const visual = document.createElement("div");
  visual.className = "preview-visual";
  if (preview?.dataUrl) {
    const image = document.createElement("img");
    image.src = preview.dataUrl;
    image.alt = "";
    visual.append(image);
  } else {
    visual.textContent = extension(path).toUpperCase();
  }

  const info = document.createElement("div");
  info.className = "preview-info";
  const name = document.createElement("strong");
  name.textContent = fileName(path);
  const meta = document.createElement("span");
  meta.textContent = formatBytes(preview?.sizeBytes);
  info.append(name, meta);
  item.append(visual, info);
  return item;
}

async function loadPreview(path) {
  if (state.previewCache.has(path)) return state.previewCache.get(path);
  if (!invoke) return null;
  try {
    const preview = await invoke("preview_file", { path });
    state.previewCache.set(path, preview);
    return preview;
  } catch {
    return null;
  }
}

async function renderFiles(scope) {
  const grid = gridByScope[scope];
  const paths = state.files[scope];
  grid.replaceChildren(...paths.map((path) => createPreview(path, state.previewCache.get(path))));

  await Promise.all(paths.slice(0, 24).map(async (path, index) => {
    const preview = await loadPreview(path);
    if (state.files[scope][index] !== path) return;
    const existing = grid.children[index];
    if (existing) existing.replaceWith(createPreview(path, preview));
  }));

  if (scope === "media") {
    convertButton.disabled = state.busy || paths.length === 0;
  } else if (scope === "pdf") {
    updatePdfControls();
  }
}

function activeDropZone() {
  return document.querySelector(`[data-drop-zone="${state.currentView}"]`);
}

async function receiveDrop(paths) {
  const scope = state.currentView;
  if (!gridByScope[scope]) return;
  const accepted = acceptedPaths(scope, paths);
  state.files[scope] = [...new Set(accepted)];
  if (scope === "media") setStatus("");
  await renderFiles(scope);

  if (scope === "pdf") {
    state.pdfMetadata = null;
    setPdfStatus("");
    if (state.files.pdf.length === 1 && invoke) {
      try {
        state.pdfMetadata = await invoke("get_pdf_metadata", { path: state.files.pdf[0] });
        const count = state.pdfMetadata.pageCount;
        pdfPageOrder.value = Array.from({ length: count }, (_, index) => index + 1).join(", ");
        pdfPageOrder.placeholder = `Enter every page from 1 to ${count}`;
        setPdfStatus(`${count} page${count === 1 ? "" : "s"} detected.`);
      } catch (error) {
        setPdfStatus(String(error), true);
      }
    }
    updatePdfControls();
  }
}

if (getCurrentWebview) {
  await getCurrentWebview().onDragDropEvent((event) => {
    const zone = activeDropZone();
    if (event.payload.type === "over") {
      zone?.classList.add("active");
    } else if (event.payload.type === "drop") {
      zone?.classList.remove("active");
      void receiveDrop(event.payload.paths);
    } else {
      zone?.classList.remove("active");
    }
  });
}

function delay(milliseconds) {
  return new Promise((resolve) => window.setTimeout(resolve, milliseconds));
}

async function waitForJob(jobId) {
  while (true) {
    const job = await invoke("get_job", { jobId });
    setPdfStatus(job.message || "Working...");
    if (["completed", "failed", "cancelled"].includes(job.state)) return job;
    await delay(200);
  }
}

function parsePageOrder() {
  return pdfPageOrder.value
    .split(/[\s,]+/)
    .filter(Boolean)
    .map((value) => Number(value));
}

pdfRunButton.addEventListener("click", async () => {
  if (!invoke || state.pdfBusy || pdfRunButton.disabled) return;

  const pageOrder = state.pdfOperation === "reorder" ? parsePageOrder() : null;
  if (pageOrder && pageOrder.some((page) => !Number.isInteger(page) || page < 1)) {
    setPdfStatus("Page order must contain positive page numbers separated by commas.", true);
    return;
  }

  state.pdfBusy = true;
  updatePdfControls();
  setPdfStatus("Starting PDF job...");

  try {
    const jobId = await invoke("start_pdf_edit", {
      request: {
        operation: state.pdfOperation,
        inputPaths: state.files.pdf,
        pageOrder,
        splitEvery: state.pdfOperation === "split" ? Number(pdfSplitEvery.value) : null,
        outputDirectory: null,
      },
    });
    const job = await waitForJob(jobId);
    if (job.state === "completed") {
      const names = job.outputPaths.map(fileName);
      setPdfStatus(`Done - created ${names.join(", ")}.`);
    } else {
      setPdfStatus(job.error || job.message || "The PDF job did not complete.", true);
    }
  } catch (error) {
    setPdfStatus(String(error), true);
  } finally {
    state.pdfBusy = false;
    updatePdfControls();
  }
});

async function initializeBackendCapabilities() {
  if (!invoke) {
    pdfEngineNote.textContent = "Open this page through the Tauri app to use local PDF tools.";
    docEngineNote.textContent = "Document engines are available only in the desktop app.";
    return;
  }
  try {
    state.backendCapabilities = await invoke("get_backend_capabilities");
    pdfEngineNote.textContent = state.backendCapabilities.pdfEdit.note;
    const office = state.backendCapabilities.officeConversion;
    docEngineNote.textContent = office.available
      ? `${office.note} Office conversion will be enabled in the next backend phase.`
      : office.note;
  } catch (error) {
    pdfEngineNote.textContent = `Could not inspect backend capabilities: ${error}`;
    docEngineNote.textContent = "Document conversion is unavailable.";
  }
  updatePdfControls();
}


function updateMediaMode() {
  const isVideo = pipeline.value === "video";
  imageQualityControl.hidden = isVideo;
  codecControl.hidden = !isVideo;
  crfControl.hidden = !isVideo;
  document.querySelector("#media-drop-hint").textContent = isVideo
    ? "MP4, MOV, MKV, AVI, WebM, and other FFmpeg inputs"
    : "PNG, JPG, TIFF, BMP, WebP, and other supported images";
}

pipeline.addEventListener("change", updateMediaMode);
quality.addEventListener("input", () => { qualityValue.value = quality.value; });
crf.addEventListener("input", () => { crfValue.value = crf.value; });
codec.addEventListener("change", () => {
  crf.value = codec.value === "av1" ? "32" : "28";
  crfValue.value = crf.value;
});

convertButton.addEventListener("click", async () => {
  const paths = state.files.media;
  if (!invoke || state.busy || paths.length === 0) return;
  state.busy = true;
  convertButton.disabled = true;
  setStatus("Converting " + paths.length + " file" + (paths.length === 1 ? "" : "s") + "...");

  try {
    let results;
    if (pipeline.value === "image") {
      results = await invoke("convert_images", {
        request: { inputPaths: paths, quality: Number(quality.value), outputDirectory: null },
      });
    } else {
      const isAv1 = codec.value === "av1";
      results = await invoke("convert_videos", {
        request: {
          inputPaths: paths, codec: codec.value, crf: Number(crf.value),
          preset: isAv1 ? "6" : "medium", outputDirectory: null,
        },
      });
    }
    const totalBytes = results.reduce((sum, result) => sum + result.bytesWritten, 0);
    setStatus(
      "Done - wrote " + results.length + " file" + (results.length === 1 ? "" : "s") +
      " (" + (totalBytes / 1_048_576).toFixed(1) + " MB)."
    );
  } catch (error) {
    setStatus(String(error), true);
  } finally {
    state.busy = false;
    convertButton.disabled = state.files.media.length === 0;
  }
});

updateMediaMode();
await initializeBackendCapabilities();
navigate("home");
