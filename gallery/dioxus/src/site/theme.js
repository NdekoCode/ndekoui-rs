// Reads, stores and changes the page's theme for `theme.rs`, which runs it
// through `document::eval` for as long as the gallery runs. It sends the
// theme on the page at first, then the theme the page shows after each
// change. It receives the visitor's choices, and `null` to stop.

const storageKey = "theme";
const root = document.documentElement;
const darkQuery = window.matchMedia("(prefers-color-scheme: dark)");

// Stops every transition while the theme changes, as next-themes does with
// `disableTransitionOnChange`, so no colour fades on its own.
const noTransitions =
  "*,*::before,*::after{-webkit-transition:none!important;-moz-transition:none!important;-o-transition:none!important;-ms-transition:none!important;transition:none!important}";

const isTheme = (value) => {
  const isLight = value === "light";
  const isDark = value === "dark";
  return isLight || isDark;
};

// The theme the visitor chose, when they chose one.
const storedTheme = () => {
  let stored = null;
  try {
    stored = window.localStorage.getItem(storageKey);
  } catch {
    return null;
  }
  if (!isTheme(stored)) {
    return null;
  }
  return stored;
};

// Keeps the visitor's choice for their next visits.
const storeTheme = (theme) => {
  try {
    window.localStorage.setItem(storageKey, theme);
  } catch {
    // The browser refuses to store it: the choice lasts for this visit only.
  }
};

const systemTheme = () => {
  if (darkQuery.matches) {
    return "dark";
  }
  return "light";
};

// The visitor's choice, or else the system's setting.
const resolvedTheme = () => {
  const stored = storedTheme();
  if (stored !== null) {
    return stored;
  }
  return systemTheme();
};

// The theme `<html>` carries now.
const themeOnPage = () => {
  const isDark = root.classList.contains("dark");
  if (isDark) {
    return "dark";
  }
  return "light";
};

const pauseTransitions = () => {
  const style = document.createElement("style");
  style.textContent = noTransitions;
  document.head.appendChild(style);
  return style;
};

// Lets the page settle in its new colours, then gives transitions back.
const resumeTransitions = (style) => {
  const computed = window.getComputedStyle(document.body);
  computed.getPropertyValue("opacity");
  const giveBack = () => style.remove();
  window.setTimeout(giveBack, 1);
};

// Puts `theme` on `<html>` at once, with every transition stopped, and tells
// the gallery.
const showTheme = (theme) => {
  const pause = pauseTransitions();
  root.classList.remove("light", "dark");
  root.classList.add(theme);
  root.style.colorScheme = theme;
  resumeTransitions(pause);
  dioxus.send(theme);
};

// Makes `theme` the visitor's choice: stored for their next visits and put
// on the page at once.
const chooseTheme = (theme) => {
  storeTheme(theme);
  showTheme(theme);
};

// Follows the system's setting while the visitor has not chosen a theme.
const followSystem = () => {
  const hasChoice = storedTheme() !== null;
  if (hasChoice) {
    return;
  }
  const theme = systemTheme();
  showTheme(theme);
};

// Follows a choice made in another tab of the gallery.
const followOtherTabs = (event) => {
  const isThemeKey = event.key === storageKey;
  if (!isThemeKey) {
    return;
  }
  const theme = resolvedTheme();
  showTheme(theme);
};

darkQuery.addEventListener("change", followSystem);
window.addEventListener("storage", followOtherTabs);
const firstTheme = themeOnPage();
dioxus.send(firstTheme);

let choice = await dioxus.recv();
while (choice !== null) {
  if (isTheme(choice)) {
    chooseTheme(choice);
  }
  choice = await dioxus.recv();
}

darkQuery.removeEventListener("change", followSystem);
window.removeEventListener("storage", followOtherTabs);
