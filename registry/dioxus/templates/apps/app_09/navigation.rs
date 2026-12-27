use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ExchangeIcon, HistoryIcon, HomeIcon, Icon, IconProps, QrCodeIcon, SendIcon, SettingsIcon,
};

use crate::components::ui::company_mark::CompanyMark;

use super::data::WALLET_NAME;
use super::model::{PAGES, Page, Wallet};

const RAIL_ITEM: &str = "flex w-full cursor-pointer flex-col items-center gap-1 rounded-lg py-2 text-xs font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25 [&_svg]:size-5";

const BAR_ITEM: &str = "flex min-w-0 flex-1 cursor-pointer flex-col items-center gap-1 rounded-lg py-1.5 text-xs font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25 [&_svg]:size-5";

fn icon_of(page: Page) -> Icon {
    match page {
        Page::Home => HomeIcon,
        Page::Send => SendIcon,
        Page::Swap => ExchangeIcon,
        Page::Receive => QrCodeIcon,
        Page::Activity => HistoryIcon,
        Page::Settings => SettingsIcon,
    }
}

fn rail_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-primary/10 text-primary-ink";
    }
    "text-muted-foreground hover:bg-foreground/5 hover:text-foreground"
}

fn bar_look_of(is_active: bool) -> &'static str {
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

#[component]
pub fn Rail(wallet: Signal<Wallet>) -> Element {
    let mut wallet = wallet;
    let current = wallet.read().page;
    rsx! {
        nav {
            "aria-label": "Pages",
            class: "hidden w-20 shrink-0 flex-col items-center gap-1 p-2 @3xl:flex",
            CompanyMark { seed: WALLET_NAME, class: "mt-1 mb-4 size-8 rounded-lg" }
            for page in PAGES {
                button {
                    key: "{page.label()}",
                    r#type: "button",
                    "aria-current": current_of(page == current),
                    onclick: move |_| wallet.write().go_to(page),
                    class: cn(&[RAIL_ITEM, rail_look_of(page == current)]),
                    {icon_of(page)(IconProps::default())}
                    "{page.label()}"
                }
            }
        }
    }
}

#[component]
pub fn BottomBar(wallet: Signal<Wallet>) -> Element {
    let mut wallet = wallet;
    let current = wallet.read().page;
    rsx! {
        nav {
            "aria-label": "Pages",
            class: "bg-card hairline-t border-border flex shrink-0 px-1 pt-1 pb-2 @3xl:hidden",
            for page in PAGES {
                button {
                    key: "{page.label()}",
                    r#type: "button",
                    "aria-current": current_of(page == current),
                    onclick: move |_| wallet.write().go_to(page),
                    class: cn(&[BAR_ITEM, bar_look_of(page == current)]),
                    {icon_of(page)(IconProps::default())}
                    "{page.label()}"
                }
            }
        }
    }
}
