const storageKey = "theme";
const root = document.documentElement;
const darkQuery = window.matchMedia("(prefers-color-scheme: dark)");

const noTransitions =
  "*,*::before,*::after{-webkit-transition:none!important;-moz-transition:none!important;-o-transition:none!important;-ms-transition:none!important;transition:none!important}";

// NOTE: the circle is in percentages: Chrome offsets a pixel circle on screens with a fractional scale.
const themeDurationMs = 500;
const themeEasing = "cubic-bezier(0.4, 0, 0.2, 1)";
const reducedMotionQuery = window.matchMedia(
  "(prefers-reduced-motion: reduce)",
);

let generation = 0;

const isTheme = (value) => {
  const isLight = value === "light";
  const isDark = value === "dark";
  return isLight || isDark;
};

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

const storeTheme = (theme) => {
  try {
    window.localStorage.setItem(storageKey, theme);
  } catch {
  }
};

const systemTheme = () => {
  if (darkQuery.matches) {
    return "dark";
  }
  return "light";
};

const resolvedTheme = () => {
  const stored = storedTheme();
  if (stored !== null) {
    return stored;
  }
  return systemTheme();
};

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

const resumeTransitions = (style) => {
  const computed = window.getComputedStyle(document.body);
  computed.getPropertyValue("opacity");
  const giveBack = () => style.remove();
  window.setTimeout(giveBack, 1);
};

const showTheme = (theme) => {
  const pause = pauseTransitions();
  root.classList.remove("light", "dark");
  root.classList.add(theme);
  root.style.colorScheme = theme;
  resumeTransitions(pause);
  dioxus.send(theme);
};

const chooseTheme = (theme) => {
  storeTheme(theme);
  showTheme(theme);
};

const canAnimate = () => {
  const hasViewTransitions = typeof document.startViewTransition === "function";
  if (!hasViewTransitions) {
    return false;
  }
  return !reducedMotionQuery.matches;
};

const clearTransitionState = (id) => {
  const isLatest = id === generation;
  if (!isLatest) {
    return;
  }
  delete root.dataset.vt;
  delete root.dataset.vtTheme;
  root.style.removeProperty("--vt-clip-from");
  root.style.removeProperty("--vt-duration");
};

const centreOfViewport = () => {
  const x = window.innerWidth / 2;
  const y = window.innerHeight / 2;
  return { x, y };
};

const circlesFrom = (origin) => {
  const width = window.innerWidth;
  const height = window.innerHeight;
  const xPercent = (origin.x / width) * 100;
  const yPercent = (origin.y / height) * 100;
  const at = `at ${xPercent}% ${yPercent}%`;
  const distanceToRight = width - origin.x;
  const distanceToBottom = height - origin.y;
  const farthestX = Math.max(origin.x, distanceToRight);
  const farthestY = Math.max(origin.y, distanceToBottom);
  const radius = Math.hypot(farthestX, farthestY);
  const diagonal = Math.hypot(width, height);
  const reference = diagonal / Math.SQRT2;
  const radiusPercent = (radius / reference) * 100;
  const point = `circle(0% ${at})`;
  const full = `circle(${radiusPercent}% ${at})`;
  return { point, full };
};

const markTransition = (theme, point) => {
  root.dataset.vt = "theme";
  root.dataset.vtTheme = theme;
  root.style.setProperty("--vt-clip-from", point);
  root.style.setProperty("--vt-duration", `${themeDurationMs}ms`);
};

const animateCircle = (circles, opensTowardsLight) => {
  let keyframes = [circles.full, circles.point];
  let pseudoElement = "::view-transition-old(root)";
  if (opensTowardsLight) {
    keyframes = [circles.point, circles.full];
    pseudoElement = "::view-transition-new(root)";
  }
  const options = {
    duration: themeDurationMs,
    easing: themeEasing,
    fill: "forwards",
    pseudoElement,
  };
  return root.animate({ clipPath: keyframes }, options);
};

const nextTask = () => new Promise((resolve) => setTimeout(resolve, 0));

const switchTheme = (theme, origin) => {
  if (!canAnimate()) {
    chooseTheme(theme);
    return;
  }
  let start = origin;
  if (start === null) {
    start = centreOfViewport();
  }
  const circles = circlesFrom(start);
  const opensTowardsLight = theme === "light";
  generation += 1;
  const id = generation;
  const update = async () => {
    markTransition(theme, circles.point);
    chooseTheme(theme);
    await nextTask();
  };
  const transition = document.startViewTransition(update);
  let animation = null;
  const play = () => {
    animation = animateCircle(circles, opensTowardsLight);
  };
  const finish = () => {
    if (animation !== null) {
      animation.cancel();
    }
    clearTransitionState(id);
  };
  const ignore = () => {};
  transition.ready.then(play, ignore);
  transition.finished.then(finish, finish);
};

const followSystem = () => {
  const hasChoice = storedTheme() !== null;
  if (hasChoice) {
    return;
  }
  const theme = systemTheme();
  showTheme(theme);
};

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
  const isChoice = isTheme(choice.theme);
  if (isChoice) {
    switchTheme(choice.theme, choice.origin);
  }
  choice = await dioxus.recv();
}

darkQuery.removeEventListener("change", followSystem);
window.removeEventListener("storage", followOtherTabs);
