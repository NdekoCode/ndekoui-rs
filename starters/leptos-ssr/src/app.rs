use leptos::prelude::*;

/// Follows the system's light or dark setting, as ndekoui's site does. It runs
/// in the head, before the page shows, so the page never flashes the other
/// theme.
const THEME_SCRIPT: &str = r#"{
  const darkQuery = window.matchMedia("(prefers-color-scheme: dark)");
  const applyScheme = () => {
    const isDark = darkQuery.matches;
    const root = document.documentElement;
    root.classList.toggle("dark", isDark);
    let scheme = "light";
    if (isDark) {
      scheme = "dark";
    }
    root.style.colorScheme = scheme;
  };
  applyScheme();
  darkQuery.addEventListener("change", applyScheme);
}"#;

/// The page the server sends. The browser takes over the `App` in its body.
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <title>"leptos-ssr"</title>
                <script inner_html=THEME_SCRIPT></script>
                <link rel="stylesheet" href="/pkg/leptos-ssr.css" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    view! {
        <main class="flex min-h-dvh flex-col items-center justify-center gap-2 p-6 text-center">
            <h1 class="text-2xl font-semibold text-balance sm:text-3xl">
                "Ready for ndekoui components"
            </h1>
            <p class="text-muted-foreground text-[13px] text-pretty">
                "Add one with "
                <code class="text-foreground font-mono">"cargo ndekoui add button"</code>
            </p>
        </main>
    }
}
