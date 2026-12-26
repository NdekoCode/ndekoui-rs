use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{IconProps, MenuIcon};

use crate::components::ui::sidebar::use_sidebar;

use super::glyphs::icon_of;
use super::model::{PAGES, Page, Shell};
use super::top_bar::current_of;

const BAR: &str =
    "bg-card hairline-t border-border flex shrink-0 gap-1 px-2 pt-1 pb-2 @3xl/sidebar:hidden";

const ITEM: &str = "focus-visible:ring-ring/25 relative flex min-w-0 flex-1 cursor-pointer flex-col items-center gap-1 rounded-md py-1.5 text-xs font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-5";

const COUNT: &str = "bg-primary text-primary-foreground absolute top-0.5 left-1/2 ml-1.5 flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[10px] font-semibold tabular-nums";

fn ink_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-primary-ink";
    }
    "text-muted-foreground"
}

#[component]
pub fn BottomBar(shell: Signal<Shell>) -> Element {
    let mut shell = shell;
    let sidebar = use_sidebar();
    let current = shell.read().page;
    let left = shell.read().left_today();
    rsx! {
        nav { "aria-label": "Pages", class: BAR,
            for page in PAGES {
                button {
                    key: "{page.label()}",
                    r#type: "button",
                    "aria-current": current_of(page == current),
                    onclick: move |_| shell.write().open(page),
                    class: cn(&[ITEM, ink_of(page == current)]),
                    {icon_of(page)(IconProps::default())}
                    "{page.label()}"
                    if page == Page::Today && left > 0 {
                        span { class: COUNT, "{left}" }
                    }
                }
            }
            button {
                r#type: "button",
                aria_label: "Open the projects of this workspace",
                onclick: move |_| sidebar.open_sheet(),
                class: cn(&[ITEM, ink_of(false)]),
                MenuIcon {}
                "More"
            }
        }
    }
}
