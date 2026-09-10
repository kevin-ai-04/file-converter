const APPEARANCE_KEY = "file-converter.appearance.v2";
const FONT_KEY = "file-converter.font.v1";
const TEXT_SIZE_KEY = "file-converter.text-size.v1";

const APPEARANCES = new Set(["system", "light", "dark", "reading"]);
const FONTS = new Set(["serif", "inter"]);
const TEXT_SIZES = new Set(["small", "default", "large"]);
const VIEWS = new Set(["home", "docs"]);

const systemDark = window.matchMedia("(prefers-color-scheme: dark)");
const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
const root = document.documentElement;
const views = [...document.querySelectorAll("[data-view]")];
const themeButtons = [...document.querySelectorAll("[data-theme-choice]")];
const fontButtons = [...document.querySelectorAll("[data-font-choice]")];
const sizeButtons = [...document.querySelectorAll("[data-size-choice]")];
const settingsDrawer = document.querySelector("[data-toggle-settings]");
const drawer = document.querySelector("#settings-drawer");
const scrim = document.querySelector(".settings-scrim");
let drawerReturnFocus = null;

function storedChoice(key, choices, fallback) {
  const stored = window.localStorage.getItem(key);
  return choices.has(stored) ? stored : fallback;
}

function resolveAppearance(appearance) {
  if (appearance === "system") {
    return systemDark.matches ? "dark" : "light";
  }
  return appearance;
}

function applyAppearance(appearance, persist = true) {
  const next = APPEARANCES.has(appearance) ? appearance : "system";
  root.dataset.theme = next;
  root.dataset.resolvedTheme = resolveAppearance(next);
  root.style.colorScheme = root.dataset.resolvedTheme === "dark" ? "dark" : "light";
  themeButtons.forEach((button) => {
    button.setAttribute("aria-pressed", String(button.dataset.themeChoice === next));
  });
  if (persist) window.localStorage.setItem(APPEARANCE_KEY, next);
}

function applyFont(font, persist = true) {
  const next = FONTS.has(font) ? font : "serif";
  root.dataset.font = next;
  fontButtons.forEach((button) => {
    button.setAttribute("aria-pressed", String(button.dataset.fontChoice === next));
  });
  if (persist) window.localStorage.setItem(FONT_KEY, next);
}

function applyTextSize(size, persist = true) {
  const next = TEXT_SIZES.has(size) ? size : "default";
  root.dataset.textSize = next;
  sizeButtons.forEach((button) => {
    button.setAttribute("aria-pressed", String(button.dataset.sizeChoice === next));
  });
  if (persist) window.localStorage.setItem(TEXT_SIZE_KEY, next);
}

function setDrawer(open, restoreFocus = true) {
  document.body.classList.toggle("settings-open", open);
  settingsDrawer?.setAttribute("aria-expanded", String(open));
  drawer?.setAttribute("aria-hidden", String(!open));
  scrim?.setAttribute("aria-hidden", String(!open));

  if (open) {
    drawerReturnFocus = document.activeElement;
    window.requestAnimationFrame(() => {
      drawer?.querySelector("[data-close-settings]")?.focus({ preventScroll: true });
    });
  } else if (restoreFocus) {
    const target = drawerReturnFocus instanceof HTMLElement ? drawerReturnFocus : settingsDrawer;
    window.requestAnimationFrame(() => target?.focus({ preventScroll: true }));
  }
}

function renderView(name, focus = true) {
  const next = VIEWS.has(name) ? name : "home";
  views.forEach((view) => {
    const active = view.dataset.view === next;
    view.hidden = !active;
    view.classList.toggle("is-active", active);
  });
  document.body.dataset.currentView = next;

  if (focus) {
    const focusTarget = next === "docs"
      ? document.querySelector("[data-nav-back]")
      : document.querySelector("[data-open-docs]");
    window.requestAnimationFrame(() => focusTarget?.focus({ preventScroll: true }));
  }
}

function transitionToView(name, focus = true) {
  setDrawer(false, false);
  if (document.startViewTransition && !reduceMotion.matches) {
    document.startViewTransition(() => renderView(name, focus));
  } else {
    renderView(name, focus);
  }
}

function navigateTo(name) {
  const next = VIEWS.has(name) ? name : "home";
  if (document.body.dataset.currentView === next) return;
  window.history.pushState({ view: next }, "", next === "home" ? "#home" : `#${next}`);
  transitionToView(next);
}

settingsDrawer?.addEventListener("click", () => {
  setDrawer(!document.body.classList.contains("settings-open"));
});

document.querySelectorAll("[data-close-settings]").forEach((button) => {
  button.addEventListener("click", () => setDrawer(false));
});

document.querySelectorAll("[data-open-docs]").forEach((button) => {
  button.addEventListener("click", () => navigateTo("docs"));
});

document.querySelectorAll("[data-go-home]").forEach((button) => {
  button.addEventListener("click", () => navigateTo("home"));
});

document.querySelectorAll("[data-nav-back]").forEach((button) => {
  button.addEventListener("click", () => window.history.back());
});

themeButtons.forEach((button) => {
  button.addEventListener("click", () => applyAppearance(button.dataset.themeChoice));
});

fontButtons.forEach((button) => {
  button.addEventListener("click", () => applyFont(button.dataset.fontChoice));
});

sizeButtons.forEach((button) => {
  button.addEventListener("click", () => applyTextSize(button.dataset.sizeChoice));
});

document.querySelectorAll('[aria-disabled="true"]').forEach((button) => {
  button.addEventListener("click", (event) => event.preventDefault());
});

window.addEventListener("popstate", (event) => {
  transitionToView(event.state?.view ?? "home");
});

window.addEventListener("mousedown", (event) => {
  if (event.button !== 3 && event.button !== 4) return;
  event.preventDefault();
  event.stopImmediatePropagation();
  if (event.button === 3) window.history.back();
  if (event.button === 4) window.history.forward();
}, true);

window.addEventListener("auxclick", (event) => {
  if (event.button === 3 || event.button === 4) event.preventDefault();
}, true);

window.addEventListener("keydown", (event) => {
  if (event.key === "Escape" && document.body.classList.contains("settings-open")) {
    setDrawer(false);
  }
});

systemDark.addEventListener("change", () => {
  if (root.dataset.theme === "system") applyAppearance("system", false);
});

applyAppearance(storedChoice(APPEARANCE_KEY, APPEARANCES, "system"), false);
applyFont(storedChoice(FONT_KEY, FONTS, "serif"), false);
applyTextSize(storedChoice(TEXT_SIZE_KEY, TEXT_SIZES, "default"), false);
window.history.replaceState({ view: "home" }, "", "#home");
renderView("home", false);
