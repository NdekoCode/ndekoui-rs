pub mod activity;
pub mod choice_menu;
pub mod data;
pub mod dom;
pub mod format;
pub mod geometry;
pub mod home;
pub mod model;
pub mod navigation;
pub mod parts;
pub mod receive;
pub mod send;
pub mod settings;
pub mod swap;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};

use crate::components::ui::live_region::LiveRegion;

use self::activity::{ActivityPage, RecentAside};
use self::dom::keep_focus;
use self::home::HomePage;
use self::model::{Page, Wallet};
use self::navigation::{BottomBar, Rail};
use self::receive::ReceivePage;
use self::send::SendPage;
use self::settings::SettingsPage;
use self::swap::SwapPage;

const SETTLE_MS: u64 = 3_200;

#[component]
pub fn App09() -> Element {
    let mut wallet = use_signal(Wallet::new);
    let page = wallet.read().page;
    let message = wallet.read().spoken.clone();
    let pending = use_memo(move || wallet.read().pending_count());

    use_cleanup_effect(move || {
        if pending() == 0 {
            return;
        }
        let timer = start_timeout(move || wallet.write().settle(), SETTLE_MS);
        on_cleanup(move || timer.clear());
    });

    rsx! {
        div {
            tabindex: "-1",
            onclick: move |_| keep_focus(Vec::new()),
            class: "outline-none bg-background text-foreground @container h-dvh min-h-[40rem] w-full overflow-hidden",
            div { class: "flex h-full flex-col @3xl:flex-row",
                Rail { wallet }
                main { tabindex: "-1", class: "outline-none min-h-0 min-w-0 flex-1 overflow-y-auto",
                    div { class: "mx-auto flex w-full max-w-xl flex-col gap-4 px-4 py-6",
                        match page {
                            Page::Home => rsx! {
                                HomePage { wallet }
                            },
                            Page::Send => rsx! {
                                SendPage { wallet }
                            },
                            Page::Swap => rsx! {
                                SwapPage { wallet }
                            },
                            Page::Receive => rsx! {
                                ReceivePage { wallet }
                            },
                            Page::Activity => rsx! {
                                ActivityPage { wallet }
                            },
                            Page::Settings => rsx! {
                                SettingsPage { wallet }
                            },
                        }
                        p { class: "text-muted-foreground text-center text-xs",
                            "Fictional tokens and illustrative prices."
                        }
                    }
                }
                RecentAside { wallet }
                BottomBar { wallet }
                LiveRegion { message }
            }
        }
    }
}
