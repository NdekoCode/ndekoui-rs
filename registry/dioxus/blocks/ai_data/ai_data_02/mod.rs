pub mod ask;
pub mod data;
pub mod find;
pub mod layout;
pub mod session;
pub mod suggestion_panel;
pub mod week_calendar;

use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::Button;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::data::{DAYS, EXAMPLES, PEOPLE, Person, PersonId, WEEK_LABEL};
use self::session::{
    Booking, CalendarAction, CalendarState, LOOP_AFTER_MS, THINK_MS, UNDO_MS, initial, reducer,
    resting, script, taken_of,
};
use self::suggestion_panel::SuggestionPanel;
use self::week_calendar::WeekCalendar;

const ASK_FIELD: &str = "[data-ask-field]";

const FIRST_BOOK: &str = "[data-book=\"1\"]";

/// Focuses what the selector finds in the block whose autoplay mark it
/// receives, once the page has drawn the change.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

/// Where `FOCUS_BACK` takes the autoplay mark of the block.
const MARK_SLOT: &str = "__MARK__";

/// Where `FOCUS_BACK` takes the id of the booking whose undo leaves.
const ID_SLOT: &str = "__ID__";

/// Sends the focus back to the question box when the Undo button that is
/// about to leave holds it. It reads the focus at once, before the page
/// drops the button.
const FOCUS_BACK: &str = r#"
const root = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"]`);
const undo = root?.querySelector(`[data-undo="${__ID__}"]`);
if (undo && undo === document.activeElement) {
  requestAnimationFrame(() => {
    root.querySelector("[data-ask-field]")?.focus();
  });
}
"#;

fn day_segments() -> Vec<Segment> {
    let segments = DAYS.iter().map(|day| {
        let label = format!("{} {}", day.label, day.date);
        Segment::new(day.id.value(), label)
    });
    segments.collect()
}

fn described_by_of(has_hint: bool, hint_id: &str) -> Option<String> {
    if has_hint {
        return Some(hint_id.to_string());
    }
    None
}

/// The meeting whose undo is still open, for the card that offers it.
fn undoable_of(state: &CalendarState) -> Option<Booking> {
    let undo_id = state.undo_id.as_ref()?;
    let booking = state
        .bookings
        .iter()
        .find(|candidate| candidate.id == *undo_id);
    booking.cloned()
}

fn values_of(shown: &[PersonId]) -> Vec<String> {
    let values = shown.iter().map(|person| person.value().to_string());
    values.collect()
}

fn is_chosen(values: &[String], person: &Person) -> bool {
    let value = person.id.value();
    values.iter().any(|chosen| chosen == value)
}

fn dot_style_of(person: &Person) -> String {
    let color = series_color_of(person.series);
    format!("--person:{color}")
}

fn undo_selector_of(id: &str) -> String {
    format!("[data-undo=\"{id}\"]")
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// The undo leaves with its button: a focus that sat on it goes back to
/// the question box.
fn hand_back_focus(mark: Option<String>, id: &str) {
    let Some(mark) = mark else {
        return;
    };
    let quoted_mark = format!("{mark:?}");
    let quoted_id = format!("{id:?}");
    let with_mark = FOCUS_BACK.replace(MARK_SLOT, &quoted_mark);
    let source = with_mark.replace(ID_SLOT, &quoted_id);
    let _ = document::eval(&source);
}

/// Three calendars a plain question searches: the assistant shades the
/// busy time, offers the three best times with the reason for each, books
/// one and keeps an undo for five seconds.
#[component]
pub fn AiData02() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
    let ask_id = use_id();
    let label_for = ask_id.clone();
    let hint_id = use_id();
    let mut booking_count = use_hook(|| CopyValue::new(0_u32));
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let taken = taken_of(&state.bookings);
    let has_hint = state.ask_hint.is_some();
    let hint_text = state.ask_hint.unwrap_or_default();
    let message = spoken_unless(is_autoplaying, &state.spoken);
    let can_replay = session.is_finished() && !is_autoplaying;
    let is_ask_pressed = pressed == Some("ask");
    let ask_class = cn(&["shrink-0", pressed_solid_of(is_ask_pressed)]);
    let described_by = described_by_of(has_hint, &hint_id);
    let undoable = undoable_of(&state);
    let shown_values = values_of(&state.shown);
    // The busy time stays shaded for a moment before the times are
    // offered, as it does in the demonstration.
    let offer_later =
        move || timeouts.schedule(move || session.act(CalendarAction::Offered), THINK_MS);
    let ask = move |event: FormEvent| {
        event.prevent_default();
        session.act(CalendarAction::Asked);
        offer_later();
    };
    let ask_example = move |text: &'static str| {
        session.act(CalendarAction::QuestionTyped(text.to_string()));
        session.act(CalendarAction::Asked);
        offer_later();
        focus_later(session.mark(), ASK_FIELD);
    };
    let hover = move |rank: Option<usize>| session.act(CalendarAction::Hovered(rank));
    let expire_undo = move |id: String| {
        hand_back_focus(session.mark(), &id);
        session.act(CalendarAction::UndoExpired(id));
    };
    // The time that was pressed is gone once it is booked, so the focus
    // goes to Undo, the next thing a person may want.
    let book = move |rank: usize| {
        let count = *booking_count.peek() + 1;
        booking_count.set(count);
        let id = format!("booking-{count}");
        let selector = undo_selector_of(&id);
        let expiring = id.clone();
        session.act(CalendarAction::Booked { rank, id });
        timeouts.schedule(move || expire_undo(expiring), UNDO_MS);
        focus_later(session.mark(), &selector);
    };
    let undo = move |_: ()| {
        session.act(CalendarAction::Undone);
        focus_later(session.mark(), FIRST_BOOK);
    };
    let clear_search = move |_: ()| {
        session.act(CalendarAction::SearchCleared);
        focus_later(session.mark(), ASK_FIELD);
    };
    let show_calendars = move |values: Vec<String>| {
        let kept = PEOPLE.iter().filter(|person| is_chosen(&values, person));
        let shown = kept.map(|person| person.id).collect();
        session.act(CalendarAction::CalendarsShown(shown));
    };
    let pick_day = move |value: String| {
        let picked = DAYS.iter().find(|candidate| candidate.id.value() == value);
        if let Some(picked) = picked {
            session.act(CalendarAction::DayPicked(picked.id));
        }
    };
    // A press that waits on a timer belongs to the round it was made in.
    let replay = move |_: ()| {
        timeouts.clear_all();
        session.restart();
    };
    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-6xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-8",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                            h1 { class: "text-lg font-semibold text-balance", "Week of {WEEK_LABEL}" }
                            p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs",
                                "Three calendars"
                                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                            }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: replay,
                            label: "Replay",
                        }
                        ToggleGroup {
                            multiple: true,
                            size: ToggleSize::Sm,
                            aria_label: "Calendars shown",
                            value: shown_values,
                            on_value_change: show_calendars,
                            for person in PEOPLE.iter() {
                                ToggleGroupItem {
                                    key: "{person.short_name}",
                                    value: person.id.value(),
                                    class: "gap-1.5 ps-1.5 pe-2.5 text-xs",
                                    Avatar { seed: person.name, class: "size-5" }
                                    "{person.short_name}"
                                    span {
                                        aria_hidden: "true",
                                        style: dot_style_of(person),
                                        class: "size-2 rounded-full bg-(--person)",
                                    }
                                }
                            }
                        }
                    }
                    div { class: "flex flex-col gap-4 @5xl:flex-row @5xl:items-start @5xl:gap-6",
                        div { class: "flex flex-col gap-3 @5xl:w-80 @5xl:shrink-0",
                            form { onsubmit: ask, class: "flex flex-col gap-1.5",
                                div { class: "flex items-center gap-2",
                                    label { r#for: label_for, class: "sr-only", "Ask for a time" }
                                    Input {
                                        id: ask_id,
                                        "data-ask-field": "true",
                                        autocomplete: "off",
                                        placeholder: EXAMPLES[0],
                                        value: state.question.clone(),
                                        aria_invalid: "{has_hint}",
                                        aria_describedby: described_by,
                                        on_value_change: move |text: String| session.act(CalendarAction::QuestionTyped(text)),
                                    }
                                    Button { r#type: "submit", class: ask_class, "Find a time" }
                                }
                                Fold { open: has_hint,
                                    p {
                                        id: hint_id,
                                        class: "text-destructive-ink text-xs",
                                        {hint_text}
                                    }
                                }
                            }
                            div { class: "min-h-[14rem]",
                                SuggestionPanel {
                                    search: state.search.clone(),
                                    hot: state.hot,
                                    booking: undoable,
                                    pressed,
                                    on_example: ask_example,
                                    on_hover: hover,
                                    on_book: book,
                                    on_undo: undo,
                                    on_clear: clear_search,
                                }
                            }
                        }
                        div { class: "flex min-w-0 flex-1 flex-col gap-3",
                            Segments {
                                value: state.day.value(),
                                segments: day_segments(),
                                on_value_change: pick_day,
                                label: "Day shown",
                                class: "w-full @3xl:hidden",
                            }
                            WeekCalendar {
                                shown: state.shown.clone(),
                                day: state.day,
                                search: state.search.clone(),
                                hot: state.hot,
                                bookings: state.bookings.clone(),
                                taken,
                                on_hover: hover,
                                on_book: book,
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
