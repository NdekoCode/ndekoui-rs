pub mod data;
pub mod glyphs;
pub mod model;
pub mod navigation;
pub mod search;
pub mod shortcut;
pub mod top_bar;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronRightIcon, IconProps};

use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{SidebarInset, SidebarProvider};

use self::data::{Line, Page};
use self::glyphs::icon_of;
use self::model::{Shell, children_of};
use self::navigation::Navigation;
use self::search::Search;
use self::shortcut::use_search_shortcut;
use self::top_bar::TopBar;

const TILE: &str = "bg-foreground/[0.03] hover:bg-foreground/[0.06] focus-visible:ring-ring/25 flex cursor-pointer items-center gap-3 rounded-lg p-3 text-left outline-none transition-[background-color,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.99] motion-reduce:transition-none";

const ICON: &str = "keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg [&_svg]:size-4";

#[component]
fn PageTile(page: &'static Page, shell: Signal<Shell>) -> Element {
    let mut shell = shell;
    rsx! {
        button {
            r#type: "button",
            class: TILE,
            onclick: move |_| shell.write().open(page.id),
            span { "aria-hidden": "true", class: ICON, {icon_of(page.id)(IconProps::default())} }
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "truncate text-[13px] font-medium", "{page.label}" }
                span { class: "text-muted-foreground truncate text-xs", "{page.summary}" }
            }
            ChevronRightIcon { class: "text-muted-foreground size-4 shrink-0" }
        }
    }
}

#[component]
fn LineRow(line: &'static Line) -> Element {
    rsx! {
        li { class: "flex items-center gap-3 rounded-lg px-3 py-2.5 odd:bg-foreground/[0.025]",
            div { class: "min-w-0 flex-1",
                p { class: "truncate text-[13px] font-medium", "{line.title}" }
                p { class: "text-muted-foreground truncate text-xs", "{line.hint}" }
            }
            span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{line.meta}" }
        }
    }
}

#[component]
fn PageBody(page: &'static Page, shell: Signal<Shell>) -> Element {
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-5 px-5 pt-6 pb-10 transition-opacity duration-200 starting:opacity-0",
            div { class: "flex flex-col gap-1",
                h1 { class: "text-xl font-semibold text-balance", "{page.label}" }
                p { class: "text-muted-foreground text-[13px]", "{page.summary}" }
            }
            div { class: "grid gap-2 sm:grid-cols-2",
                for child in children_of(page.id) {
                    PageTile { key: "{child.id}", page: child, shell }
                }
            }
            ul { class: "flex flex-col",
                for line in page.lines.iter() {
                    LineRow { key: "{line.title}", line }
                }
            }
        }
    }
}

#[component]
pub fn AppShells05() -> Element {
    let mut shell = use_signal(Shell::new);
    let page = shell.read().page();
    let message = shell.read().spoken.clone();
    let toggle_search = use_callback(move |()| shell.write().toggle_search());
    use_search_shortcut(toggle_search);
    rsx! {
        div { class: "bg-sidebar text-foreground h-dvh w-full overflow-hidden",
            SidebarProvider { class: "h-full",
                Navigation { shell }
                SidebarInset {
                    TopBar { shell }
                    main { class: "min-h-0 flex-1 overflow-y-auto",
                        for shown in std::iter::once(page) {
                            PageBody { key: "{shown.id}", page: shown, shell }
                        }
                    }
                }
            }
            Search { shell }
            LiveRegion { message }
        }
    }
}
