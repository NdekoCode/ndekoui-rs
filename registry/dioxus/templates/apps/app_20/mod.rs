pub mod check_ins;
pub mod data;
pub mod entry_card;
pub mod glyphs;
pub mod goals;
pub mod model;
pub mod trends;
pub mod view_bar;
pub mod week_strip;

use dioxus::prelude::*;

use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::check_ins::CheckIns;
use self::entry_card::EntryCard;
use self::goals::Goals;
use self::model::{Journal, VIEWS, View};
use self::trends::Trends;
use self::view_bar::ViewBar;
use self::week_strip::WeekStrip;

fn view_segments() -> Vec<Segment> {
    let labels = VIEWS.into_iter().map(View::label);
    labels.map(|label| Segment::new(label, label)).collect()
}

fn view_named(label: &str) -> View {
    let mut views = VIEWS.into_iter();
    let found = views.find(|view| view.label() == label);
    found.unwrap_or(View::Today)
}

fn act_on_key(event: &KeyboardEvent, mut journal: Signal<Journal>) {
    let modifiers = event.modifiers();
    let is_command = modifiers.ctrl() || modifiers.meta();
    if is_command {
        return;
    }
    journal.write().press_key(&event.key().to_string());
}

#[component]
pub fn App20() -> Element {
    let mut journal = use_signal(Journal::new);
    let view = journal.read().view;
    let title = journal.read().day_title();
    let message = journal.read().spoken.clone();
    rsx! {
        div {
            tabindex: "-1",
            onkeydown: move |event: KeyboardEvent| act_on_key(&event, journal),
            class: "bg-sidebar text-foreground @container flex h-dvh min-h-[40rem] w-full flex-col overflow-hidden outline-none",
            div { class: "min-h-0 flex-1 overflow-y-auto",
                div { class: "mx-auto flex max-w-5xl flex-col gap-4 px-3 py-4 @3xl:gap-6 @3xl:px-6 @3xl:py-6",
                    header { class: "flex items-center justify-between gap-4 px-1",
                        div { class: "min-w-0",
                            h1 { class: "truncate text-xl font-semibold", "{title}" }
                            p { class: "text-muted-foreground text-xs", "Daily journal, illustrative entries" }
                        }
                        Segments {
                            label: "View",
                            value: view.label(),
                            segments: view_segments(),
                            on_value_change: move |label: String| journal.write().view = view_named(&label),
                            class: "hidden @3xl:inline-flex",
                        }
                    }
                    match view {
                        View::Today => rsx! {
                            WeekStrip { journal }
                            div { class: "grid items-start gap-3 @4xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]",
                                CheckIns { journal }
                                EntryCard { journal }
                            }
                        },
                        View::Trends => rsx! {
                            Trends { journal }
                        },
                        View::Goals => rsx! {
                            Goals { journal }
                        },
                    }
                }
            }
            ViewBar { journal }
            LiveRegion { message }
        }
    }
}
