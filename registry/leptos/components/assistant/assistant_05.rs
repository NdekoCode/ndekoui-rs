use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, FileInputIcon, RotateCcwIcon};

use crate::components::lib::words::{count_of, words_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{ENTER, HINT, PanelCard, WELL};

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
fn FieldRow(index: usize, fields: RwSignal<Vec<Field>>) -> impl IntoView {
    let state = Memo::new(move |_| fields.with(|current| current[index].state));
    let value = Signal::derive(move || fields.with(|current| current[index].value.clone()));
    let variant = Signal::derive(move || badge_variant_of(index, state.get()));
    let change = move |next: String| fields.update(|current| current[index] = typed(next));
    let confirm = move |_: ev::MouseEvent| {
        fields.update(|current| current[index].state = State::Confirmed);
    };
    view! {
        <div class=cn(
            &[
                WELL,
                "grid grid-cols-[4rem_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1.5 p-2.5",
            ],
        )>
            <span class="text-[13px] font-medium">{NAMES[index]}</span>
            <Input
                value=value
                class="bg-card"
                attr:aria-label=NAMES[index]
                attr:placeholder=HELPS[index]
                on_value_change=change
            />
            <div class="flex w-9 justify-end">
                <Show when=move || state.get() == State::ToCheck>
                    <Button
                        size=ButtonSize::Icon
                        variant=ButtonVariant::Outline
                        attr:aria-label=format!("Confirm {}", NAMES[index])
                        on_click=confirm
                    >
                        <CheckIcon />
                    </Button>
                </Show>
            </div>
            <div class="col-start-2">
                <Badge variant=variant>{move || badge_label_of(index, state.get())}</Badge>
            </div>
        </div>
    }
}

#[component]
pub fn Assistant05() -> impl IntoView {
    let text = RwSignal::new(START_TEXT.to_string());
    let fields = RwSignal::new(read_sentence(START_TEXT));
    let is_booked = RwSignal::new(false);
    let can_confirm_all = move || {
        fields.with(|current| {
            let has_to_check = current.iter().any(|field| field.state == State::ToCheck);
            has_to_check && missing_count(current) == 0
        })
    };
    let cannot_book = Signal::derive(move || fields.with(|current| open_count(current) > 0));
    let change_text = move |next: String| text.set(next);
    let use_example = move |_: ev::MouseEvent| {
        text.set(START_TEXT.to_string());
        fields.set(read_sentence(START_TEXT));
    };
    let fill = move |_: ev::MouseEvent| {
        let next = text.with_untracked(|current| read_sentence(current));
        fields.set(next);
    };
    let confirm_all = move |_: ev::MouseEvent| {
        let next = fields.with_untracked(|current| confirmed_all(current));
        fields.set(next);
    };
    let book = move |_: ev::MouseEvent| is_booked.set(true);
    let change_it = move |_: ev::MouseEvent| is_booked.set(false);
    let rows = move || {
        let rows = (0..NAMES.len()).map(|index| view! { <FieldRow index=index fields=fields /> });
        rows.collect_view()
    };
    let booked = move || {
        view! {
            <div
                role="status"
                class=cn(
                    &[WELL, ENTER, "flex flex-wrap items-center gap-3 p-4 text-[13px]"],
                )
            >
                <CheckIcon class="text-success-foreground size-4" />
                <span class="min-w-0 flex-1">
                    {move || fields.with(|current| booking_line_of(current))}
                </span>
                <Button variant=ButtonVariant::Outline on_click=change_it>
                    "Change it"
                </Button>
            </div>
        }
    };

    view! {
        <PanelCard
            class="max-w-xl"
            title="Book from a sentence"
            hint="Say it once, then confirm what was understood."
            note="Simulated booking. The sentence is read with simple word rules."
        >
            <Show when=move || !is_booked.get() fallback=booked>
                <div class="flex flex-col gap-2">
                    <Textarea
                        value=text
                        attr:aria-label="Your sentence"
                        attr:placeholder="Table for 2 on Monday at 20:00, under Berg"
                        on_value_change=change_text
                    />
                    <div class="flex justify-end gap-1.5">
                        <Button variant=ButtonVariant::Ghost on_click=use_example>
                            <RotateCcwIcon />
                            "Use the example"
                        </Button>
                        <Button variant=ButtonVariant::Outline on_click=fill>
                            <FileInputIcon />
                            "Fill the form"
                        </Button>
                    </div>
                </div>
                <div class="flex flex-col gap-1.5">{rows}</div>
                <div class="flex flex-wrap items-center gap-2">
                    <span aria-live="polite" class=cn(&[HINT, "me-auto"])>
                        {move || fields.with(|current| status_of(current))}
                    </span>
                    <Show when=can_confirm_all>
                        <Button variant=ButtonVariant::Ghost on_click=confirm_all>
                            "Confirm all"
                        </Button>
                    </Show>
                    <Button disabled=cannot_book on_click=book>
                        "Book the table"
                    </Button>
                </div>
            </Show>
        </PanelCard>
    }
}
