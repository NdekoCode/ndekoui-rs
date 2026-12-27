pub mod data;
pub mod dom;
pub mod model;
pub mod nav_rail;
pub mod now_playing;
pub mod pages;
pub mod parts;
pub mod side_panel;
pub mod sound;
pub mod store;
pub mod track_list;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::icons::{MenuIcon, PlaylistIcon, SearchIcon};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_region::LiveRegion;

use self::dom::{focus_later, has_command, hold_typing, key_of};
use self::model::{Panel, first_player};
use self::nav_rail::NavRail;
use self::now_playing::NowPlaying;
use self::pages::PageView;
use self::side_panel::SidePanel;
use self::sound::Sound;
use self::store::{Store, act};

const SHEETS_BELOW_REM: f64 = 56.0;

const TICK_MS: u64 = 500;

const TICK_SECONDS: f64 = 0.5;

const SEEK_STEP: f64 = 10.0;

const ROOT: &str = "bg-sidebar text-foreground @container h-dvh min-h-[40rem] w-full outline-none";

const MAIN: &str = "bg-background @4xl:hairline-ring @4xl:ring-border flex min-w-0 flex-1 flex-col overflow-clip @4xl:rounded-xl @4xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn press_shortcut(store: Store, key: &str) -> bool {
    match key {
        "k" => act(store, |player| player.toggle()),
        "j" => act(store, |player| player.seek(player.elapsed - SEEK_STEP)),
        "l" => act(store, |player| player.seek(player.elapsed + SEEK_STEP)),
        "n" => act(store, |player| player.next()),
        "p" => act(store, |player| player.previous()),
        "s" => act(store, |player| player.toggle_shuffle()),
        "m" => act(store, |player| player.is_muted = !player.is_muted),
        "/" => focus_later("[data-music-search]"),
        _ => return false,
    }
    true
}

fn inert_of(is_inert: bool) -> Option<bool> {
    is_inert.then_some(true)
}

#[component]
fn TopBar(store: Store, on_open_nav: EventHandler<()>, on_open_queue: EventHandler<()>) -> Element {
    let query = store.read().query.clone();
    let press = move |event: KeyboardEvent| {
        hold_typing(&event);
        if event.key() == Key::Escape {
            act(store, |player| player.query = String::new());
        }
    };
    rsx! {
        header { class: "flex shrink-0 items-center gap-2 px-3 pt-3 @4xl:px-4",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                class: "@4xl:hidden",
                aria_label: "Open the library",
                "data-sheet-open": "library",
                onclick: move |_| on_open_nav.call(()),
                MenuIcon {}
            }
            div { role: "search", class: "relative min-w-0 flex-1 @4xl:max-w-sm",
                SearchIcon { class: "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" }
                Input {
                    r#type: "search",
                    "data-music-search": "true",
                    aria_label: "Search songs, albums and artists",
                    placeholder: "Search your music",
                    class: "ps-8 pe-9",
                    value: query,
                    on_value_change: move |text: String| act(store, |player| player.query = text),
                    onkeydown: press,
                }
                Kbd { class: "pointer-events-none absolute top-1/2 right-2 -translate-y-1/2 @max-md:hidden", "/" }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                class: "@4xl:hidden",
                aria_label: "Open the queue and lyrics",
                "data-sheet-open": "queue",
                onclick: move |_| on_open_queue.call(()),
                PlaylistIcon {}
            }
        }
    }
}

#[component]
pub fn App01() -> Element {
    let store: Store = use_signal(first_player);
    let narrow = use_is_narrow(SHEETS_BELOW_REM);
    let mut is_queue_open = use_signal(|| false);
    let is_playing = use_memo(move || store.read().is_playing);
    let is_narrow = narrow.is_narrow();
    let is_nav_shown = is_narrow && store.read().is_nav_open;
    let is_queue_shown = is_narrow && is_queue_open();
    let is_behind = is_nav_shown || is_queue_shown;
    let panel = store.read().panel;
    let sheet_panel = panel.unwrap_or(Panel::Queue);
    let message = store.read().message.clone();

    use_cleanup_effect(move || {
        if !is_playing() {
            return;
        }
        let beat = move || act(store, |player| player.tick(TICK_SECONDS));
        let timer = start_interval(beat, TICK_MS);
        on_cleanup(move || timer.clear());
    });

    let press = move |event: KeyboardEvent| {
        if has_command(&event) {
            return;
        }
        let is_handled = press_shortcut(store, &key_of(&event));
        if is_handled {
            event.prevent_default();
        }
    };
    let open_nav = move |()| {
        act(store, |player| player.is_nav_open = true);
        focus_later("[data-sheet-close=\"library\"]");
    };
    let close_nav = move |()| {
        act(store, |player| player.is_nav_open = false);
        focus_later("[data-sheet-open=\"library\"]");
    };
    let open_queue = move |()| {
        is_queue_open.set(true);
        focus_later("[data-sheet-close=\"queue\"]");
    };
    let close_queue = move |()| {
        is_queue_open.set(false);
        focus_later("[data-sheet-open=\"queue\"]");
    };

    rsx! {
        div {
            class: ROOT,
            tabindex: "-1",
            "data-ndekoui-narrow": narrow.mark(),
            onmounted: move |event| narrow.on_mounted(event),
            onkeydown: press,
            div { class: "relative flex h-full flex-col overflow-hidden",
                div {
                    inert: inert_of(is_behind),
                    class: "flex min-h-0 flex-1 flex-col",
                    div { class: "flex min-h-0 flex-1 gap-2 @4xl:px-2 @4xl:pt-2",
                        aside { aria_label: "Library", class: "hidden w-56 shrink-0 @4xl:flex",
                            NavRail { store }
                        }
                        main { class: MAIN,
                            TopBar { store, on_open_nav: open_nav, on_open_queue: open_queue }
                            PageView { store }
                        }
                        if let Some(panel) = panel {
                            aside {
                                aria_label: "Queue and lyrics",
                                class: "hidden w-72 shrink-0 p-1 transition-opacity duration-200 @4xl:flex starting:opacity-0",
                                SidePanel { store, panel }
                            }
                        }
                    }
                    NowPlaying { store }
                }
                InlineSheet {
                    name: "library",
                    label: "Library",
                    close_label: "Close the library",
                    side: InlineSheetSide::Start,
                    is_open: is_nav_shown,
                    class: "@4xl:hidden",
                    panel_class: "bg-sidebar gap-1 p-3",
                    on_close: close_nav,
                    if is_narrow {
                        NavRail { store }
                    }
                }
                InlineSheet {
                    name: "queue",
                    label: "Queue and lyrics",
                    close_label: "Close the queue",
                    side: InlineSheetSide::Bottom,
                    is_open: is_queue_shown,
                    class: "@4xl:hidden",
                    panel_class: "bg-sidebar h-[80%] gap-1 p-3",
                    on_close: close_queue,
                    if is_narrow {
                        SidePanel { store, panel: sheet_panel }
                    }
                }
                Sound { store }
                LiveRegion { message }
            }
        }
    }
}
