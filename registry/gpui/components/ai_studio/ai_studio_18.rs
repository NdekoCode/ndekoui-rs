use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{EraserIcon, PauseIcon, PlayIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::panel::{PanelCard, enter_look, hint_look, use_steps, well_look};

const LINE_MS: u64 = 1_100;

const KEPT_LINES: usize = 60;

const FIRST_SECOND: usize = 32_400;

fn row_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Rem(4.0), Track::Fr(1.0)])
        .gap_x_3()
        .px_3()
        .py_1()
        .font_family(MONO)
        .text_xs()
        .line_height(relative(1.625))
        .sm(|look| {
            look.grid_columns(&[
                Track::Rem(4.0),
                Track::Rem(4.5),
                Track::Fr(1.0),
                Track::Rem(4.0),
            ])
        })
}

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

fn level_look_of(level: Level) -> Look {
    match level {
        Level::Info => Look::new().text_color(theme().muted_foreground),
        Level::Slow => Look::new()
            .text_color(theme().warning_foreground)
            .font_weight(FontWeight::MEDIUM),
        Level::Error => Look::new()
            .text_color(theme().destructive_ink)
            .font_weight(FontWeight::MEDIUM),
    }
}

fn row_look_of(level: Level) -> Look {
    match level {
        Level::Info => cn([row_look(), enter_look()]),
        Level::Slow => cn([
            row_look(),
            enter_look(),
            Look::new().bg(theme().warning.opacity(0.1)),
        ]),
        Level::Error => cn([
            row_look(),
            enter_look(),
            Look::new().bg(theme().destructive.opacity(0.1)),
        ]),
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

pub struct AiStudio18 {
    key: Key,
}

component!(AiStudio18);
ndekoui_gpui::default_new!(AiStudio18);

#[allow(dead_code)]
impl AiStudio18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudio18 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let written = use_signal(window, cx, || 8_usize);
        let shown_until = use_signal(window, cx, || 8_usize);
        let first = use_signal(window, cx, || 0_usize);
        let is_live = use_signal(window, cx, || true);
        let level = use_signal(window, cx, || "all".to_string());
        let search = use_signal(window, cx, String::new);
        let is_writing = use_signal(window, cx, || true);
        let until = shown_until();
        let live = is_live();
        let waiting = written() - until;
        let rows = listed(first(), until, &level.read(), &search.read());
        let is_cleared = first() == until;

        use_steps(window, cx, is_writing, LINE_MS, {
            let is_live = is_live.clone();
            let shown_until = shown_until.clone();
            let written = written.clone();
            move || {
                let next = *written.peek() + 1;
                written.set(next);
                if *is_live.peek() {
                    shown_until.set(next);
                }
            }
        });

        let toggle = move |_| {
            let next = !*is_live.peek();
            is_live.set(next);
            if next {
                shown_until.set(*written.peek());
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Live log")
            .hint("What the assistant does, line by line.")
            .note("Simulated log.")
            .action(
                div()
                    .look(Look::new().flex().gap_1p5())
                    .child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_| first.set(until))
                            .child(EraserIcon::new())
                            .child("Clear"),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(toggle)
                            .map(|parent| {
                                if live {
                                    return parent.child(PauseIcon::new());
                                }
                                parent.child(PlayIcon::new())
                            })
                            .child(live_label_of(live)),
                    )
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Segments::new()
                            .value(level())
                            .segments(segments())
                            .label("Level")
                            .on_value_change(move |next: String| level.set(next)),
                    )
                    .child(
                        Input::new()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_grow(1.0)
                                    .flex_shrink(1.0)
                                    .flex_basis(rems(10.0)),
                            )
                            .value(search())
                            .aria_label("Search the log")
                            .placeholder("Search the log")
                            .on_value_change(move |next: String| search.set(next)),
                    ),
            )
            .child(
                html::tag()
                    .look(cn([
                        well_look(),
                        Look::new().h_72().overflow_y_scroll().py_2(),
                    ]))
                    .tabindex(0)
                    .role(Role::Log)
                    .aria_label("Log lines")
                    .children(rows.iter().copied().map(|number| {
                        div()
                            .id(number)
                            .look(row_look_of(entry_at(number).level))
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).tabular(),
                                    )
                                    .child(time_of(number)),
                            )
                            .child(
                                div()
                                    .look(level_look_of(entry_at(number).level))
                                    .child(level_label_of(entry_at(number).level)),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().max_sm(|look| look.col_start(2)))
                                    .child(entry_at(number).text),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_right()
                                            .tabular()
                                            .max_sm(|look| look.hidden()),
                                    )
                                    .child(length_of(entry_at(number).milliseconds)),
                            )
                    }))
                    .when(rows.is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_4()
                                        .py_20()
                                        .text_center()
                                        .text_size(px(13.0)),
                                )
                                .child(empty_line_of(is_cleared)),
                        )
                    }),
            )
            .child(
                div()
                    .look(hint_look())
                    .child(status_of(rows.len(), live, waiting)),
            )
    }
}
