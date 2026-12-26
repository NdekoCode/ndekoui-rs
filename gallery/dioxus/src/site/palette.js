const storageKey = "palette";
const root = document.documentElement;

const storedPalette = () => {
  try {
    return window.localStorage.getItem(storageKey) ?? "";
  } catch {
    return "";
  }
};

const storePalette = (stored) => {
  try {
    window.localStorage.setItem(storageKey, stored);
  } catch {
  }
};

const scopeOf = (stored) => {
  const isCustom = stored.startsWith("?");
  if (isCustom) {
    return "custom";
  }
  return stored;
};

const followOtherTabs = (event) => {
  const isPaletteKey = event.key === storageKey;
  if (!isPaletteKey) {
    return;
  }
  const stored = storedPalette();
  root.dataset.theme = scopeOf(stored);
  dioxus.send(stored);
};

window.addEventListener("storage", followOtherTabs);
const firstPalette = storedPalette();
dioxus.send(firstPalette);

let shown = await dioxus.recv();
while (shown !== null) {
  root.dataset.theme = shown.scope;
  storePalette(shown.stored);
  shown = await dioxus.recv();
}

window.removeEventListener("storage", followOtherTabs);
