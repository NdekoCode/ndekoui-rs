{
  const STORAGE_KEY = "framework";
  const CHOICE_KEY = "code-framework";
  const GPUI = "gpui";
  const builds = {
    leptos: {
      style: "/leptos/LEPTOS_VERSION/main.css",
      program: "/leptos/LEPTOS_VERSION/gallery-leptos.js",
      binary: "/leptos/LEPTOS_VERSION/gallery-leptos_bg.wasm",
    },
    dioxus: {
      style: "/dioxus/DIOXUS_VERSION/tailwind.css",
      program: "/dioxus/DIOXUS_VERSION/gallery-dioxus.js",
      binary: "/dioxus/DIOXUS_VERSION/gallery-dioxus_bg.wasm",
    },
  };

  const readStored = (key) => {
    try {
      return window.localStorage.getItem(key);
    } catch (error) {
      return null;
    }
  };

  const store = (framework) => {
    try {
      if (framework === GPUI) {
        window.localStorage.setItem(CHOICE_KEY, GPUI);
        return;
      }
      window.localStorage.removeItem(CHOICE_KEY);
      window.localStorage.setItem(STORAGE_KEY, framework);
    } catch (error) {
    }
  };

  const takeAsked = () => {
    const address = new URL(window.location.href);
    const asked = address.searchParams.get(STORAGE_KEY);
    const isKnown = asked === GPUI || Object.hasOwn(builds, asked ?? "");
    if (!isKnown) {
      return null;
    }
    address.searchParams.delete(STORAGE_KEY);
    window.history.replaceState(null, "", address);
    store(asked);
    return asked;
  };

  const isRunning = (prerendered) => {
    const isOutside = (element) => !prerendered.contains(element);
    const headings = [...document.querySelectorAll("h1")];
    const parts = [
      ...document.querySelectorAll("[data-part-loading], [data-part-waiting]"),
    ];
    const isAwaited = (element) => {
      const isDrawn = element.getClientRects().length > 0;
      const { top, bottom } = element.getBoundingClientRect();
      const isOnScreen = top < window.innerHeight && bottom >= 0;
      return isDrawn && isOnScreen && isOutside(element);
    };
    return headings.some(isOutside) && !parts.some(isAwaited);
  };

  // The page that came in the file already played its entrance.
  const skipEntrances = () => {
    for (const animation of document.getAnimations()) {
      const { endTime } = animation.effect.getComputedTiming();
      if (Number.isFinite(endTime)) {
        animation.finish();
      }
    }
  };

  const handOver = () => {
    const prerendered = document.getElementById("prerendered");
    if (prerendered === null) {
      return;
    }
    if (!isRunning(prerendered)) {
      window.requestAnimationFrame(handOver);
      return;
    }
    prerendered.remove();
    skipEntrances();
  };

  const loadStyle = (href) =>
    new Promise((resolve) => {
      const link = document.createElement("link");
      link.rel = "stylesheet";
      link.href = href;
      link.addEventListener("load", resolve);
      link.addEventListener("error", resolve);
      document.head.append(link);
    });

  // GPUI draws no page of the site: it only changes the code that is shown.
  const asked = takeAsked();
  const build = builds[asked] ?? builds[readStored(STORAGE_KEY)] ?? builds.leptos;
  const styled = loadStyle(build.style);
  const loadedProgram = import(build.program);
  const binary = fetch(build.binary);

  // The file holds the page as Leptos shows it.
  const hidden = document.createElement("style");
  hidden.textContent = "#prerendered { visibility: hidden }";
  document.head.append(hidden);

  const markChoice = () => {
    if (readStored(CHOICE_KEY) !== GPUI) {
      return;
    }
    const tabs = document.querySelectorAll(
      '#prerendered [aria-label="Framework of the site"] [role=tab]',
    );
    for (const tab of tabs) {
      const isGpui = tab.textContent.trim() === "GPUI";
      tab.toggleAttribute("data-active", isGpui);
    }
  };

  // The file was written on a wide screen, where the tabs are wider.
  const placeIndicators = () => {
    const lists = document.querySelectorAll('#prerendered [data-slot="tabs-list"]');
    for (const list of lists) {
      const tab = list.querySelector("[role=tab][data-active]");
      const indicator = list.querySelector('[style*="--active-tab-width"]');
      if (tab !== null && indicator !== null) {
        indicator.style.setProperty("--active-tab-width", `${tab.offsetWidth}px`);
        indicator.style.setProperty("--active-tab-left", `${tab.offsetLeft}px`);
      }
    }
  };

  const showPrerendered = async () => {
    await styled;
    markChoice();
    placeIndicators();
    if (build === builds.leptos) {
      hidden.remove();
    }
  };

  const start = async () => {
    showPrerendered();
    const program = await loadedProgram;
    await styled;
    await program.default({ module_or_path: binary });
    handOver();
  };

  document.addEventListener("DOMContentLoaded", start);
}
