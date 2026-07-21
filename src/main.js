const APPEARANCE_KEY = "file-converter.appearance.v2";
const APPEARANCES = new Set(["system", "light", "dark", "reading"]);
const systemDark = window.matchMedia("(prefers-color-scheme: dark)");
const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)");

const root = document.documentElement;
const views = [...document.querySelectorAll("[data-view]")];
const themeButtons = [...document.querySelectorAll("[data-theme-choice]")];

function storedAppearance() {
  const stored = window.localStorage.getItem(APPEARANCE_KEY);
  return APPEARANCES.has(stored) ? stored : "system";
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

  if (persist) {
    window.localStorage.setItem(APPEARANCE_KEY, next);
  }
}

function renderView(name) {
  views.forEach((view) => {
    const active = view.dataset.view === name;
    view.hidden = !active;
    view.classList.toggle("is-active", active);
  });
  document.body.dataset.currentView = name;

  const focusTarget = name === "settings"
    ? document.querySelector("[data-go-home]:not(.brand)")
    : document.querySelector("[data-open-settings]");
  window.requestAnimationFrame(() => focusTarget?.focus({ preventScroll: true }));
}

function switchView(name) {
  if (document.body.dataset.currentView === name) return;

  if (document.startViewTransition && !reduceMotion.matches) {
    document.startViewTransition(() => renderView(name));
  } else {
    renderView(name);
  }
}

document.querySelectorAll("[data-open-settings]").forEach((button) => {
  button.addEventListener("click", () => switchView("settings"));
});

document.querySelectorAll("[data-go-home]").forEach((button) => {
  button.addEventListener("click", () => switchView("home"));
});

themeButtons.forEach((button) => {
  button.addEventListener("click", () => applyAppearance(button.dataset.themeChoice));
});

document.querySelectorAll(".choice-card").forEach((card) => {
  card.addEventListener("click", (event) => event.preventDefault());
});

systemDark.addEventListener("change", () => {
  if (root.dataset.theme === "system") {
    applyAppearance("system", false);
  }
});

applyAppearance(storedAppearance(), false);
document.body.dataset.currentView = "home";
document.querySelector('[data-view="home"]')?.classList.add("is-active");
