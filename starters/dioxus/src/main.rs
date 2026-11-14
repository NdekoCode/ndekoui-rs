//! A Dioxus app for the web, desktop and mobile, with Tailwind 4 and the
//! ndekoui theme.

use dioxus::prelude::*;

/// The stylesheet dx writes from `tailwind.css` on each build. The starter
/// keeps an empty one, so the app compiles before the first build.
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

/// Follows the system's light or dark setting, as ndekoui's site does.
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

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Stylesheet { href: TAILWIND_CSS }
        document::Script { "{THEME_SCRIPT}" }
        main { class: "flex min-h-dvh flex-col items-center justify-center gap-2 p-6 text-center",
            h1 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                "Ready for ndekoui components"
            }
            p { class: "text-muted-foreground text-[13px] text-pretty",
                "Add one with "
                code { class: "text-foreground font-mono", "cargo ndekoui add button" }
            }
        }
    }
}
