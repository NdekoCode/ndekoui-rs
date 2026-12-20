use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleCheckIcon, LoaderIcon, UndoIcon};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::letter_tile::LetterTile;

use super::ask::{guest_names_of, request_line_of};
use super::data::{EXAMPLES, day_of, time_range_of};
use super::find::{Slot, Suggestion};
use super::session::{Booking, Search, SearchStatus, calendars_word_of, slot_line_of};

/// Each time offered arrives a little after the one ranked above it. The
/// wait is on the fade only: the tint that answers the pointer never waits.
const ARRIVAL_DELAY: [&str; 3] = ["delay-0", "delay-[0ms,75ms]", "delay-[0ms,150ms]"];

const ROW: &str = "flex items-center gap-2.5 rounded-lg p-2 transition-[background-color,opacity] duration-[150ms,300ms] starting:opacity-0";

const EXAMPLE: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.05] w-full cursor-pointer rounded-lg px-2.5 py-2 text-start text-[13px] leading-5 text-pretty transition-colors duration-150 outline-none focus-visible:ring-[3px]";

fn row_tone_of(is_hot: bool) -> &'static str {
    if is_hot {
        return "bg-foreground/[0.05]";
    }
    ""
}

fn arrival_delay_of(rank: usize) -> &'static str {
    let index = rank.saturating_sub(1);
    let delay = ARRIVAL_DELAY.get(index).copied();
    delay.unwrap_or_default()
}

/// The best time carries the one primary action of the block.
fn book_variant_of(rank: usize) -> ButtonVariant {
    if rank == 1 {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

/// Thu 19, 11:00 to 11:45.
fn slot_label_of(slot: &Slot) -> String {
    let day = day_of(slot.day);
    let range = time_range_of(slot.start, slot.end);
    format!("{} {}, {range}", day.label, day.date)
}

fn is_book_pressed(pressed: Option<&'static str>, rank: usize) -> bool {
    let press_key = format!("book-{rank}");
    pressed == Some(press_key.as_str())
}

#[component]
fn Examples(on_example: EventHandler<&'static str>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1.5",
            p { class: "text-muted-foreground px-2.5 text-xs",
                "Ask in your own words, or start from one of these"
            }
            ul { class: "flex flex-col",
                for example in EXAMPLES {
                    li { key: "{example}",
                        button {
                            r#type: "button",
                            onclick: move |_| on_example.call(example),
                            class: EXAMPLE,
                            "{example}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SuggestionRow(
    suggestion: Suggestion,
    is_hot: bool,
    is_pressed: bool,
    on_hover: EventHandler<Option<usize>>,
    on_book: EventHandler<usize>,
) -> Element {
    let rank = suggestion.rank;
    let row_class = cn(&[ROW, arrival_delay_of(rank), row_tone_of(is_hot)]);
    let label = slot_label_of(&suggestion.slot);
    let line = slot_line_of(&suggestion.slot);
    let book_class = pressed_solid_of(is_pressed);
    rsx! {
        li {
            onpointerenter: move |_| on_hover.call(Some(rank)),
            onpointerleave: move |_| on_hover.call(None),
            class: row_class,
            LetterTile { initial: rank.to_string() }
            div { class: "flex min-w-0 flex-1 flex-col",
                p { class: "truncate text-[13px] leading-5 font-medium tabular-nums",
                    "{label}"
                }
                p { class: "text-muted-foreground text-xs text-pretty", "{suggestion.reason}" }
            }
            Button {
                r#type: "button",
                size: ButtonSize::Sm,
                variant: book_variant_of(rank),
                "data-book": "{rank}",
                aria_label: "Book {line}",
                onclick: move |_| on_book.call(rank),
                onfocus: move |_| on_hover.call(Some(rank)),
                onblur: move |_| on_hover.call(None),
                class: book_class,
                "Book"
            }
        }
    }
}

/// The bar under the card empties over the five seconds the undo stays.
#[component]
fn Booked(booking: Booking, on_undo: EventHandler<()>) -> Element {
    let guests = guest_names_of(&booking.attendees);
    let label = slot_label_of(&booking.slot);
    rsx! {
        div { class: "bg-success/10 relative flex flex-col gap-2.5 overflow-hidden rounded-lg p-3 transition-opacity duration-200 starting:opacity-0",
            div { class: "flex items-start gap-2",
                CircleCheckIcon { class: "text-success-foreground mt-0.5 size-4 shrink-0" }
                div { class: "flex min-w-0 flex-col",
                    p { class: "text-[13px] leading-5 font-medium tabular-nums", "Booked {label}" }
                    p { class: "text-xs", "With {guests}, on every calendar" }
                }
            }
            div { class: "flex items-center gap-2 ps-6",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    "data-undo": booking.id,
                    onclick: move |_| on_undo.call(()),
                    UndoIcon {}
                    "Undo"
                }
                span { class: "text-xs", "for 5 seconds" }
            }
            span {
                aria_hidden: "true",
                class: "bg-success/60 absolute inset-x-0 bottom-0 h-0.5 origin-left scale-x-0 transition-transform duration-[5000ms] ease-linear motion-reduce:hidden starting:scale-x-100",
            }
        }
    }
}

/// What the assistant says back: what it is checking, the times it found,
/// then the one that was booked.
#[component]
pub fn SuggestionPanel(
    #[props(!optional)] search: Option<Search>,
    #[props(!optional)] hot: Option<usize>,
    /// The meeting that can still be undone.
    #[props(!optional)]
    booking: Option<Booking>,
    #[props(!optional)] pressed: Option<&'static str>,
    on_example: EventHandler<&'static str>,
    on_hover: EventHandler<Option<usize>>,
    on_book: EventHandler<usize>,
    on_undo: EventHandler<()>,
    on_clear: EventHandler<()>,
) -> Element {
    let Some(search) = search else {
        return rsx! {
            Examples { on_example }
        };
    };
    let request_line = request_line_of(&search.request);
    if search.status == SearchStatus::Shading {
        let calendars = calendars_word_of(search.request.attendees.len());
        return rsx! {
            div { class: "flex flex-col gap-1 px-2.5 py-2",
                p { class: "flex items-center gap-2 text-[13px] leading-5 font-medium",
                    LoaderIcon { class: "text-muted-foreground size-4 animate-spin" }
                    "Checking {calendars}"
                }
                p { class: "text-muted-foreground ps-6 text-xs", "{request_line}" }
            }
        };
    }
    if search.status == SearchStatus::Booked {
        // Keyed by the booking, so its bar runs again for each new one.
        return rsx! {
            for booked in booking {
                Booked { key: "{booked.id}", booking: booked, on_undo }
            }
        };
    }
    let rows: Vec<(usize, bool, bool, Suggestion)> = search
        .suggestions
        .into_iter()
        .map(|suggestion| {
            let rank = suggestion.rank;
            let is_hot = hot == Some(rank);
            let is_pressed = is_book_pressed(pressed, rank);
            (rank, is_hot, is_pressed, suggestion)
        })
        .collect();
    rsx! {
        div { class: "flex flex-col gap-1.5",
            div { class: "flex items-center gap-2 ps-2.5",
                p { class: "text-muted-foreground min-w-0 flex-1 truncate text-xs",
                    "{request_line}"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "data-search-clear": "true",
                    onclick: move |_| on_clear.call(()),
                    class: "text-muted-foreground",
                    "Clear"
                }
            }
            ol { aria_label: "Times found", class: "flex flex-col gap-0.5",
                for (rank, is_hot, is_pressed, suggestion) in rows {
                    SuggestionRow {
                        key: "{rank}",
                        suggestion,
                        is_hot,
                        is_pressed,
                        on_hover,
                        on_book,
                    }
                }
            }
        }
    }
}
