use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{EraserIcon, PauseIcon, PlayIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::panel::{ENTER, HINT, PanelCard, WELL, use_steps};

const LINE_MS: u64 = 1_100;

const KEPT_LINES: usize = 60;

const FIRST_SECOND: usize = 32_400;

const ROW: &str = "grid grid-cols-[4rem_minmax(0,1fr)] gap-x-3 px-3 py-1 font-mono text-xs leading-relaxed sm:grid-cols-[4rem_4.5rem_minmax(0,1fr)_4rem]";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    Info,
    Slow,
    Error,
}

#[derive(Clone, Copy, PartialEq)]
struct Entry {
    level: Level,
    text: &'static str,
    milliseconds: u32,
}

const ENTRIES: [Entry; 9] = [
    Entry {
        level: Level::Info,
        text: "reply sent, 212 tokens",
        milliseconds: 640,
    },
    Entry {
        level: Level::Info,
        text: "tool find_order finished",
        milliseconds: 118,
    },
    Entry {
        level: Level::Slow,
        text: "first word took longer than 2 s",
        milliseconds: 2_310,
    },
    Entry {
        level: Level::Info,
        text: "reply sent, 88 tokens",
        milliseconds: 402,
    },
    Entry {
        level: Level::Error,
        text: "tool send_email failed: address refused",
        milliseconds: 96,
    },
    Entry {
        level: Level::Info,
        text: "retry 1 of 3 for send_email",
        milliseconds: 12,
    },
    Entry {
        level: Level::Info,
        text: "tool send_email finished",
        milliseconds: 187,
    },
    Entry {
        level: Level::Slow,
        text: "context is 91% full",
        milliseconds: 0,
    },
    Entry {
        level: Level::Info,
        text: "reply sent, 340 tokens",
        milliseconds: 910,
    },
];

fn entry_at(number: usize) -> Entry {
    ENTRIES[number % ENTRIES.len()]
}

fn level_label_of(level: Level) -> &'static str {
    match level {
        Level::Info => "info",
        Level::Slow => "warning",
        Level::Error => "error",
    }
}

fn level_class_of(level: Level) -> &'static str {
    match level {
        Level::Info => "text-muted-foreground",
        Level::Slow => "text-warning-foreground font-medium",
        Level::Error => "text-destructive-ink font-medium",
    }
}

fn row_class_of(level: Level) -> String {
    match level {
        Level::Info => cn(&[ROW, ENTER]),
        Level::Slow => cn(&[ROW, ENTER, "bg-warning/10"]),
        Level::Error => cn(&[ROW, ENTER, "bg-destructive/10"]),
    }
}

fn time_of(number: usize) -> String {
    let total = FIRST_SECOND + number * 3;
    let hours = total / 3_600;
    let minutes = total % 3_600 / 60;
    let seconds = total % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

fn length_of(milliseconds: u32) -> String {
    if milliseconds == 0 {
        return String::new();
    }
    format!("{milliseconds} ms")
}

fn is_listed(number: usize, level: &str, search: &str) -> bool {
    let entry = entry_at(number);
    let is_level = level == "all" || level == level_label_of(entry.level);
    let wanted = search.trim().to_lowercase();
    let has_text = entry.text.to_lowercase().contains(&wanted);
    is_level && has_text
}

fn listed(first: usize, count: usize, level: &str, search: &str) -> Vec<usize> {
    let oldest_kept = count.saturating_sub(KEPT_LINES);
    let start = first.max(oldest_kept);
    let numbers = (start..count).rev();
    numbers
        .filter(|number| is_listed(*number, level, search))
        .collect()
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "All"),
        Segment::new("info", "Info"),
        Segment::new("warning", "Warnings"),
        Segment::new("error", "Errors"),
    ]
}

fn status_of(shown: usize, is_live: bool, waiting: usize) -> String {
    let lines = count_of(shown, "line", None);
    if is_live {
        return format!("{lines}, newest first");
    }
    if waiting == 0 {
        return format!("{lines}, paused");
    }
    let held = count_of(waiting, "new line", None);
    format!("{lines}, paused with {held} waiting")
}

fn empty_line_of(is_cleared: bool) -> &'static str {
    if is_cleared {
        return "The list is clear. New lines appear here.";
    }
    "No line matches these filters."
}

fn live_label_of(is_live: bool) -> &'static str {
    if is_live {
        return "Pause";
    }
    "Follow"
}

fn line_view(number: usize) -> impl IntoView {
    let entry = entry_at(number);
    view! {
        <div class=row_class_of(entry.level)>
            <span class="text-muted-foreground tabular-nums">{time_of(number)}</span>
            <span class=level_class_of(entry.level)>{level_label_of(entry.level)}</span>
            <span class="min-w-0 break-words max-sm:col-start-2">{entry.text}</span>
            <span class="text-muted-foreground text-right tabular-nums max-sm:hidden">
                {length_of(entry.milliseconds)}
            </span>
        </div>
    }
}

#[component]
pub fn AiStudio18() -> impl IntoView {
    let written = RwSignal::new(8_usize);
    let shown_until = RwSignal::new(8_usize);
    let first = RwSignal::new(0_usize);
    let is_live = RwSignal::new(true);
    let level = RwSignal::new("all".to_string());
    let search = RwSignal::new(String::new());
    let is_writing = RwSignal::new(true);
    let rows = Memo::new(move |_| {
        level.with(|name| search.with(|text| listed(first.get(), shown_until.get(), name, text)))
    });
    let is_cleared = move || first.get() == shown_until.get();
    let waiting = move || written.get() - shown_until.get();

    use_steps(is_writing, LINE_MS, move || {
        let next = written.get_untracked() + 1;
        written.set(next);
        if is_live.get_untracked() {
            shown_until.set(next);
        }
    });

    let toggle = move |_: ev::MouseEvent| {
        let next = !is_live.get_untracked();
        is_live.set(next);
        if next {
            shown_until.set(written.get_untracked());
        }
    };
    let clear = move |_: ev::MouseEvent| first.set(shown_until.get_untracked());
    let change_level = move |next: String| level.set(next);
    let change_search = move |next: String| search.set(next);

    view! {
        <PanelCard
            class="max-w-2xl"
            title="Live log"
            hint="What the assistant does, line by line."
            note="Simulated log."
            action=move || {
                view! {
                    <div class="flex gap-1.5">
                        <Button size=ButtonSize::Sm variant=ButtonVariant::Ghost on_click=clear>
                            <EraserIcon />
                            "Clear"
                        </Button>
                        <Button
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Outline
                            on_click=toggle
                        >
                            <Show
                                when=move || is_live.get()
                                fallback=|| view! { <PlayIcon /> }
                            >
                                <PauseIcon />
                            </Show>
                            {move || live_label_of(is_live.get())}
                        </Button>
                    </div>
                }
            }
        >
            <div class="flex flex-wrap items-center gap-2">
                <Segments
                    value=level
                    segments=segments()
                    label="Level"
                    on_value_change=change_level
                />
                <Input
                    value=search
                    class="min-w-0 flex-[1_1_10rem]"
                    attr:aria-label="Search the log"
                    attr:placeholder="Search the log"
                    on_value_change=change_search
                />
            </div>
            <div
                class=cn(&[WELL, "h-72 overflow-y-auto py-2"])
                tabindex="0"
                role="log"
                aria-live="off"
                aria-label="Log lines"
            >
                <For each=move || rows.get() key=|number| *number children=line_view />
                <Show when=move || rows.with(Vec::is_empty)>
                    <p class="text-muted-foreground px-4 py-20 text-center text-[13px]">
                        {move || empty_line_of(is_cleared())}
                    </p>
                </Show>
            </div>
            <p class=HINT>{move || status_of(rows.with(Vec::len), is_live.get(), waiting())}</p>
        </PanelCard>
    }
}
