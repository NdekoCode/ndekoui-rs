{
  const STORAGE_KEY = "framework";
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

  const readStored = () => {
    try {
      return window.localStorage.getItem(STORAGE_KEY);
    } catch (error) {
      return null;
    }
  };

  const store = (framework) => {
    try {
      window.localStorage.setItem(STORAGE_KEY, framework);
    } catch (error) {
    }
  };

  const takeAsked = () => {
    const address = new URL(window.location.href);
    const asked = address.searchParams.get(STORAGE_KEY);
    const isKnown = Object.hasOwn(builds, asked ?? "");
    if (!isKnown) {
      return null;
    }
    address.searchParams.delete(STORAGE_KEY);
    window.history.replaceState(null, "", address);
    store(asked);
    return asked;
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

  const chosen = takeAsked() ?? readStored();
  const build = builds[chosen] ?? builds.leptos;
  const styled = loadStyle(build.style);
  const loadedProgram = import(build.program);
  const binary = fetch(build.binary);

  const start = async () => {
    const program = await loadedProgram;
    await styled;
    await program.default({ module_or_path: binary });
  };

  document.addEventListener("DOMContentLoaded", start);
}
