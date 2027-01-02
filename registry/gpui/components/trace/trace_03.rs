use gpui::{ClickEvent, Role};
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{Icon, PauseIcon, PlayIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::page_moves::reveal_in;

use super::parts::looks::{bar_look, card_look};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Level {
    Info,
    Warning,
    Error,
}

#[derive(Clone)]
struct Template {
    level: Level,
    source: &'static str,
    text: &'static str,
    detail: &'static str,
}

const TEMPLATES: [Template; 8] = [
    Template {
        level: Level::Info,
        source: "shop",
        text: "Order received",
        detail: "customer: Harbor Row Hotel, lines: 3",
    },
    Template {
        level: Level::Info,
        source: "stock",
        text: "Shelf updated",
        detail: "loaf: rye, left: 14",
    },
    Template {
        level: Level::Warning,
        source: "oven",
        text: "Oven two is slow to heat",
        detail: "wanted: 240, now: 212, minutes: 18",
    },
    Template {
        level: Level::Info,
        source: "van",
        text: "Stop reached",
        detail: "stop: Mill Bridge, early by: 4 minutes",
    },
    Template {
        level: Level::Error,
        source: "payment",
        text: "The bank did not answer",
        detail: "attempt: 1 of 2, waited: 300 ms, next try in: 1 s",
    },
    Template {
        level: Level::Info,
        source: "payment",
        text: "Payment accepted",
        detail: "attempt: 2 of 2, amount: $243.20",
    },
    Template {
        level: Level::Info,
        source: "mail",
        text: "Receipt sent",
        detail: "to: one address, size: 14 kB",
    },
    Template {
        level: Level::Warning,
        source: "stock",
        text: "Barley rolls are running low",
        detail: "left: 6, sold per hour: 11",
    },
];

const LEVELS: [Level; 3] = [Level::Info, Level::Warning, Level::Error];

const FIRST_LINES: usize = 14;

const KEPT_LINES: usize = 200;

const NEXT_MS: u64 = 1400;

const FIRST_SECOND: usize = 7 * 3600 + 212;

fn line_look() -> Look {
    Look::new()
        .grid()
        .w_full()
        .cursor_pointer()
        .grid_columns(&[
            Track::Rem(4.25),
            Track::Rem(0.5),
            Track::Rem(4.0),
            Track::Fr(1.0),
        ])
        .items_center()
        .gap_2p5()
        .px_4()
        .py_1()
        .text_left()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.inset_ring(px(2.0), theme().ring.opacity(0.4)))
}

fn chip_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-pressed", |look| {
            look.bg(theme().foreground.opacity(0.07))
                .text_color(theme().foreground)
        })
}

impl Level {
    fn name(self) -> &'static str {
        match self {
            Level::Info => "Info",
            Level::Warning => "Warning",
            Level::Error => "Error",
        }
    }

    fn dot(self) -> Look {
        match self {
            Level::Info => Look::new().bg(theme().info).size_2().rounded_full(),
            Level::Warning => Look::new().bg(theme().warning).size_2().rounded_full(),
            Level::Error => Look::new().bg(theme().destructive).size_2().rounded_full(),
        }
    }

    fn row(self) -> Look {
        match self {
            Level::Info => Look::new(),
            Level::Warning => Look::new().bg(theme().warning.opacity(0.06)),
            Level::Error => Look::new().bg(theme().destructive.opacity(0.07)),
        }
    }
}

fn template_of(line: usize) -> &'static Template {
    &TEMPLATES[line * 5 % TEMPLATES.len()]
}

fn clock_of(line: usize) -> String {
    let second = FIRST_SECOND + line * 3 + line % 2;
    let hours = second / 3600 % 24;
    let minutes = second / 60 % 60;
    let seconds = second % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

#[derive(Clone, Debug, PartialEq)]
struct Journal {
    cleared: usize,
    count: usize,
    hidden: Vec<Level>,
    query: String,
    is_live: bool,
    open: Option<usize>,
}

impl Journal {
    fn new() -> Self {
        Self {
            cleared: 0,
            count: FIRST_LINES,
            hidden: Vec::new(),
            query: String::new(),
            is_live: true,
            open: None,
        }
    }

    fn accepts(&self, line: usize) -> bool {
        let template = template_of(line);
        if self.hidden.contains(&template.level) {
            return false;
        }
        let query = self.query.trim().to_lowercase();
        let text = format!("{} {}", template.source, template.text).to_lowercase();
        text.contains(&query)
    }

    fn first_kept(&self) -> usize {
        let oldest = self.count.saturating_sub(KEPT_LINES);
        self.cleared.max(oldest)
    }

    fn lines(&self) -> Vec<usize> {
        let lines = self.first_kept()..self.count;
        lines.filter(|line| self.accepts(*line)).collect()
    }

    fn count_of_level(&self, level: Level) -> String {
        let lines = self.first_kept()..self.count;
        let same = lines.filter(|line| template_of(*line).level == level);
        same.count().to_string()
    }

    fn toggle_level(&mut self, level: Level) {
        if self.hidden.contains(&level) {
            self.hidden.retain(|kept| *kept != level);
            return;
        }
        self.hidden.push(level);
    }

    fn toggle_line(&mut self, line: usize) {
        if self.open == Some(line) {
            self.open = None;
            return;
        }
        self.open = Some(line);
        self.is_live = false;
    }

    fn clear(&mut self) {
        self.cleared = self.count;
        self.open = None;
    }

    fn empty_text(&self) -> &'static str {
        if self.first_kept() == self.count {
            return "Cleared. New lines appear here.";
        }
        "No line matches the filters."
    }
}

fn text_look_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().min_w_0();
    }
    Look::new().truncate()
}

fn live_text_of(is_live: bool) -> &'static str {
    if is_live {
        return "Pause";
    }
    "Follow"
}

fn live_icon_of(is_live: bool) -> Icon {
    if is_live {
        return PauseIcon;
    }
    PlayIcon
}

fn line_id_of(base: &str, line: usize) -> String {
    format!("{base}-{line}")
}

pub struct Trace03 {
    key: Key,
}

component!(Trace03);
ndekoui_gpui::default_new!(Trace03);

#[allow(dead_code)]
impl Trace03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trace03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let journal = use_signal(window, cx, Journal::new);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let is_live = use_memo(window, cx, {
            let journal = journal.clone();
            move || journal.read().is_live
        });
        use_cleanup_effect(window, cx, {
            let base = base.clone();
            let is_live = is_live.clone();
            let journal = journal.clone();
            move || {
                if !*is_live.read() {
                    return;
                }
                let add_line = {
                    let base = base.clone();
                    let journal = journal.clone();
                    move || {
                        journal.write().count += 1;
                        let last = journal.peek().lines().last().copied();
                        if let Some(line) = last {
                            reveal_in(&base.peek(), &line_id_of(&base.peek(), line), 8.0);
                        }
                    }
                };
                let timer = start_interval(add_line, NEXT_MS);
                on_cleanup(move || timer.clear());
            }
        });
        let toggle_live = {
            let journal = journal.clone();
            move |_: ClickEvent| {
                let was_live = journal.peek().is_live;
                journal.write().is_live = !was_live;
            }
        };
        div()
            .look(cn([card_look(), Look::new().max_w(rems(56.0))]))
            .role(Role::Region)
            .aria_label("Log")
            .child(
                div()
                    .look(bar_look())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_0p5())
                            .role(Role::Group)
                            .aria_label("Levels")
                            .children(LEVELS.into_iter().map(|level| {
                                html::button()
                                    .key(format!("{level:?}"))
                                    .look(chip_look())
                                    .aria_pressed(!journal.read().hidden.contains(&level))
                                    .on_click({
                                        let journal = journal.clone();
                                        let level = level.clone();
                                        move |_| journal.write().toggle_level(level)
                                    })
                                    .child(div().look(level.dot()).data("aria-hidden", true))
                                    .child(level.name())
                                    .child(
                                        div()
                                            .look(Look::new().tabular())
                                            .child(journal.read().count_of_level(level)),
                                    )
                            })),
                    )
                    .child(
                        div().look(Look::new().min_w_32().flex_1()).child(
                            Input::new()
                                .size(ControlSize::Sm)
                                .placeholder("Search the log")
                                .aria_label("Search the log")
                                .value(journal.read().query.clone())
                                .on_value_change({
                                    let journal = journal.clone();
                                    move |next: String| journal.write().query = next
                                }),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click({
                                        let journal = journal.clone();
                                        move |_| journal.write().clear()
                                    })
                                    .child("Clear"),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(toggle_live)
                                    .children([*is_live.read()].into_iter().map(|is_on| {
                                        div()
                                            .id(is_on.to_string())
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .svg_look(|look| look.size_3p5()),
                                            )
                                            .child((live_icon_of(is_on)).draw().into_any_element())
                                            .child(live_text_of(is_on))
                                    })),
                            ),
                    ),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .h_80()
                            .overflow_y_scroll()
                            .py_2()
                            .focus_visible(|look| {
                                look.inset_ring(px(2.0), theme().ring.opacity(0.4))
                            }),
                    )
                    .id(base.peek().clone())
                    .role(Role::Region)
                    .aria_label("Lines")
                    .tabindex(0)
                    .children(journal.read().lines().into_iter().map(|line| {
                        div()
                            .id(line)
                            .look(template_of(line).level.row())
                            .child(
                                html::button()
                                    .look(line_look())
                                    .aria_expanded(journal.read().open == Some(line))
                                    .on_click({
                                        let journal = journal.clone();
                                        let line = line.clone();
                                        move |_| journal.write().toggle_line(line)
                                    })
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .tabular(),
                                            )
                                            .child(clock_of(line)),
                                    )
                                    .child(
                                        div()
                                            .look(template_of(line).level.dot())
                                            .role(Role::Image)
                                            .aria_label(template_of(line).level.name()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate(),
                                            )
                                            .child(template_of(line).source),
                                    )
                                    .child(
                                        div()
                                            .look(text_look_of(journal.read().open == Some(line)))
                                            .child(template_of(line).text),
                                    ),
                            )
                            .when(journal.read().open == Some(line), |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .px_4()
                                                .pt_0p5()
                                                .pb_2()
                                                .pl(rems(7.0))
                                                .font_family(MONO)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .transition(Moves::OPACITY, 150, Curve::Default)
                                                .starting(|look| look.opacity(0.0)),
                                        )
                                        .child(template_of(line).detail),
                                )
                            })
                    }))
                    .when(journal.read().lines().is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .h_full()
                                        .items_center()
                                        .justify_center()
                                        .text_size(px(13.0)),
                                )
                                .role(Role::Status)
                                .child(journal.read().empty_text()),
                        )
                    }),
            )
    }
}
