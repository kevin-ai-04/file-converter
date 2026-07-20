const { invoke } = window.__TAURI__.core;
const { getCurrentWebview } = window.__TAURI__.webview;

const state = { paths: [], busy: false };
const dropZone = document.querySelector("#drop-zone");
const fileSummary = document.querySelector("#file-summary");
const pipeline = document.querySelector("#pipeline");
const quality = document.querySelector("#quality");
const qualityValue = document.querySelector("#quality-value");
const imageControls = document.querySelector("#image-controls");
const videoControls = document.querySelector("#video-controls");
const crfControls = document.querySelector("#crf-controls");
const codec = document.querySelector("#codec");
const crf = document.querySelector("#crf");
const crfValue = document.querySelector("#crf-value");
const convertButton = document.querySelector("#convert");
const status = document.querySelector("#status");

function setStatus(message, isError = false) {
  status.textContent = message;
  status.classList.toggle("error", isError);
}

function renderSelection() {
  convertButton.disabled = state.busy || state.paths.length === 0;
  fileSummary.textContent = state.paths.length
    ? state.paths.length + " file" + (state.paths.length === 1 ? "" : "s") +
      " ready - output will be saved beside each source."
    : "Images become WebP. Videos become HEVC or AV1.";
}

pipeline.addEventListener("change", () => {
  const isVideo = pipeline.value === "video";
  imageControls.hidden = isVideo;
  videoControls.hidden = !isVideo;
  crfControls.hidden = !isVideo;
});

quality.addEventListener("input", () => {
  qualityValue.value = quality.value;
});

crf.addEventListener("input", () => {
  crfValue.value = crf.value;
});

codec.addEventListener("change", () => {
  crf.value = codec.value === "av1" ? "32" : "28";
  crfValue.value = crf.value;
});

await getCurrentWebview().onDragDropEvent((event) => {
  if (event.payload.type === "over") {
    dropZone.classList.add("active");
  } else if (event.payload.type === "drop") {
    dropZone.classList.remove("active");
    state.paths = [...new Set(event.payload.paths)];
    setStatus("");
    renderSelection();
  } else {
    dropZone.classList.remove("active");
  }
});

convertButton.addEventListener("click", async () => {
  if (state.busy || state.paths.length === 0) return;

  state.busy = true;
  renderSelection();
  setStatus(
    "Converting " + state.paths.length + " file" +
      (state.paths.length === 1 ? "" : "s") + "..."
  );

  try {
    let results;
    if (pipeline.value === "image") {
      results = await invoke("convert_images", {
        request: {
          inputPaths: state.paths,
          quality: Number(quality.value),
          outputDirectory: null,
        },
      });
    } else {
      const isAv1 = codec.value === "av1";
      results = await invoke("convert_videos", {
        request: {
          inputPaths: state.paths,
          codec: codec.value,
          crf: Number(crf.value),
          preset: isAv1 ? "6" : "medium",
          outputDirectory: null,
        },
      });
    }

    const totalBytes = results.reduce(
      (sum, result) => sum + result.bytesWritten,
      0
    );
    setStatus(
      "Done - wrote " + results.length + " file" +
        (results.length === 1 ? "" : "s") + " (" +
        (totalBytes / 1_048_576).toFixed(1) + " MB)."
    );
  } catch (error) {
    setStatus(String(error), true);
  } finally {
    state.busy = false;
    renderSelection();
  }
});

renderSelection();
