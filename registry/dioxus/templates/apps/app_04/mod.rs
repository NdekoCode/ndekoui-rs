pub mod composer;
pub mod conversation;
pub mod data;
pub mod dom;
pub mod message_row;
pub mod model;
pub mod parts;
pub mod sidebar;
pub mod store;
pub mod thread_panel;
pub mod voice_bubble;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::XIcon;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::composer::close_thread;
use self::conversation::Conversation;
use self::dom::{focus_later, has_command};
use self::model::first_chat;
use self::sidebar::Sidebar;
use self::store::{Store, act};
use self::thread_panel::ThreadPanel;

const SHEETS_BELOW_REM: f64 = 56.0;

const TICK_MS: u64 = 250;

const TICK_SECONDS: f64 = 0.25;

const REPLY_MS: u64 = 2200;

const ROOT: &str =
    "bg-background text-foreground @container h-dvh min-h-[40rem] w-full outline-none";

fn shown_when(is_shown: bool) -> &'static str {
    if is_shown {
        return "flex";
    }
    "hidden"
}

fn inert_of(is_inert: bool) -> Option<bool> {
    is_inert.then_some(true)
}

fn press_shortcut(store: Store, key: &str, is_alt: bool) -> bool {
    match (key, is_alt) {
        ("ArrowUp", true) => act(store, |chat| chat.step_room(false)),
        ("ArrowDown", true) => act(store, |chat| chat.step_room(true)),
        ("/", false) => focus_later("[data-chat-search]"),
        _ => return false,
    }
    true
}

#[component]
pub fn App04() -> Element {
    let store: Store = use_signal(first_chat);
    let narrow = use_is_narrow(SHEETS_BELOW_REM);
    let is_ticking = use_memo(move || {
        let chat = store.read();
        chat.is_playing || chat.recording.is_some()
    });
    let awaited = use_memo(move || store.read().awaited);
    let is_narrow = narrow.is_narrow();
    let is_chatting = store.read().is_chatting;
    let thread = store.read().thread;
    let is_sheet_shown = is_narrow && is_chatting && thread.is_some();
    let message = store.read().message.clone();

    use_cleanup_effect(move || {
        if !is_ticking() {
            return;
        }
        let beat = move || act(store, |chat| chat.tick(TICK_SECONDS));
        let timer = start_interval(beat, TICK_MS);
        on_cleanup(move || timer.clear());
    });
    use_cleanup_effect(move || {
        if awaited().is_none() {
            return;
        }
        let receive = move || act(store, |chat| chat.receive());
        let timer = start_timeout(receive, REPLY_MS);
        on_cleanup(move || timer.clear());
    });

    let press = move |event: KeyboardEvent| {
        if has_command(&event) {
            return;
        }
        let is_alt = event.modifiers().alt();
        if press_shortcut(store, &event.key().to_string(), is_alt) {
            event.prevent_default();
        }
    };

    rsx! {
        div {
            class: ROOT,
            tabindex: "-1",
            "data-ndekoui-narrow": narrow.mark(),
            onmounted: move |event| narrow.on_mounted(event),
            onkeydown: press,
            div { class: "relative flex h-full overflow-hidden",
                div { inert: inert_of(is_sheet_shown), class: "flex min-w-0 flex-1",
                    aside {
                        aria_label: "Channels and people",
                        class: cn(&["bg-sidebar w-full shrink-0 @4xl:flex @4xl:w-60", shown_when(!is_chatting)]),
                        Sidebar { store }
                    }
                    main { class: cn(&["min-w-0 flex-1 flex-col @4xl:flex", shown_when(is_chatting)]),
                        Conversation { store }
                    }
                    if let Some(parent) = thread.filter(|_| !is_narrow) {
                        aside {
                            aria_label: "Thread",
                            class: "bg-foreground/[0.015] flex w-80 shrink-0 flex-col transition-opacity duration-200 starting:opacity-0 @max-4xl:hidden",
                            div { class: "flex h-14 shrink-0 items-center justify-between px-4",
                                h2 { class: "text-sm font-semibold", "Thread" }
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::IconSm,
                                    aria_label: "Close the thread",
                                    onclick: move |_| close_thread(store),
                                    XIcon {}
                                }
                            }
                            ThreadPanel { store, parent }
                        }
                    }
                }
                InlineSheet {
                    name: "thread",
                    label: "Thread",
                    close_label: "Close the thread",
                    side: InlineSheetSide::Bottom,
                    is_open: is_sheet_shown,
                    class: "@4xl:hidden",
                    panel_class: "bg-background h-[85%] p-1",
                    on_close: move |()| close_thread(store),
                    if let Some(parent) = thread.filter(|_| is_sheet_shown) {
                        ThreadPanel { store, parent }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
