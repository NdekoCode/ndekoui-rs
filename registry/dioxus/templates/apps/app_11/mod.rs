pub mod data;
pub mod detail;
pub mod dom;
pub mod model;
pub mod picture;
pub mod picture_view;
pub mod prompt_bar;
pub mod settings_panel;
pub mod shelves;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};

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

fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

#[component]
fn Stage(studio: Signal<Studio>) -> Element {
    let shelf = studio.read().shelf;
    let is_detail_open = studio.read().open.is_some();
    if is_detail_open {
        return rsx! {
            Viewer { studio }
        };
    }
    match shelf {
        Shelf::Generations => rsx! {
            Generations { studio }
        },
        Shelf::Collection => rsx! {
            Collection { studio }
        },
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
pub fn App11() -> Element {
    let mut studio = use_signal(Studio::new);
    let is_running = use_memo(move || studio.read().is_running());
    let shelf = studio.read().shelf;
    let is_settings_open = studio.read().is_settings_open;
    let is_detail_open = studio.read().open.is_some();
    let message = studio.read().spoken.clone();

    use_cleanup_effect(move || {
        if !is_running() {
            return;
        }
        let timer = start_interval(move || studio.write().beat(), BEAT_MS);
        on_cleanup(move || timer.clear());
    });

    let mut last = use_signal(|| place_of(&studio.peek()));
    let mut keep = move || {
        let now = place_of(&studio.peek());
        let before = last.replace(now);
        keep_focus(landings_of(before, now));
    };
    let handle_keys = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        if is_escape {
            studio.write().close();
            keep();
        }
    };

    rsx! {
        div {
            tabindex: "-1",
            onclick: move |_| keep(),
            onkeydown: handle_keys,
            class: "outline-none bg-background text-foreground @container h-dvh min-h-[40rem] w-full overflow-hidden",
            div { class: "relative flex h-full overflow-hidden",
                div { inert: inert_of(is_settings_open), class: "flex min-w-0 flex-1",
                    aside { "aria-label": "Settings", class: "bg-sidebar hidden w-64 shrink-0 overflow-y-auto @4xl:block",
                        SettingsPanel { studio }
                    }
                    div { class: "relative flex min-w-0 flex-1 flex-col",
                        header { class: "flex h-14 shrink-0 items-center gap-3 px-4",
                            CompanyMark { seed: STUDIO_NAME, class: "size-6 rounded-md" }
                            h1 { class: "text-sm font-semibold", "{STUDIO_NAME}" }
                            Badge { variant: BadgeVariant::Secondary, class: "hidden @xl:inline-flex", "Generated patterns" }
                            Segments {
                                label: "Shelf",
                                value: shelf.label(),
                                segments: shelf_segments(),
                                on_value_change: move |label: String| studio.write().show_shelf(&label),
                                class: "ms-auto",
                            }
                        }
                        main { tabindex: "-1", class: "outline-none @container min-h-0 flex-1 overflow-y-auto px-4 pt-2 pb-48",
                            Stage { studio }
                        }
                        if !is_detail_open {
                            div { class: "pointer-events-none absolute inset-x-0 bottom-0 px-4 pb-4 *:pointer-events-auto",
                                PromptBar { studio }
                            }
                        }
                    }
                }
                InlineSheet {
                    name: "settings",
                    label: "Settings",
                    close_label: "Close the settings",
                    side: InlineSheetSide::Bottom,
                    is_open: is_settings_open,
                    class: "@4xl:hidden",
                    panel_class: "max-h-[calc(100%-1rem)] overflow-y-auto",
                    on_close: move |()| studio.write().is_settings_open = false,
                    SettingsPanel { studio }
                }
                LiveRegion { message }
            }
        }
    }
}
