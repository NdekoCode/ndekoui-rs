use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::IconProps;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::CompanyMark;

use super::data::{OWNER_NAME, SHOP_NAME};
use super::glyphs::icon_of_page;
use super::model::{PAGES, Page, Shop, Stage};

const SIDE_ROW: &str = "flex h-8 w-full cursor-pointer items-center gap-2.5 rounded-md px-2 text-start text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25 [&_svg]:size-4 [&_svg]:shrink-0";

const BOTTOM_ROW: &str = "flex min-w-0 flex-1 cursor-pointer flex-col items-center gap-1 rounded-md py-1.5 text-xs font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25 [&_svg]:size-5";

fn side_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.07] text-foreground";
    }
    "text-muted-foreground hover:bg-foreground/5 hover:text-foreground"
}

fn bottom_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-primary-ink";
    }
    "text-muted-foreground"
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

fn count_of(shop: &Shop, page: Page) -> Option<String> {
    let count = match page {
        Page::Orders => shop.count_in(Stage::New),
        Page::Products => shop.low_count(),
        Page::Customers => 0,
    };
    if count == 0 {
        return None;
    }
    Some(count.to_string())
}

#[component]
pub fn SideNavigation(shop: Signal<Shop>) -> Element {
    let mut shop = shop;
    let current = shop.read().page;
    rsx! {
        aside {
            "aria-label": "Shop",
            class: "hidden w-52 shrink-0 flex-col gap-4 p-3 @3xl:flex",
            div { class: "flex h-8 items-center gap-2 px-1.5",
                CompanyMark { seed: SHOP_NAME, class: "size-6 rounded-md" }
                span { class: "truncate text-[13px] font-semibold", "{SHOP_NAME}" }
            }
            nav { "aria-label": "Pages", class: "flex flex-col gap-0.5",
                for page in PAGES {
                    button {
                        key: "{page.label()}",
                        r#type: "button",
                        "aria-current": current_of(page == current),
                        onclick: move |_| shop.write().go_to(page),
                        class: cn(&[SIDE_ROW, side_look_of(page == current)]),
                        {icon_of_page(page)(IconProps::default())}
                        span { class: "min-w-0 flex-1 truncate", "{page.label()}" }
                        if let Some(count) = count_of(&shop.read(), page) {
                            span { class: "text-muted-foreground text-xs tabular-nums", "{count}" }
                        }
                    }
                }
            }
            div { class: "mt-auto flex items-center gap-2 px-1.5",
                Avatar { seed: OWNER_NAME, class: "size-7" }
                div { class: "flex min-w-0 flex-col leading-tight",
                    span { class: "truncate text-[13px] font-medium", "{OWNER_NAME}" }
                    span { class: "text-muted-foreground truncate text-xs", "Shop owner" }
                }
            }
        }
    }
}

#[component]
pub fn BottomNavigation(shop: Signal<Shop>) -> Element {
    let mut shop = shop;
    let current = shop.read().page;
    rsx! {
        nav {
            "aria-label": "Pages",
            class: "bg-card hairline-t border-border flex shrink-0 gap-1 px-2 pt-1 pb-2 @3xl:hidden",
            for page in PAGES {
                button {
                    key: "{page.label()}",
                    r#type: "button",
                    "aria-current": current_of(page == current),
                    onclick: move |_| shop.write().go_to(page),
                    class: cn(&[BOTTOM_ROW, bottom_look_of(page == current)]),
                    {icon_of_page(page)(IconProps::default())}
                    "{page.label()}"
                }
            }
        }
    }
}
