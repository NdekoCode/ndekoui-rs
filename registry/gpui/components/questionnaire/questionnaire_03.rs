use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::Button;
use crate::components::ui::page_moves::focus_on;

use super::parts::looks::{bar_fill_look, bar_look, bar_style_of, card_look};

const TOPICS: [&str; 5] = [
    "The bread stays fresh",
    "The shop is easy to find",
    "The staff knows the products",
    "The prices are fair",
    "The opening hours suit me",
];

const LEVELS: [&str; 5] = ["Not at all", "A little", "Partly", "Mostly", "Fully"];

fn dot_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.25))
        .flex()
        .size_5()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .group_hover("cell", |look| {
            look.ring_color(theme().foreground.opacity(0.5))
        })
        .group_focus_visible("cell", |look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .group_data("cell", "aria-checked", |look| {
            look.bg(theme().primary).ring_color(theme().primary)
        })
}

fn cell_look() -> Look {
    Look::new()
        .group("cell")
        .flex()
        .h_11()
        .w_full()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .gap_2()
        .max_sm(|look| look.h_10().justify_start().px_1())
}

fn row_look() -> Look {
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .transition(Moves::COLORS, 200, Curve::Default)
        .last(|look| look.border_b_0())
        .when_data("missing", |look| look.bg(theme().destructive.opacity(0.06)))
        .max_sm(|look| look.flex().flex_col().py_3())
        .sm(|look| look.flex())
}

#[derive(Clone, Debug, PartialEq)]
struct Sheet {
    answers: [Option<usize>; TOPICS.len()],
    shows_missing: bool,
    is_sent: bool,
}

impl Sheet {
    fn new() -> Self {
        Self {
            answers: [None; TOPICS.len()],
            shows_missing: false,
            is_sent: false,
        }
    }

    fn done(&self) -> usize {
        self.answers.iter().flatten().count()
    }

    fn answer(&mut self, topic: usize, level: usize) {
        self.answers[topic] = Some(level);
        self.is_sent = false;
    }

    fn is_missing(&self, topic: usize) -> bool {
        self.shows_missing && self.answers[topic].is_none()
    }

    fn send(&mut self) -> Option<usize> {
        let missing = self.answers.iter().position(Option::is_none);
        self.shows_missing = missing.is_some();
        self.is_sent = missing.is_none();
        missing
    }

    fn press(&mut self, topic: usize, key: &str) -> Option<usize> {
        let last = LEVELS.len() - 1;
        let current = self.answers[topic];
        let next = match key {
            "ArrowRight" => current.map_or(0, |level| (level + 1).min(last)),
            "ArrowLeft" => current.map_or(last, |level| level.saturating_sub(1)),
            _ => return None,
        };
        self.answer(topic, next);
        Some(next)
    }

    fn is_stop(&self, topic: usize, level: usize) -> bool {
        self.answers[topic].unwrap_or(0) == level
    }

    fn message(&self) -> String {
        if self.is_sent {
            return "Thank you, your answers are in".to_string();
        }
        if self.shows_missing {
            let left = TOPICS.len() - self.done();
            return format!(
                "{} still waiting, marked above",
                count_of(left, "line", None)
            );
        }
        format!("{} of {} answered", self.done(), TOPICS.len())
    }
}

fn cell_id_of(base: &str, topic: usize, level: usize) -> String {
    format!("{base}-{topic}-{level}")
}

fn tab_stop_of(is_stop: bool) -> i32 {
    if is_stop {
        return 0;
    }
    -1
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

struct TopicRow {
    key: Key,
    topic: usize,
    base: Signal<String>,
    sheet: Signal<Sheet>,
}

component!(TopicRow);

impl TopicRow {
    #[track_caller]
    pub fn new(base: Signal<String>, sheet: Signal<Sheet>) -> Self {
        Self {
            key: Key::here(),
            topic: 0,
            base,
            sheet,
        }
    }

    pub fn topic(mut self, topic: usize) -> Self {
        self.topic = topic;
        self
    }
}

impl RenderOnce for TopicRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            topic, base, sheet, ..
        } = self;

        let press_key = {
            let base = base.clone();
            let sheet = sheet.clone();
            let topic = topic.clone();
            move |event: KeyDownEvent| {
                let next = sheet
                    .write()
                    .press(topic, &html::key_of(&event).to_string());
                if let Some(level) = next {
                    prevent_default();
                    focus_on(&cell_id_of(&base.peek(), topic, level));
                }
            }
        };
        html::tag()
            .look(row_look())
            .role(Role::RadioGroup)
            .aria_label(TOPICS[topic])
            .data(
                "missing",
                present_if(sheet.read().is_missing(topic)).is_some(),
            )
            .on_key_down(press_key)
            .child(
                div()
                    .look(
                        Look::new()
                            .px_4()
                            .text_size(px(13.0))
                            .sm(|look| look.min_w_0().flex_1().py_2()),
                    )
                    .child(TOPICS[topic]),
            )
            .children((0..LEVELS.len()).map(|level| {
                div()
                    .id(format!("{level:?}"))
                    .look(
                        Look::new()
                            .max_sm(|look| look.px_3())
                            .sm(|look| look.w_20().flex_none()),
                    )
                    .child(
                        html::button()
                            .look(cell_look())
                            .role(Role::RadioButton)
                            .id(cell_id_of(&base.peek(), topic, level))
                            .tabindex(tab_stop_of(sheet.read().is_stop(topic, level)))
                            .aria_label(LEVELS[level])
                            .aria_checked(sheet.read().answers[topic] == Some(level))
                            .on_click({
                                let level = level.clone();
                                let sheet = sheet.clone();
                                let topic = topic.clone();
                                move |_| sheet.write().answer(topic, level)
                            })
                            .child(div().look(dot_look()).when(
                                sheet.read().answers[topic] == Some(level),
                                |parent| {
                                    parent.child(
                                        div().look(
                                            Look::new()
                                                .bg(theme().primary_foreground)
                                                .size_2()
                                                .rounded_full()
                                                .transition(Moves::MOVE, 150, Curve::Default)
                                                .starting(|look| look.scale(0.0)),
                                        ),
                                    )
                                },
                            ))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .sm(|look| look.hidden()),
                                    )
                                    .child(LEVELS[level]),
                            ),
                    )
            }))
    }
}

pub struct Questionnaire03 {
    key: Key,
}

component!(Questionnaire03);
ndekoui_gpui::default_new!(Questionnaire03);

#[allow(dead_code)]
impl Questionnaire03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Questionnaire03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sheet = use_signal(window, cx, Sheet::new);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let send = {
            let base = base.clone();
            let sheet = sheet.clone();
            move |_: ClickEvent| {
                let missing = sheet.write().send();
                if let Some(topic) = missing {
                    focus_on(&cell_id_of(&base.peek(), topic, 0));
                }
            }
        };
        div()
            .look(cn([card_look(), Look::new().max_w(rems(48.0))]))
            .role(Role::Region)
            .aria_label("How much do you agree?")
            .child(
                div()
                    .look(Look::new().p_4())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_base()
                                    .line_height(rems(1.5))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("How much do you agree?"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("One answer for each line, five lines in all."),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .w_full()
                            .sm(|look| look.block()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .hidden()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .sm(|look| look.flex()),
                            )
                            .data("aria-hidden", true)
                            .child(
                                div().look(
                                    Look::new()
                                        .hairline_b()
                                        .border_color(theme().border)
                                        .flex_1()
                                        .px_4()
                                        .py_2(),
                                ),
                            )
                            .children(LEVELS.into_iter().map(|level| {
                                div()
                                    .id(format!("{level:?}"))
                                    .look(
                                        Look::new()
                                            .hairline_b()
                                            .border_color(theme().border)
                                            .w_20()
                                            .flex_none()
                                            .py_2()
                                            .text_center(),
                                    )
                                    .child(level)
                            })),
                    )
                    .children(
                        (0..TOPICS.len())
                            .map(|topic| TopicRow::new(base, sheet).key(topic).topic(topic)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_3()
                            .px_4()
                            .py_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_40().flex_1().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .role(Role::Status)
                                    .child(sheet.read().message()),
                            )
                            .child(div().look(bar_look()).child(div().look(cn([
                                bar_fill_look(),
                                bar_style_of(sheet.read().done(), TOPICS.len()),
                            ])))),
                    )
                    .child(
                        Button::new()
                            .disabled(sheet.read().is_sent)
                            .on_click(send)
                            .child("Send"),
                    ),
            )
    }
}
