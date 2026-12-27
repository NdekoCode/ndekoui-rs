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

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::icons::{MenuIcon, PlaylistIcon, SearchIcon};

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

#[component]
fn TopBar(
    store: Store,
    #[prop(into)] on_open_nav: Callback<()>,
    #[prop(into)] on_open_queue: Callback<()>,
) -> impl IntoView {
    let query = Signal::derive(move || store.with(|player| player.query.clone()));
    let press = move |event: ev::KeyboardEvent| {
        hold_typing(&event);
        if event.key() == "Escape" {
            act(store, |player| player.query = String::new());
        }
    };
    view! {
        <header class="flex shrink-0 items-center gap-2 px-3 pt-3 @4xl:px-4">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                class="@4xl:hidden"
                attr:aria-label="Open the library"
                attr:data-sheet-open="library"
                on_click=move |_: ev::MouseEvent| on_open_nav.run(())
            >
                <MenuIcon />
            </Button>
            <div role="search" class="relative min-w-0 flex-1 @4xl:max-w-sm">
                <SearchIcon class="text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" />
                <Input
                    attr:r#type="search"
                    attr:data-music-search="true"
                    attr:aria-label="Search songs, albums and artists"
                    attr:placeholder="Search your music"
                    class="ps-8 pe-9"
                    value=query
                    on_value_change=move |text: String| act(store, |player| player.query = text)
                    on:keydown=press
                />
                <Kbd class="pointer-events-none absolute top-1/2 right-2 -translate-y-1/2 @max-md:hidden">
                    "/"
                </Kbd>
            </div>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                class="@4xl:hidden"
                attr:aria-label="Open the queue and lyrics"
                attr:data-sheet-open="queue"
                on_click=move |_: ev::MouseEvent| on_open_queue.run(())
            >
                <PlaylistIcon />
            </Button>
        </header>
    }
}

#[component]
pub fn App01() -> impl IntoView {
    let store: Store = RwSignal::new(first_player());
    let node_ref = NodeRef::<Div>::new();
    let is_narrow = use_is_narrow(node_ref, SHEETS_BELOW_REM);
    let is_queue_open = RwSignal::new(false);
    let is_playing = Memo::new(move |_| store.with(|player| player.is_playing));
    let is_nav_open = Memo::new(move |_| store.with(|player| player.is_nav_open));
    let is_nav_shown = Signal::derive(move || is_narrow.get() && is_nav_open.get());
    let is_queue_shown = Signal::derive(move || is_narrow.get() && is_queue_open.get());
    let is_behind = move || is_nav_shown.get() || is_queue_shown.get();
    let panel = Memo::new(move |_| store.with(|player| player.panel));
    let has_panel = Memo::new(move |_| panel.get().is_some());
    let shown_panel = Signal::derive(move || panel.get().unwrap_or(Panel::Queue));
    let message = Signal::derive(move || store.with(|player| player.message.clone()));

    Effect::new(move |_| {
        if !is_playing.get() {
            return;
        }
        let beat = move || act(store, |player| player.tick(TICK_SECONDS));
        let timer = start_interval(beat, TICK_MS);
        on_cleanup(move || timer.clear());
    });

    let press = move |event: ev::KeyboardEvent| {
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
    let close_nav = Callback::new(move |()| {
        act(store, |player| player.is_nav_open = false);
        focus_later("[data-sheet-open=\"library\"]");
    });
    let open_queue = move |()| {
        is_queue_open.set(true);
        focus_later("[data-sheet-close=\"queue\"]");
    };
    let close_queue = Callback::new(move |()| {
        is_queue_open.set(false);
        focus_later("[data-sheet-open=\"queue\"]");
    });

    view! {
        <div node_ref=node_ref class=ROOT tabindex="-1" on:keydown=press>
            <div class="relative flex h-full flex-col overflow-hidden">
                <div inert=is_behind class="flex min-h-0 flex-1 flex-col">
                    <div class="flex min-h-0 flex-1 gap-2 @4xl:px-2 @4xl:pt-2">
                        <aside aria-label="Library" class="hidden w-56 shrink-0 @4xl:flex">
                            <NavRail store=store />
                        </aside>
                        <main class=MAIN>
                            <TopBar store=store on_open_nav=open_nav on_open_queue=open_queue />
                            <PageView store=store />
                        </main>
                        <Show when=move || has_panel.get()>
                            <aside
                                aria-label="Queue and lyrics"
                                class="hidden w-72 shrink-0 p-1 transition-opacity duration-200 @4xl:flex starting:opacity-0"
                            >
                                <SidePanel store=store panel=shown_panel />
                            </aside>
                        </Show>
                    </div>
                    <NowPlaying store=store />
                </div>
                <InlineSheet
                    name="library"
                    label="Library"
                    close_label="Close the library"
                    side=InlineSheetSide::Start
                    is_open=is_nav_shown
                    class="@4xl:hidden"
                    panel_class="bg-sidebar gap-1 p-3"
                    on_close=close_nav
                >
                    <Show when=move || is_narrow.get()>
                        <NavRail store=store />
                    </Show>
                </InlineSheet>
                <InlineSheet
                    name="queue"
                    label="Queue and lyrics"
                    close_label="Close the queue"
                    side=InlineSheetSide::Bottom
                    is_open=is_queue_shown
                    class="@4xl:hidden"
                    panel_class="bg-sidebar h-[80%] gap-1 p-3"
                    on_close=close_queue
                >
                    <Show when=move || is_narrow.get()>
                        <SidePanel store=store panel=shown_panel />
                    </Show>
                </InlineSheet>
                <Sound store=store />
                <LiveRegion message=message />
            </div>
        </div>
    }
}
