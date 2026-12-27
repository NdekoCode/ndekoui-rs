use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, FileInputIcon, RotateCcwIcon};

use crate::components::words::{count_of, words_of};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::textarea::Textarea;

use self::parts::panel::{ENTER, HINT, PanelCard, WELL};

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

#[component]
pub fn Assistant05() -> Element {
    let mut text = use_signal(|| START_TEXT.to_string());
    let mut fields = use_signal(|| read_sentence(START_TEXT));
    let mut is_booked = use_signal(|| false);
    let current = fields();
    let has_to_check = current.iter().any(|field| field.state == State::ToCheck);
    let can_book = open_count(&current) == 0;
    let missing = missing_count(&current);

    rsx! {
        PanelCard {
            class: "max-w-xl",
            title: "Book from a sentence",
            hint: "Say it once, then confirm what was understood.",
            note: "Simulated booking. The sentence is read with simple word rules.",
            if is_booked() {
                div { role: "status", class: cn(&[WELL, ENTER, "flex flex-wrap items-center gap-3 p-4 text-[13px]"]),
                    CheckIcon { class: "text-success-foreground size-4" }
                    span { class: "min-w-0 flex-1", {booking_line_of(&current)} }
                    Button { variant: ButtonVariant::Outline, onclick: move |_| is_booked.set(false), "Change it" }
                }
            } else {
                div { class: "flex flex-col gap-2",
                    Textarea {
                        value: text(),
                        aria_label: "Your sentence",
                        placeholder: "Table for 2 on Monday at 20:00, under Berg",
                        on_value_change: move |next: String| text.set(next),
                    }
                    div { class: "flex justify-end gap-1.5",
                        Button {
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| {
                                text.set(START_TEXT.to_string());
                                fields.set(read_sentence(START_TEXT));
                            },
                            RotateCcwIcon {}
                            "Use the example"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            onclick: move |_| {
                                let next = read_sentence(&text.peek());
                                fields.set(next);
                            },
                            FileInputIcon {}
                            "Fill the form"
                        }
                    }
                }
                div { class: "flex flex-col gap-1.5",
                    for (index, field) in current.iter().cloned().enumerate() {
                        div { key: "{index}", class: cn(&[WELL, "grid grid-cols-[4rem_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1.5 p-2.5"]),
                            span { class: "text-[13px] font-medium", "{NAMES[index]}" }
                            Input {
                                value: field.value.clone(),
                                class: "bg-card",
                                aria_label: NAMES[index],
                                placeholder: HELPS[index],
                                on_value_change: move |next: String| fields.write()[index] = typed(next),
                            }
                            div { class: "flex w-9 justify-end",
                                if field.state == State::ToCheck {
                                    Button {
                                        size: ButtonSize::Icon,
                                        variant: ButtonVariant::Outline,
                                        aria_label: "Confirm {NAMES[index]}",
                                        onclick: move |_| fields.write()[index].state = State::Confirmed,
                                        CheckIcon {}
                                    }
                                }
                            }
                            div { class: "col-start-2",
                                Badge { variant: badge_variant_of(index, field.state), {badge_label_of(index, field.state)} }
                            }
                        }
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    span { "aria-live": "polite", class: cn(&[HINT, "me-auto"]), {status_of(&current)} }
                    if has_to_check && missing == 0 {
                        Button {
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| {
                                let next = confirmed_all(&fields.peek());
                                fields.set(next);
                            },
                            "Confirm all"
                        }
                    }
                    Button { disabled: !can_book, onclick: move |_| is_booked.set(true), "Book the table" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
