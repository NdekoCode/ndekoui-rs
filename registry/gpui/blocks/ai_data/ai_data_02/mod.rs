pub mod ask;
pub mod data;
pub mod find;
pub mod layout;
pub mod session;
pub mod suggestion_panel;
pub mod week_calendar;

use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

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

fn dot_style_of(person: &Person) -> Look {
    let color = series_color_of(person.series);
    Look::new().var("person", color)
}

fn undo_selector_of(id: &str) -> String {
    format!("[data-undo=\"{id}\"]")
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

/// The button leaves the page with its row: the question field takes the focus it had.
fn hand_back_focus(id: &str) {
    let undo = undo_selector_of(id);
    if page::has_focus_inside(&undo) {
        page::focus_on(ASK_FIELD);
    }
}

pub struct AiData02 {
    key: Key,
}

component!(AiData02);
ndekoui_gpui::default_new!(AiData02);

#[allow(dead_code)]
impl AiData02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiData02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let timeouts = use_timeouts(window, cx);
        let ask_id = use_id(window, cx);
        let label_for = ask_id.clone();
        let booking_count = use_hook(window, cx, || CopyValue::new(0_u32));
        let state = session.state();
        let pressed = session.pressed();
        let is_autoplaying = session.is_autoplaying();
        let taken = taken_of(&state.bookings);
        let has_hint = state.ask_hint.is_some();
        let hint_text = state.ask_hint.unwrap_or_default();
        let message = spoken_unless(is_autoplaying, &state.spoken);
        let can_replay = session.is_finished() && !is_autoplaying;
        let is_ask_pressed = pressed == Some("ask");
        let ask_look = cn([
            Look::new().flex_shrink_0(),
            pressed_solid_of(is_ask_pressed),
        ]);
        let undoable = undoable_of(&state);
        let shown_values = values_of(&state.shown);
        let offer_later =
            move || timeouts.schedule(move || session.act(CalendarAction::Offered), THINK_MS);
        let ask = {
            let offer_later = offer_later.clone();
            move |_: FormEvent| {
                prevent_default();
                session.act(CalendarAction::Asked);
                offer_later();
            }
        };
        let ask_example = move |text: &'static str| {
            session.act(CalendarAction::QuestionTyped(text.to_string()));
            session.act(CalendarAction::Asked);
            offer_later();
            focus_later(ASK_FIELD);
        };
        let hover = move |rank: Option<usize>| session.act(CalendarAction::Hovered(rank));
        let expire_undo = move |id: String| {
            hand_back_focus(&id);
            session.act(CalendarAction::UndoExpired(id));
        };
        let book = move |rank: usize| {
            let count = *booking_count.peek() + 1;
            booking_count.set(count);
            let id = format!("booking-{count}");
            let selector = undo_selector_of(&id);
            let expiring = id.clone();
            session.act(CalendarAction::Booked { rank, id });
            timeouts.schedule(
                {
                    let expire_undo = expire_undo.clone();
                    move || expire_undo(expiring)
                },
                UNDO_MS,
            );
            focus_later(&selector);
        };
        let undo = move |_: ()| {
            session.act(CalendarAction::Undone);
            focus_later(FIRST_BOOK);
        };
        let clear_search = move |_: ()| {
            session.act(CalendarAction::SearchCleared);
            focus_later(ASK_FIELD);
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
        let replay = move |_: ()| {
            timeouts.clear_all();
            session.restart();
        };
        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().foreground)
                            .container()
                            .min_h(vh(100.0))
                            .w_full(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(72.0))
                                    .flex_col()
                                    .gap_4()
                                    .p_4()
                                    .at_container(px(768.0), |look| look.gap_5().p_8()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_3()
                                            .gap_y_2(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_lg()
                                                            .line_height(rems(1.75))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .balance(),
                                                    )
                                                    .child(format!("Week of {WEEK_LABEL}")),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .flex_wrap()
                                                            .items_center()
                                                            .gap_x_2()
                                                            .gap_y_1()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child("Three calendars")
                                                    .child(
                                                        Badge::new()
                                                            .variant(BadgeVariant::Secondary)
                                                            .child("Illustrative"),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay(replay)
                                            .label("Replay"),
                                    )
                                    .child(
                                        ToggleGroup::new()
                                            .multiple(true)
                                            .size(ToggleSize::Sm)
                                            .aria_label("Calendars shown")
                                            .value(shown_values)
                                            .on_value_change(show_calendars)
                                            .children(
                                                PEOPLE
                                                    .iter()
                                                    .map(|person| {
                                                        ToggleGroupItem::new()
                                                            .key(person.short_name)
                                                            .look(
                                                                Look::new()
                                                                    .gap_1p5()
                                                                    .pl_1p5()
                                                                    .pr_2p5()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .value(person.id.value())
                                                            .child(
                                                                Avatar::new().look(Look::new().size_5()).seed(person.name),
                                                            )
                                                            .child(person.short_name)
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        cn([
                                                                            dot_style_of(person),
                                                                            Look::new()
                                                                                .size_2()
                                                                                .rounded_full()
                                                                                .using(|look, vars| look.bg(vars.color("person"))),
                                                                        ]),
                                                                    )
                                                                    .data("aria-hidden", true),
                                                            )
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_4()
                                            .at_container(
                                                px(1024.0),
                                                |look| look.flex_row().items_start().gap_6(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_3()
                                                    .at_container(
                                                        px(1024.0),
                                                        |look| look.w_80().flex_shrink_0(),
                                                    ),
                                            )
                                            .child(
                                                control::form(
                                                    ask,
                                                    div()
                                                        .look(Look::new().flex().flex_col().gap_1p5())
                                                        .child(
                                                            div()
                                                                .look(Look::new().flex().items_center().gap_2())
                                                                .child(
                                                                    html::label()
                                                                        .look(Look::new().sr_only())
                                                                        .r#for(label_for)
                                                                        .child("Ask for a time"),
                                                                )
                                                                .child(
                                                                    Input::new()
                                                                        .id(ask_id)
                                                                        .data("ask-field", true)
                                                                        .placeholder(EXAMPLES[0])
                                                                        .value(state.question.clone())
                                                                        .aria_invalid(has_hint)
                                                                        .on_value_change(move |text: String| {
                                                                                session.act(CalendarAction::QuestionTyped(text))
                                                                            }),
                                                                )
                                                                .child(
                                                                    Button::new()
                                                                        .look(ask_look)
                                                                        .r#type("submit")
                                                                        .child("Find a time"),
                                                                ),
                                                        )
                                                        .child(
                                                            Fold::new()
                                                                .open(has_hint)
                                                                .child(
                                                                    div()
                                                                        .look(
                                                                            Look::new()
                                                                                .text_color(theme().destructive_ink)
                                                                                .text_xs()
                                                                                .line_height(rems(1.0)),
                                                                        )
                                                                        .child(hint_text),
                                                                ),
                                                        ),
                                                ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().min_h_56())
                                                    .children(
                                                        SuggestionPanel::new()
                                                            .search(state.search.clone())
                                                            .hot(state.hot)
                                                            .booking(undoable)
                                                            .pressed(pressed)
                                                            .on_example(ask_example)
                                                            .on_hover(hover)
                                                            .on_book(book)
                                                            .on_undo(undo)
                                                            .on_clear(clear_search)
                                                            .roots(window, cx),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().min_w_0().flex_1().flex_col().gap_3(),
                                            )
                                            .child(
                                                Segments::new()
                                                    .look(
                                                        Look::new()
                                                            .w_full()
                                                            .at_container(px(768.0), |look| look.hidden()),
                                                    )
                                                    .value(state.day.value())
                                                    .segments(day_segments())
                                                    .on_value_change(pick_day)
                                                    .label("Day shown"),
                                            )
                                            .child(
                                                WeekCalendar::new(
                                                        state.shown.clone(),
                                                        state.day,
                                                        state.bookings.clone(),
                                                        taken,
                                                    )
                                                    .search(state.search.clone())
                                                    .hot(state.hot)
                                                    .on_hover(hover)
                                                    .on_book(book),
                                            ),
                                    ),
                            ),
                    )
                    .child(LiveRegion::new().message(message.to_string()))
                    .child(session.probe()),
            )
    }
}
