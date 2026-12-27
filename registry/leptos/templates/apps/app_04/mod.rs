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

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::{start_interval, start_timeout};
use ndekoui_leptos::icons::XIcon;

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
fn ThreadAside(store: Store, parent: u32) -> impl IntoView {
    view! {
        <aside
            aria-label="Thread"
            class="bg-foreground/[0.015] flex w-80 shrink-0 flex-col transition-opacity duration-200 starting:opacity-0 @max-4xl:hidden"
        >
            <div class="flex h-14 shrink-0 items-center justify-between px-4">
                <h2 class="text-sm font-semibold">"Thread"</h2>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Close the thread"
                    on_click=move |_: ev::MouseEvent| close_thread(store)
                >
                    <XIcon />
                </Button>
            </div>
            <ThreadPanel store=store parent=parent />
        </aside>
    }
}

#[component]
pub fn App04() -> impl IntoView {
    let store: Store = RwSignal::new(first_chat());
    let node_ref = NodeRef::<Div>::new();
    let is_narrow = use_is_narrow(node_ref, SHEETS_BELOW_REM);
    let is_ticking =
        Memo::new(move |_| store.with(|chat| chat.is_playing || chat.recording.is_some()));
    let awaited = Memo::new(move |_| store.with(|chat| chat.awaited));
    let is_chatting = Memo::new(move |_| store.with(|chat| chat.is_chatting));
    let thread = Memo::new(move |_| store.with(|chat| chat.thread));
    let is_sheet_shown = Memo::new(move |_| {
        let has_thread = thread.get().is_some();
        is_narrow.get() && is_chatting.get() && has_thread
    });
    let message = Signal::derive(move || store.with(|chat| chat.message.clone()));

    Effect::new(move |_| {
        if !is_ticking.get() {
            return;
        }
        let beat = move || act(store, |chat| chat.tick(TICK_SECONDS));
        let timer = start_interval(beat, TICK_MS);
        on_cleanup(move || timer.clear());
    });
    Effect::new(move |_| {
        if awaited.get().is_none() {
            return;
        }
        let receive = move || act(store, |chat| chat.receive());
        let timer = start_timeout(receive, REPLY_MS);
        on_cleanup(move || timer.clear());
    });

    let press = move |event: ev::KeyboardEvent| {
        if has_command(&event) {
            return;
        }
        if press_shortcut(store, &event.key(), event.alt_key()) {
            event.prevent_default();
        }
    };
    let close_sheet = Callback::new(move |()| close_thread(store));
    let side_thread = move || {
        let parent = thread.get().filter(|_| !is_narrow.get())?;
        Some(view! { <ThreadAside store=store parent=parent /> })
    };
    let sheet_thread = move || {
        let parent = thread.get().filter(|_| is_sheet_shown.get())?;
        Some(view! { <ThreadPanel store=store parent=parent /> })
    };

    view! {
        <div node_ref=node_ref class=ROOT tabindex="-1" on:keydown=press>
            <div class="relative flex h-full overflow-hidden">
                <div inert=move || is_sheet_shown.get() class="flex min-w-0 flex-1">
                    <aside
                        aria-label="Channels and people"
                        class=move || {
                            cn(&[
                                "bg-sidebar w-full shrink-0 @4xl:flex @4xl:w-60",
                                shown_when(!is_chatting.get()),
                            ])
                        }
                    >
                        <Sidebar store=store />
                    </aside>
                    <main class=move || {
                        cn(&[
                            "min-w-0 flex-1 flex-col @4xl:flex",
                            shown_when(is_chatting.get()),
                        ])
                    }>
                        <Conversation store=store />
                    </main>
                    {side_thread}
                </div>
                <InlineSheet
                    name="thread"
                    label="Thread"
                    close_label="Close the thread"
                    side=InlineSheetSide::Bottom
                    is_open=is_sheet_shown
                    class="@4xl:hidden"
                    panel_class="bg-background h-[85%] p-1"
                    on_close=close_sheet
                >
                    {sheet_thread}
                </InlineSheet>
                <LiveRegion message=message />
            </div>
        </div>
    }
}
