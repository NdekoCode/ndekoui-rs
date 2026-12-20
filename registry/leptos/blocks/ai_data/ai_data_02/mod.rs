pub mod ask;
pub mod data;
pub mod find;
pub mod layout;
pub mod session;
pub mod suggestion_panel;
pub mod week_calendar;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::{cn, use_id};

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

fn undo_selector_of(id: &str) -> String {
    format!("[data-undo=\"{id}\"]")
}

fn found_in(root: NodeRef<Div>, selector: &str) -> Option<HtmlElement> {
    let root = root.get_untracked()?;
    let found = root.query_selector(selector).ok()?;
    let target = found?;
    target.dyn_into::<HtmlElement>().ok()
}

/// Whether the element `selector` finds in the block holds the focus.
fn has_focus_in(root: NodeRef<Div>, selector: &str) -> bool {
    let Some(target) = found_in(root, selector) else {
        return false;
    };
    let active = document().active_element();
    let target_element: &Element = &target;
    active.as_ref() == Some(target_element)
}

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(target) = found_in(root, selector) else {
        return;
    };
    let _ = target.focus();
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || focus_in(root, &selector));
}

fn person_toggle(person: &'static Person) -> impl IntoView {
    let color = series_color_of(person.series);
    let dot_style = format!("--person:{color}");
    view! {
        <ToggleGroupItem value=person.id.value() class="gap-1.5 ps-1.5 pe-2.5 text-xs">
            <Avatar seed=person.name class="size-5" />
            {person.short_name}
            <span aria-hidden="true" style=dot_style class="size-2 rounded-full bg-(--person)"></span>
        </ToggleGroupItem>
    }
}

/// Three calendars a plain question searches: the assistant shades the
/// busy time, offers the three best times with the reason for each, books
/// one and keeps an undo for five seconds.
#[component]
pub fn AiData02() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let timeouts = use_timeouts();
    let ask_id = use_id();
    let hint_id = use_id();
    let booking_count = StoredValue::new(0_u32);
    let question = Signal::derive(move || state.with(|current| current.question.clone()));
    let ask_hint = Memo::new(move |_| state.with(|current| current.ask_hint));
    let has_hint = Signal::derive(move || ask_hint.get().is_some());
    let shown = Memo::new(move |_| state.with(|current| current.shown.clone()));
    let day = Memo::new(move |_| state.with(|current| current.day));
    let search = Memo::new(move |_| state.with(|current| current.search.clone()));
    let hot = Memo::new(move |_| state.with(|current| current.hot));
    let bookings = Memo::new(move |_| state.with(|current| current.bookings.clone()));
    let undoable = Memo::new(move |_| state.with(undoable_of));
    let taken = Memo::new(move |_| bookings.with(|current| taken_of(current)));
    let shown_values = Signal::derive(move || shown.with(|current| values_of(current)));
    let day_value = Signal::derive(move || day.get().value().to_string());
    let message = Signal::derive(move || {
        let spoken = state.with(|current| current.spoken.clone());
        let said = spoken_unless(is_autoplaying.get(), &spoken);
        said.to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let ask_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("ask");
        cn(&["shrink-0", pressed_solid_of(is_pressed)])
    });
    let described_hint_id = hint_id.clone();
    let described_by = Signal::derive(move || described_by_of(has_hint.get(), &described_hint_id));
    let is_invalid = move || has_hint.get().to_string();
    let hint_text = move || ask_hint.get();
    // The busy time stays shaded for a moment before the times are
    // offered, as it does in the demonstration.
    let offer_later = move || timeouts.schedule(move || act.run(CalendarAction::Offered), THINK_MS);
    let ask = move |event: ev::SubmitEvent| {
        event.prevent_default();
        act.run(CalendarAction::Asked);
        offer_later();
    };
    let ask_example = Callback::new(move |text: &'static str| {
        act.run(CalendarAction::QuestionTyped(text.to_string()));
        act.run(CalendarAction::Asked);
        offer_later();
        focus_later(node_ref, ASK_FIELD.to_string());
    });
    let hover = Callback::new(move |rank: Option<usize>| act.run(CalendarAction::Hovered(rank)));
    // The undo leaves with its button: a focus that sat on it goes back to
    // the question box.
    let expire_undo = Callback::new(move |id: String| {
        let selector = undo_selector_of(&id);
        let had_focus = has_focus_in(node_ref, &selector);
        act.run(CalendarAction::UndoExpired(id));
        if had_focus {
            focus_later(node_ref, ASK_FIELD.to_string());
        }
    });
    // The time that was pressed is gone once it is booked, so the focus
    // goes to Undo, the next thing a person may want.
    let book = Callback::new(move |rank: usize| {
        let count = booking_count.get_value() + 1;
        booking_count.set_value(count);
        let id = format!("booking-{count}");
        let selector = undo_selector_of(&id);
        let expiring = id.clone();
        act.run(CalendarAction::Booked { rank, id });
        timeouts.schedule(move || expire_undo.run(expiring), UNDO_MS);
        focus_later(node_ref, selector);
    });
    let undo = Callback::new(move |()| {
        act.run(CalendarAction::Undone);
        focus_later(node_ref, FIRST_BOOK.to_string());
    });
    let clear_search = Callback::new(move |()| {
        act.run(CalendarAction::SearchCleared);
        focus_later(node_ref, ASK_FIELD.to_string());
    });
    let show_calendars = Callback::new(move |values: Vec<String>| {
        let kept = PEOPLE.iter().filter(|person| is_chosen(&values, person));
        let shown = kept.map(|person| person.id).collect();
        act.run(CalendarAction::CalendarsShown(shown));
    });
    let pick_day = Callback::new(move |value: String| {
        let picked = DAYS.iter().find(|candidate| candidate.id.value() == value);
        if let Some(picked) = picked {
            act.run(CalendarAction::DayPicked(picked.id));
        }
    });
    let on_type = Callback::new(move |text: String| act.run(CalendarAction::QuestionTyped(text)));
    // A press that waits on a timer belongs to the round it was made in.
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        restart.run(());
    });

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=node_ref
                class="bg-background text-foreground @container min-h-dvh w-full"
            >
                <div class="mx-auto flex max-w-6xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-8">
                    <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                            <h1 class="text-lg font-semibold text-balance">"Week of " {WEEK_LABEL}</h1>
                            <p class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
                                "Three calendars"
                                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                            </p>
                        </div>
                        <ReplayButton is_shown=can_replay on_replay=replay label="Replay" />
                        <ToggleGroup
                            multiple=true
                            size=ToggleSize::Sm
                            attr:aria-label="Calendars shown"
                            value=shown_values
                            on_value_change=show_calendars
                        >
                            {PEOPLE.iter().map(person_toggle).collect_view()}
                        </ToggleGroup>
                    </header>
                    <div class="flex flex-col gap-4 @5xl:flex-row @5xl:items-start @5xl:gap-6">
                        <div class="flex flex-col gap-3 @5xl:w-80 @5xl:shrink-0">
                            <form on:submit=ask class="flex flex-col gap-1.5">
                                <div class="flex items-center gap-2">
                                    <label for=ask_id.clone() class="sr-only">
                                        "Ask for a time"
                                    </label>
                                    <Input
                                        id=ask_id
                                        attr:data-ask-field="true"
                                        attr:autocomplete="off"
                                        attr:placeholder=EXAMPLES[0]
                                        value=question
                                        attr:aria-invalid=is_invalid
                                        aria_describedby=described_by
                                        on_value_change=on_type
                                    />
                                    <Button r#type="submit" class=ask_class>
                                        "Find a time"
                                    </Button>
                                </div>
                                <Fold open=has_hint>
                                    <p id=hint_id class="text-destructive-ink text-xs">
                                        {hint_text}
                                    </p>
                                </Fold>
                            </form>
                            <div class="min-h-[14rem]">
                                <SuggestionPanel
                                    search=search
                                    hot=hot
                                    booking=undoable
                                    pressed=pressed
                                    on_example=ask_example
                                    on_hover=hover
                                    on_book=book
                                    on_undo=undo
                                    on_clear=clear_search
                                />
                            </div>
                        </div>
                        <div class="flex min-w-0 flex-1 flex-col gap-3">
                            <Segments
                                value=day_value
                                segments=day_segments()
                                on_value_change=pick_day
                                label="Day shown"
                                class="w-full @3xl:hidden"
                            />
                            <WeekCalendar
                                shown=shown
                                day=day
                                search=search
                                hot=hot
                                bookings=bookings
                                taken=taken
                                on_hover=hover
                                on_book=book
                            />
                        </div>
                    </div>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
