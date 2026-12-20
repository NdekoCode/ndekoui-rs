use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleCheckIcon, LoaderIcon, UndoIcon};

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

#[component]
fn Examples(on_example: Callback<&'static str>) -> impl IntoView {
    let example_item = move |example: &&'static str| {
        let text = *example;
        view! {
            <li>
                <button type="button" on:click=move |_| on_example.run(text) class=EXAMPLE>
                    {text}
                </button>
            </li>
        }
    };
    view! {
        <div class="flex flex-col gap-1.5">
            <p class="text-muted-foreground px-2.5 text-xs">
                "Ask in your own words, or start from one of these"
            </p>
            <ul class="flex flex-col">{EXAMPLES.iter().map(example_item).collect_view()}</ul>
        </div>
    }
}

#[component]
fn SuggestionRow(
    suggestion: Suggestion,
    hot: Signal<Option<usize>>,
    pressed: Signal<Option<&'static str>>,
    on_hover: Callback<Option<usize>>,
    on_book: Callback<usize>,
) -> impl IntoView {
    let rank = suggestion.rank;
    let row_class = move || {
        let is_hot = hot.get() == Some(rank);
        cn(&[ROW, arrival_delay_of(rank), row_tone_of(is_hot)])
    };
    let press_key = format!("book-{rank}");
    let book_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(press_key.as_str());
        pressed_solid_of(is_pressed).to_string()
    });
    let label = slot_label_of(&suggestion.slot);
    let line = slot_line_of(&suggestion.slot);
    let book_label = format!("Book {line}");

    view! {
        <li
            on:pointerenter=move |_| on_hover.run(Some(rank))
            on:pointerleave=move |_| on_hover.run(None)
            class=row_class
        >
            <LetterTile initial=rank.to_string() />
            <div class="flex min-w-0 flex-1 flex-col">
                <p class="truncate text-[13px] leading-5 font-medium tabular-nums">{label}</p>
                <p class="text-muted-foreground text-xs text-pretty">{suggestion.reason}</p>
            </div>
            <Button
                r#type="button"
                size=ButtonSize::Sm
                variant=book_variant_of(rank)
                attr:data-book=rank.to_string()
                attr:aria-label=book_label
                on_click=move |_| on_book.run(rank)
                on:focus=move |_: ev::FocusEvent| on_hover.run(Some(rank))
                on:blur=move |_: ev::FocusEvent| on_hover.run(None)
                class=book_class
            >
                "Book"
            </Button>
        </li>
    }
}

/// The bar under the card empties over the five seconds the undo stays.
#[component]
fn Booked(booking: Booking, on_undo: Callback<()>) -> impl IntoView {
    let guests = guest_names_of(&booking.attendees);
    let label = slot_label_of(&booking.slot);

    view! {
        <div class="bg-success/10 relative flex flex-col gap-2.5 overflow-hidden rounded-lg p-3 transition-opacity duration-200 starting:opacity-0">
            <div class="flex items-start gap-2">
                <CircleCheckIcon class="text-success-foreground mt-0.5 size-4 shrink-0" />
                <div class="flex min-w-0 flex-col">
                    <p class="text-[13px] leading-5 font-medium tabular-nums">"Booked " {label}</p>
                    <p class="text-xs">"With " {guests} ", on every calendar"</p>
                </div>
            </div>
            <div class="flex items-center gap-2 ps-6">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    attr:data-undo=booking.id
                    on_click=move |_| on_undo.run(())
                >
                    <UndoIcon />
                    "Undo"
                </Button>
                <span class="text-xs">"for 5 seconds"</span>
            </div>
            <span
                aria-hidden="true"
                class="bg-success/60 absolute inset-x-0 bottom-0 h-0.5 origin-left scale-x-0 transition-transform duration-[5000ms] ease-linear motion-reduce:hidden starting:scale-x-100"
            ></span>
        </div>
    }
}

/// What the panel shows: the examples, the calendars being checked, the
/// times found, or the meeting that was booked.
#[derive(Clone, Debug, PartialEq)]
enum Phase {
    Examples,
    Shading(Search),
    Offering(Search),
    Booked(Booking),
    /// Booked, once its undo has run out.
    Empty,
}

fn phase_of(search: Option<Search>, booking: Option<Booking>) -> Phase {
    let Some(search) = search else {
        return Phase::Examples;
    };
    match search.status {
        SearchStatus::Shading => Phase::Shading(search),
        SearchStatus::Offering => Phase::Offering(search),
        SearchStatus::Booked => booked_phase_of(booking),
    }
}

fn booked_phase_of(booking: Option<Booking>) -> Phase {
    let Some(booking) = booking else {
        return Phase::Empty;
    };
    Phase::Booked(booking)
}

fn shading_view_of(search: &Search) -> AnyView {
    let calendars = calendars_word_of(search.request.attendees.len());
    let request_line = request_line_of(&search.request);
    view! {
        <div class="flex flex-col gap-1 px-2.5 py-2">
            <p class="flex items-center gap-2 text-[13px] leading-5 font-medium">
                <LoaderIcon class="text-muted-foreground size-4 animate-spin" />
                "Checking "
                {calendars}
            </p>
            <p class="text-muted-foreground ps-6 text-xs">{request_line}</p>
        </div>
    }
    .into_any()
}

/// What the assistant says back: what it is checking, the times it found,
/// then the one that was booked.
#[component]
pub fn SuggestionPanel(
    #[prop(into)] search: Signal<Option<Search>>,
    #[prop(into)] hot: Signal<Option<usize>>,
    /// The meeting that can still be undone.
    #[prop(into)]
    booking: Signal<Option<Booking>>,
    pressed: Signal<Option<&'static str>>,
    on_example: Callback<&'static str>,
    on_hover: Callback<Option<usize>>,
    on_book: Callback<usize>,
    on_undo: Callback<()>,
    on_clear: Callback<()>,
) -> impl IntoView {
    // The panel is drawn again only when what it shows changes, so the
    // times and the booked card fade in once, not at each key.
    let phase = Memo::new(move |_| {
        let current = search.get();
        let undoable = booking.get();
        phase_of(current, undoable)
    });
    let offering_view_of = move |search: Search| {
        let request_line = request_line_of(&search.request);
        let row_of = move |suggestion: Suggestion| {
            view! {
                <SuggestionRow
                    suggestion=suggestion
                    hot=hot
                    pressed=pressed
                    on_hover=on_hover
                    on_book=on_book
                />
            }
        };
        view! {
            <div class="flex flex-col gap-1.5">
                <div class="flex items-center gap-2 ps-2.5">
                    <p class="text-muted-foreground min-w-0 flex-1 truncate text-xs">{request_line}</p>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        attr:data-search-clear="true"
                        on_click=move |_| on_clear.run(())
                        class="text-muted-foreground"
                    >
                        "Clear"
                    </Button>
                </div>
                <ol aria-label="Times found" class="flex flex-col gap-0.5">
                    {search.suggestions.into_iter().map(row_of).collect_view()}
                </ol>
            </div>
        }
        .into_any()
    };

    move || match phase.get() {
        Phase::Examples => view! { <Examples on_example=on_example /> }.into_any(),
        Phase::Shading(search) => shading_view_of(&search),
        Phase::Offering(search) => offering_view_of(search),
        Phase::Booked(booking) => view! { <Booked booking=booking on_undo=on_undo /> }.into_any(),
        Phase::Empty => ().into_any(),
    }
}
