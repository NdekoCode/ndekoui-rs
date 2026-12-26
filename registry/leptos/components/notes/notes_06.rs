use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{ClockIcon, HashIcon, InboxIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::ButtonSize;
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::parts::library::ENTER;

const SAVE_MS: u64 = 700;

const DONE_MS: u64 = 1100;

const LIMIT: usize = 280;

const NEARLY_FULL: usize = 240;

const COMPOSER: &str = "bg-card hairline-ring ring-foreground/12 focus-within:ring-ring/25 flex flex-col rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-shadow duration-150 focus-within:ring-[3px]";

const FIELD: &str = "field-sizing-content max-h-48 min-h-20 w-full resize-none bg-transparent px-4 pt-3.5 pb-2 text-base leading-6 outline-none placeholder:text-muted-foreground md:text-sm";

const DAY_WORDS: [(&str, &str); 6] = [
    ("today", "Today"),
    ("tonight", "Tonight"),
    ("tomorrow", "Tomorrow"),
    ("monday", "Monday"),
    ("friday", "Friday"),
    ("weekend", "This weekend"),
];

#[derive(Clone, Debug, PartialEq)]
struct Capture {
    id: u32,
    text: String,
    tags: Vec<String>,
    reminder: Option<&'static str>,
}

fn is_trimmed(letter: char) -> bool {
    let is_kept = letter.is_alphanumeric() || letter == '-';
    !is_kept
}

fn tags_of(text: &str) -> Vec<String> {
    let mut tags = Vec::new();
    for word in text.split_whitespace() {
        let Some(name) = word.strip_prefix('#') else {
            continue;
        };
        let tag = name.trim_matches(is_trimmed).to_lowercase();
        let is_new = !tag.is_empty() && !tags.contains(&tag);
        if is_new {
            tags.push(tag);
        }
    }
    tags
}

fn reminder_of(text: &str) -> Option<&'static str> {
    text.split_whitespace().find_map(|word| {
        let plain = word.trim_matches(is_trimmed).to_lowercase();
        let found = DAY_WORDS.iter().find(|(day, _)| *day == plain);
        found.map(|(_, label)| *label)
    })
}

fn text_without_tags(text: &str) -> String {
    let words = text.split_whitespace();
    let kept: Vec<&str> = words.filter(|word| !word.starts_with('#')).collect();
    kept.join(" ")
}

fn capture_of(id: u32, text: &str) -> Capture {
    Capture {
        id,
        text: text_without_tags(text),
        tags: tags_of(text),
        reminder: reminder_of(text),
    }
}

fn first_captures() -> Vec<Capture> {
    vec![
        capture_of(2, "Call the framer about the poster on Friday #studio"),
        capture_of(1, "The bakery on Linden street closes at two #errands"),
    ]
}

fn count_class_of(count: usize) -> &'static str {
    if count > LIMIT {
        return "text-destructive-ink text-xs tabular-nums";
    }
    if count >= NEARLY_FULL {
        return "text-warning-foreground text-xs tabular-nums";
    }
    "sr-only"
}

fn labels() -> MorphLabels {
    MorphLabels::new("Save note", "Saving", "Saved")
}

fn found_view(tags: Vec<String>, reminder: Option<&'static str>) -> impl IntoView {
    let reminder = reminder.map(|label| {
        view! {
            <Badge class=ENTER>
                <ClockIcon />
                {label}
            </Badge>
        }
    });
    let tags = tags.into_iter().map(|tag| {
        view! {
            <Badge variant=BadgeVariant::Secondary class=ENTER>
                <HashIcon />
                {tag}
            </Badge>
        }
    });
    (reminder, tags.collect_view())
}

fn capture_view(capture: Capture) -> impl IntoView {
    let row_class = cn(&[
        "flex flex-col gap-1.5 rounded-lg bg-foreground/[0.03] px-3 py-2.5",
        ENTER,
    ]);
    view! {
        <li class=row_class>
            <p class="text-[13px] break-words">{capture.text}</p>
            <div class="flex flex-wrap gap-1.5">{found_view(capture.tags, capture.reminder)}</div>
        </li>
    }
}

#[component]
pub fn Notes06() -> impl IntoView {
    let text = RwSignal::new(String::new());
    let state = RwSignal::new(MorphState::Idle);
    let captures = RwSignal::new(first_captures());
    let count = Memo::new(move |_| text.with(|text| text.chars().count()));
    let is_too_long = move || count.get() > LIMIT;
    let is_blocked = Signal::derive(move || {
        let is_blank = text.with(|text| text.trim().is_empty());
        let is_idle = state.get() == MorphState::Idle;
        let cannot_save = is_blank || is_too_long();
        is_idle && cannot_save
    });
    let tags = Memo::new(move |_| text.with(|text| tags_of(text)));
    let reminder = Memo::new(move |_| text.with(|text| reminder_of(text)));

    Effect::new(move |_| match state.get() {
        MorphState::Idle => {}
        MorphState::Busy => {
            let finish = move || {
                let typed = text.get_untracked();
                text.set(String::new());
                let id = captures.with_untracked(Vec::len) as u32 + 1;
                captures.update(|captures| captures.insert(0, capture_of(id, &typed)));
                state.set(MorphState::Done);
            };
            let timer = start_timeout(finish, SAVE_MS);
            on_cleanup(move || timer.clear());
        }
        MorphState::Done => {
            let timer = start_timeout(move || state.set(MorphState::Idle), DONE_MS);
            on_cleanup(move || timer.clear());
        }
    });

    let save = move || {
        let is_busy = state.get_untracked() == MorphState::Busy;
        let typed = text.get_untracked();
        let is_empty = typed.trim().is_empty();
        let is_over = typed.chars().count() > LIMIT;
        let is_blocked = is_busy || is_empty;
        if is_blocked || is_over {
            return;
        }
        state.set(MorphState::Busy);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        save();
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let has_command = event.ctrl_key() || event.meta_key();
        let is_save = has_command && event.key() == "Enter";
        if is_save {
            event.prevent_default();
            save();
        }
    };
    view! {
        <section aria-label="Quick capture" class="flex w-full max-w-md flex-col gap-5">
            <form class=COMPOSER on:submit=submit>
                <textarea
                    class=FIELD
                    aria-label="Quick note"
                    aria-invalid=move || is_too_long().to_string()
                    placeholder="What is on your mind? Add #tags, or a day to be reminded"
                    readonly=move || state.get() == MorphState::Busy
                    prop:value=text
                    on:input=move |event| text.set(event_target_value(&event))
                    on:keydown=press_key
                ></textarea>
                <div
                    class="flex min-h-7 flex-wrap items-center gap-1.5 px-4"
                    aria-live="polite"
                >
                    {move || found_view(tags.get(), reminder.get())}
                </div>
                <div class="flex items-center gap-3 p-2 pl-4">
                    <span class=move || count_class_of(count.get())>
                        {move || count.get()} " of " {LIMIT}
                    </span>
                    <KbdGroup class="ml-auto max-sm:hidden">
                        <Kbd>"Ctrl"</Kbd>
                        <Kbd>"Enter"</Kbd>
                    </KbdGroup>
                    <MorphButton
                        r#type="submit"
                        class="max-sm:ml-auto"
                        size=ButtonSize::Sm
                        state=state
                        labels=Signal::stored(labels())
                        disabled=is_blocked
                    />
                </div>
            </form>
            <div class="flex flex-col gap-2">
                <h3 class="text-muted-foreground flex items-center gap-1.5 px-1 text-xs">
                    <InboxIcon class="size-3.5" />
                    "Inbox"
                </h3>
                <ul class="flex flex-col gap-1">
                    <For
                        each=move || captures.get()
                        key=|capture| capture.id
                        children=capture_view
                    />
                </ul>
            </div>
        </section>
    }
}
