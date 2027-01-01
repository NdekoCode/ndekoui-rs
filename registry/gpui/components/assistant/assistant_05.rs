use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, FileInputIcon, RotateCcwIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::{count_of, words_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{PanelCard, enter_look, hint_look, well_look};

const START_TEXT: &str = "Table for 4 on Friday at 19:30, under Lind, one guest eats no nuts";

const DAYS: [&str; 7] = [
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];

const NAMES: [&str; 5] = ["Name", "Day", "Time", "Guests", "Note"];

const HELPS: [&str; 5] = ["Lind", "Friday", "19:30", "4", "Optional"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Missing,
    ToCheck,
    Confirmed,
}

#[derive(Clone, PartialEq)]
struct Field {
    value: String,
    state: State,
}

fn capital(word: &str) -> String {
    let mut letters = word.chars();
    let Some(first) = letters.next() else {
        return String::new();
    };
    let first = first.to_uppercase().to_string();
    format!("{first}{}", letters.as_str())
}

fn bare(word: &str) -> String {
    let edges = |letter: char| !letter.is_alphanumeric();
    word.trim_matches(edges).to_string()
}

fn word_after(words: &[String], marks: &[&str]) -> String {
    let position = words
        .iter()
        .position(|word| marks.contains(&word.to_lowercase().as_str()));
    let Some(position) = position else {
        return String::new();
    };
    let next = words.get(position + 1);
    next.cloned().unwrap_or_default()
}

fn day_in(words: &[String]) -> String {
    for word in words {
        let lowered = word.to_lowercase();
        if DAYS.contains(&lowered.as_str()) {
            return capital(&lowered);
        }
    }
    String::new()
}

fn is_time(word: &str) -> bool {
    let Some((hours, minutes)) = word.split_once(':') else {
        return false;
    };
    let hours = hours.parse::<u32>().unwrap_or(99);
    let minutes = minutes.parse::<u32>().unwrap_or(99);
    hours < 24 && minutes < 60
}

fn time_in(words: &[String]) -> String {
    let found = words.iter().find(|word| is_time(word));
    found.cloned().unwrap_or_default()
}

fn guests_in(words: &[String]) -> String {
    let found = words.iter().find(|word| word.parse::<u32>().is_ok());
    found.cloned().unwrap_or_default()
}

fn note_in(text: &str) -> String {
    let parts = text.split(',');
    let found = parts
        .map(str::trim)
        .find(|part| part.contains("guest") || part.contains("window"));
    capital(found.unwrap_or_default())
}

fn field_from(value: String) -> Field {
    if value.is_empty() {
        return Field {
            value,
            state: State::Missing,
        };
    }
    Field {
        value,
        state: State::ToCheck,
    }
}

fn read_sentence(text: &str) -> Vec<Field> {
    let mut words = Vec::new();
    for word in words_of(text) {
        words.push(bare(&word));
    }
    let values = [
        capital(&word_after(&words, &["under", "name"])),
        day_in(&words),
        time_in(&words),
        guests_in(&words),
        note_in(text),
    ];
    values.into_iter().map(field_from).collect()
}

fn is_optional(index: usize) -> bool {
    index == NAMES.len() - 1
}

fn is_settled(index: usize, field: &Field) -> bool {
    let is_confirmed = field.state == State::Confirmed;
    let is_left_out = is_optional(index) && field.state == State::Missing;
    is_confirmed || is_left_out
}

fn open_count(fields: &[Field]) -> usize {
    let entries = fields.iter().enumerate();
    let open = entries.filter(|(index, field)| !is_settled(*index, field));
    open.count()
}

fn missing_count(fields: &[Field]) -> usize {
    let entries = fields.iter().enumerate();
    let missing =
        entries.filter(|(index, field)| field.state == State::Missing && !is_optional(*index));
    missing.count()
}

fn badge_label_of(index: usize, state: State) -> &'static str {
    match state {
        State::Missing if is_optional(index) => "Optional",
        State::Missing => "Not in the sentence",
        State::ToCheck => "To confirm",
        State::Confirmed => "Confirmed",
    }
}

fn badge_variant_of(index: usize, state: State) -> BadgeVariant {
    match state {
        State::Missing if is_optional(index) => BadgeVariant::Secondary,
        State::Missing => BadgeVariant::Destructive,
        State::ToCheck => BadgeVariant::Warning,
        State::Confirmed => BadgeVariant::Success,
    }
}

fn typed(value: String) -> Field {
    if value.trim().is_empty() {
        return Field {
            value,
            state: State::Missing,
        };
    }
    Field {
        value,
        state: State::Confirmed,
    }
}

fn confirmed_all(fields: &[Field]) -> Vec<Field> {
    let mut next = fields.to_vec();
    for field in next.iter_mut() {
        if field.state == State::ToCheck {
            field.state = State::Confirmed;
        }
    }
    next
}

fn status_of(fields: &[Field]) -> String {
    let open = open_count(fields);
    if open == 0 {
        return "Everything is confirmed".to_string();
    }
    let fields = count_of(open, "field", None);
    format!("{fields} left to confirm")
}

fn booking_line_of(fields: &[Field]) -> String {
    let name = &fields[0].value;
    let day = &fields[1].value;
    let time = &fields[2].value;
    let guests = &fields[3].value;
    format!("Table for {guests} booked on {day} at {time}, under {name}.")
}

pub struct Assistant05 {
    key: Key,
}

component!(Assistant05);
ndekoui_gpui::default_new!(Assistant05);

#[allow(dead_code)]
impl Assistant05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Assistant05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = use_signal(window, cx, || START_TEXT.to_string());
        let fields = use_signal(window, cx, || read_sentence(START_TEXT));
        let is_booked = use_signal(window, cx, || false);
        let current = fields();
        let has_to_check = current.iter().any(|field| field.state == State::ToCheck);
        let can_book = open_count(&current) == 0;
        let missing = missing_count(&current);

        PanelCard::new()
            .look(Look::new().max_w(rems(36.0)))
            .title("Book from a sentence")
            .hint("Say it once, then confirm what was understood.")
            .note("Simulated booking. The sentence is read with simple word rules.")
            .map(|parent| {
                if is_booked() {
                    return parent.child(
                        div()
                            .look(cn([
                                well_look(),
                                enter_look(),
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_3()
                                    .p_4()
                                    .text_size(px(13.0)),
                            ]))
                            .role(Role::Status)
                            .child(
                                CheckIcon::new().look(
                                    Look::new().text_color(theme().success_foreground).size_4(),
                                ),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1())
                                    .child(booking_line_of(&current)),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| is_booked.set(false))
                                    .child("Change it"),
                            ),
                    );
                }
                parent
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                Textarea::new()
                                    .value(text())
                                    .aria_label("Your sentence")
                                    .placeholder("Table for 2 on Monday at 20:00, under Berg")
                                    .on_value_change({
                                        let text = text.clone();
                                        move |next: String| text.set(next)
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().justify_end().gap_1p5())
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .on_click({
                                                let fields = fields.clone();
                                                let text = text.clone();
                                                move |_| {
                                                    text.set(START_TEXT.to_string());
                                                    fields.set(read_sentence(START_TEXT));
                                                }
                                            })
                                            .child(RotateCcwIcon::new())
                                            .child("Use the example"),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .on_click({
                                                let fields = fields.clone();
                                                move |_| {
                                                    let next = read_sentence(&text.peek());
                                                    fields.set(next);
                                                }
                                            })
                                            .child(FileInputIcon::new())
                                            .child("Fill the form"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .children(current.iter().cloned().enumerate().map(|(index, field)| {
                                div()
                                    .id(index)
                                    .look(cn([
                                        well_look(),
                                        Look::new()
                                            .grid()
                                            .grid_columns(&[
                                                Track::Rem(4.0),
                                                Track::Fr(1.0),
                                                Track::Auto,
                                            ])
                                            .items_center()
                                            .gap_x_3()
                                            .gap_y_1p5()
                                            .p_2p5(),
                                    ]))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(NAMES[index]),
                                    )
                                    .child(
                                        Input::new()
                                            .look(Look::new().bg(theme().card))
                                            .value(field.value.clone())
                                            .aria_label(NAMES[index])
                                            .placeholder(HELPS[index])
                                            .on_value_change({
                                                let fields = fields.clone();
                                                let index = index.clone();
                                                move |next: String| {
                                                    fields.write()[index] = typed(next)
                                                }
                                            }),
                                    )
                                    .child(div().look(Look::new().flex().w_9().justify_end()).when(
                                        field.state == State::ToCheck,
                                        |parent| {
                                            parent.child(
                                                Button::new()
                                                    .size(ButtonSize::Icon)
                                                    .variant(ButtonVariant::Outline)
                                                    .aria_label(format!("Confirm {}", NAMES[index]))
                                                    .on_click({
                                                        let fields = fields.clone();
                                                        let index = index.clone();
                                                        move |_| {
                                                            fields.write()[index].state =
                                                                State::Confirmed
                                                        }
                                                    })
                                                    .child(CheckIcon::new()),
                                            )
                                        },
                                    ))
                                    .child(
                                        div().look(Look::new().col_start(2)).child(
                                            Badge::new()
                                                .variant(badge_variant_of(index, field.state))
                                                .child(badge_label_of(index, field.state)),
                                        ),
                                    )
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_2())
                            .child(
                                div()
                                    .look(cn([hint_look(), Look::new().mr_auto()]))
                                    .child(status_of(&current)),
                            )
                            .when(has_to_check && missing == 0, |parent| {
                                parent.child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .on_click(move |_| {
                                            let next = confirmed_all(&fields.peek());
                                            fields.set(next);
                                        })
                                        .child("Confirm all"),
                                )
                            })
                            .child(
                                Button::new()
                                    .disabled(!can_book)
                                    .on_click(move |_| is_booked.set(true))
                                    .child("Book the table"),
                            ),
                    )
            })
    }
}
