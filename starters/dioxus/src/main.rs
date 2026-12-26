use dioxus::prelude::*;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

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
