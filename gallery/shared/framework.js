{
  const STORAGE_KEY = "framework";
  const builds = {
    leptos: { style: "/leptos/main.css", program: "/leptos/gallery-leptos.js" },
    dioxus: { style: "/dioxus/tailwind.css", program: "/dioxus/gallery-dioxus.js" },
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

  const start = async () => {
    const chosen = takeAsked() ?? readStored();
    const build = builds[chosen] ?? builds.leptos;
    const styled = loadStyle(build.style);
    const program = await import(build.program);
    await styled;
    await program.default();
  };

  document.addEventListener("DOMContentLoaded", start);
}
