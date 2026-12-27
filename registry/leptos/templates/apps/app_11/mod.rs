pub mod data;
pub mod detail;
pub mod dom;
pub mod model;
pub mod picture;
pub mod picture_view;
pub mod prompt_bar;
pub mod settings_panel;
pub mod shelves;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_interval;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::data::STUDIO_NAME;
use self::detail::Viewer;
use self::dom::keep_focus;
use self::model::{SHELVES, Shelf, Studio};
use self::prompt_bar::PromptBar;
use self::settings_panel::SettingsPanel;
use self::shelves::{Collection, Generations};

const BEAT_MS: u64 = 110;

fn shelf_segments() -> Vec<Segment> {
    let shelves = SHELVES.into_iter();
    let segments = shelves.map(|shelf| Segment::new(shelf.label(), shelf.label()));
    segments.collect()
}

#[component]
fn Stage(studio: RwSignal<Studio>) -> impl IntoView {
    let shelf = Memo::new(move |_| studio.with(|studio| studio.shelf));
    let is_detail_open = Memo::new(move |_| studio.with(|studio| studio.open.is_some()));
    move || {
        if is_detail_open.get() {
            return view! { <Viewer studio=studio /> }.into_any();
        }
        match shelf.get() {
            Shelf::Generations => view! { <Generations studio=studio /> }.into_any(),
            Shelf::Collection => view! { <Collection studio=studio /> }.into_any(),
        }
    }
}

#[derive(Clone, Copy)]
struct Place {
    picture: Option<u32>,
    is_settings_open: bool,
}

fn place_of(studio: &Studio) -> Place {
    Place {
        picture: studio.open,
        is_settings_open: studio.is_settings_open,
    }
}

fn landings_of(before: Place, now: Place) -> Vec<String> {
    let mut landings = Vec::new();
    if now.is_settings_open {
        landings.push("[data-sheet-close='settings']".to_string());
    }
    if before.is_settings_open {
        landings.push("button[aria-label='Settings']".to_string());
    }
    if now.picture.is_some() {
        landings.push("section[aria-label='Picture']".to_string());
    }
    if let Some(id) = before.picture {
        landings.push(format!("[data-picture='{id}']"));
    }
    landings
}

#[component]
pub fn App11() -> impl IntoView {
    let studio = RwSignal::new(Studio::new());
    let is_running = Memo::new(move |_| studio.with(Studio::is_running));
    let shelf = Signal::derive(move || studio.with(|studio| studio.shelf.label().to_string()));
    let segments = Signal::derive(shelf_segments);
    let is_settings_open = Signal::derive(move || studio.with(|studio| studio.is_settings_open));
    let is_detail_open = Memo::new(move |_| studio.with(|studio| studio.open.is_some()));
    let message = Memo::new(move |_| studio.with(|studio| studio.spoken.clone()));

    Effect::new(move |_| {
        if !is_running.get() {
            return;
        }
        let timer = start_interval(move || studio.update(Studio::beat), BEAT_MS);
        on_cleanup(move || timer.clear());
    });

    let last = StoredValue::new(studio.with_untracked(place_of));
    let keep = move || {
        let now = studio.with_untracked(place_of);
        let before = last.get_value();
        last.set_value(now);
        keep_focus(landings_of(before, now));
    };
    let handle_keys = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        if is_escape {
            studio.update(Studio::close);
            keep();
        }
    };
    let change_shelf = Callback::new(move |label: String| {
        studio.update(|studio| studio.show_shelf(&label));
    });
    let close_settings = Callback::new(move |()| {
        studio.update(|studio| studio.is_settings_open = false);
    });

    view! {
        <div
            tabindex="-1"
            on:click=move |_| keep()
            on:keydown=handle_keys
            class="outline-none bg-background text-foreground @container h-dvh min-h-[40rem] w-full overflow-hidden"
        >
            <div class="relative flex h-full overflow-hidden">
                <div inert=move || is_settings_open.get() class="flex min-w-0 flex-1">
                    <aside
                        aria-label="Settings"
                        class="bg-sidebar hidden w-64 shrink-0 overflow-y-auto @4xl:block"
                    >
                        <SettingsPanel studio=studio />
                    </aside>
                    <div class="relative flex min-w-0 flex-1 flex-col">
                        <header class="flex h-14 shrink-0 items-center gap-3 px-4">
                            <CompanyMark seed=STUDIO_NAME class="size-6 rounded-md" />
                            <h1 class="text-sm font-semibold">{STUDIO_NAME}</h1>
                            <Badge
                                variant=BadgeVariant::Secondary
                                class="hidden @xl:inline-flex"
                            >
                                "Generated patterns"
                            </Badge>
                            <Segments
                                label="Shelf"
                                value=shelf
                                segments=segments
                                on_value_change=change_shelf
                                class="ms-auto"
                            />
                        </header>
                        <main tabindex="-1" class="outline-none @container min-h-0 flex-1 overflow-y-auto px-4 pt-2 pb-48">
                            <Stage studio=studio />
                        </main>
                        <Show when=move || !is_detail_open.get()>
                            <div class="pointer-events-none absolute inset-x-0 bottom-0 px-4 pb-4 *:pointer-events-auto">
                                <PromptBar studio=studio />
                            </div>
                        </Show>
                    </div>
                </div>
                <InlineSheet
                    name="settings"
                    label="Settings"
                    close_label="Close the settings"
                    side=InlineSheetSide::Bottom
                    is_open=is_settings_open
                    class="@4xl:hidden"
                    panel_class="max-h-[calc(100%-1rem)] overflow-y-auto"
                    on_close=close_settings
                >
                    <SettingsPanel studio=studio />
                </InlineSheet>
                <LiveRegion message=message />
            </div>
        </div>
    }
}
