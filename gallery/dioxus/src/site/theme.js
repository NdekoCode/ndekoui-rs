// Reads, stores and changes the page's theme for `theme.rs`, which runs it
// through `document::eval` for as long as the gallery runs. It sends the
// theme on the page at first, then the theme the page shows after each
// change. It receives the visitor's choices, each with the point the change
// starts from, and `null` to stop.

const storageKey = "theme";
const root = document.documentElement;
const darkQuery = window.matchMedia("(prefers-color-scheme: dark)");

// Stops every transition while the theme changes, as next-themes does with
// `disableTransitionOnChange`, so no colour fades on its own.
const noTransitions =
  "*,*::before,*::after{-webkit-transition:none!important;-moz-transition:none!important;-o-transition:none!important;-ms-transition:none!important;transition:none!important}";

// The theme change as a circle centred on the control that asked for it, as
// `lib/theme-transition.ts` plays it in ndekoui. Towards light, the new page
// opens from that point to the farthest corner; towards dark, the old light
// page closes back into it. The circle is written in percentages, because
// Chrome offsets a pixel circle on screens with a fractional scale, and its
// starting point is set in CSS, so Firefox never paints the new theme first.
const themeDurationMs = 500;
const themeEasing = "cubic-bezier(0.4, 0, 0.2, 1)";
const reducedMotionQuery = window.matchMedia(
  "(prefers-reduced-motion: reduce)",
);

// Counts the switches, so only the latest one clears the state it set.
let generation = 0;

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

// Whether the browser has view transitions and the visitor accepts motion.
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

// The middle of the window, where the circle starts when no control asked.
const centreOfViewport = () => {
  const x = window.innerWidth / 2;
  const y = window.innerHeight / 2;
  return { x, y };
};

// The first and last circles of the animation.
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
  // A percentage radius is measured against hypot(width, height) / sqrt(2).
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

// Grows the new page from the point towards light, or shrinks the old one
// into it towards dark. `fill: forwards` holds the last circle until the
// snapshots go away. The animation is then cancelled, or it would apply to
// the snapshots of the next switch.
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

// Lets Dioxus draw the new icon, which it does as soon as it hears the new
// theme, before the page's next timer fires. The browser then captures the
// new page with the new icon, as `flushSync` makes sure on the site.
const nextTask = () => new Promise((resolve) => setTimeout(resolve, 0));

// Makes `theme` the visitor's choice in a circle around `origin`, or at once
// when the browser cannot animate it.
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
  const isChoice = isTheme(choice.theme);
  if (isChoice) {
    switchTheme(choice.theme, choice.origin);
  }
  choice = await dioxus.recv();
}

darkQuery.removeEventListener("change", followSystem);
window.removeEventListener("storage", followOtherTabs);
