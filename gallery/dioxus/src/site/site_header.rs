use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{GithubIcon, StarIcon};

use super::framework_switch::FrameworkSwitch;
use super::logo::NdekoUiLogo;
use super::navigation::REPOSITORY_URL;
use super::page_events::use_page_events;
use super::section_menu::SectionMenu;
use super::section_navigation::SectionNavigation;
use super::site_search::SiteSearch;
use super::theme_toggle::ThemeToggle;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::path_of;

const BAR: &str =
    "sticky top-0 z-40 transition-[background-color,box-shadow,backdrop-filter] duration-200";

const SCROLLED_BAR: &str = "bg-background/80 shadow-[0_1px_0_var(--border)] backdrop-blur-md";

const ROW: &str =
    "mx-auto flex h-16 w-full items-center gap-4 px-4 md:grid md:grid-cols-[1fr_auto_1fr]";

const SCROLL_WATCH: &str = r#"
const scrolledAfterPx = 8;
const hasLeftTop = () => window.scrollY > scrolledAfterPx;
let isScrolled = hasLeftTop();
dioxus.send(isScrolled);
const readScroll = () => {
  const hasScrolled = hasLeftTop();
  if (hasScrolled === isScrolled) {
    return;
  }
  isScrolled = hasScrolled;
  dioxus.send(isScrolled);
};
window.addEventListener("scroll", readScroll, { passive: true });
await dioxus.recv();
window.removeEventListener("scroll", readScroll);
"#;

fn bar_class_of(is_scrolled: bool) -> String {
    if is_scrolled {
        return cn(&[BAR, SCROLLED_BAR]);
    }
    BAR.to_string()
}

fn container_width_of(is_wide: bool) -> &'static str {
    if is_wide {
        return "max-w-7xl md:px-8";
    }
    "max-w-6xl md:px-6"
}

#[component]
fn GithubStarLink() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Sm,
            class: "hidden rounded-full lg:inline-flex",
            href: REPOSITORY_URL,
            "aria-label": "Star ndekoui-rs on GitHub",
            GithubIcon {}
            "Star"
            StarIcon { class: "text-muted-foreground" }
        }
    }
}

#[component]
pub fn SiteHeader(#[props(default)] is_wide: bool) -> Element {
    let mut is_scrolled = use_signal(|| false);
    let follow_scroll = move |has_scrolled: bool| is_scrolled.set(has_scrolled);
    use_page_events(SCROLL_WATCH, follow_scroll);
    let bar_class = bar_class_of(is_scrolled());
    let row_class = cn(&[ROW, container_width_of(is_wide)]);
    let route = history().current_route();
    let path = path_of(&route);
    rsx! {
        header { "data-scrolled": "{is_scrolled}", class: "{bar_class}",
            div { class: "{row_class}",
                SectionNavigation { path }
                div { class: "flex items-center gap-3 md:gap-2 lg:gap-3",
                    a {
                        href: "/",
                        class: "focus-visible:ring-ring/25 flex w-fit items-center gap-2.5 rounded-lg text-[15px] font-semibold outline-none focus-visible:ring-[3px]",
                        NdekoUiLogo { class: "size-7" }
                        span { class: "max-[22.5rem]:sr-only md:max-lg:sr-only", "ndekoui" }
                    }
                    FrameworkSwitch {}
                }
                div { class: "ml-auto flex items-center gap-1 md:justify-self-end",
                    SiteSearch {}
                    SectionMenu { path }
                    ThemeToggle {}
                    GithubStarLink {}
                }
            }
        }
    }
}
