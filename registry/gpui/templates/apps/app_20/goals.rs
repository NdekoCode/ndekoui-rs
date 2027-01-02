use gpui::Role;
use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::glyphs::HabitGlyph;
use super::model::{Journal, WEEK};

fn mark_look_of(is_met: bool) -> Look {
    if is_met {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().foreground.opacity(0.1))
}

fn weekly_segments() -> Vec<Segment> {
    let counts = 3..=WEEK;
    let labels = counts.map(|count| count.to_string());
    labels
        .map(|label| Segment::new(label.clone(), label))
        .collect()
}

fn reached_text_of(count: usize, weekly: usize) -> String {
    if count >= weekly {
        return format!("Reached, {count} days out of 7");
    }
    let left = weekly - count;
    if left == 1 {
        return "1 day to go".to_string();
    }
    format!("{left} days to go")
}

struct GoalRow {
    key: Key,
    index: usize,
    journal: Signal<Journal>,
}

component!(GoalRow);

impl GoalRow {
    #[track_caller]
    pub fn new(journal: Signal<Journal>) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            journal,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for GoalRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { index, journal, .. } = self;

        let journal = journal;
        let habit = journal.read().habits[index];
        let count = journal.read().week_count(index);
        let marks = journal.read().week_marks(index);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .svg_look(|look| look.size_4()),
                            )
                            .data("aria-hidden", true)
                            .child(HabitGlyph::new(habit.kind)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(habit.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(reached_text_of(count, habit.weekly)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_1())
                    .data("aria-hidden", true)
                    .children(marks.into_iter().enumerate().map(|(place, is_met)| {
                        div().id(place).look(cn([
                            Look::new().h_2().flex_1().rounded_full().transition(
                                Moves::COLORS,
                                200,
                                Curve::Default,
                            ),
                            mark_look_of(is_met),
                        ]))
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_6()
                            .gap_y_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::IconSm)
                                    .disabled(habit.target == habit.step)
                                    .aria_label(format!("Lower the daily goal of {}", habit.name))
                                    .on_click({
                                        let index = index.clone();
                                        let journal = journal.clone();
                                        move |_| journal.write().change_target(index, false)
                                    })
                                    .child(MinusIcon::new()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_24()
                                            .text_center()
                                            .text_size(px(13.0))
                                            .tabular(),
                                    )
                                    .child(habit.amount_text(habit.target)),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::IconSm)
                                    .disabled(habit.is_highest())
                                    .aria_label(format!("Raise the daily goal of {}", habit.name))
                                    .on_click({
                                        let index = index.clone();
                                        let journal = journal.clone();
                                        move |_| journal.write().change_target(index, true)
                                    })
                                    .child(PlusIcon::new()),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Days a week"),
                            )
                            .child(
                                Segments::new()
                                    .label(format!("Days a week for {}", habit.name))
                                    .value(habit.weekly.to_string())
                                    .segments(weekly_segments())
                                    .on_value_change(move |label: String| {
                                        journal.write().change_weekly(index, &label)
                                    }),
                            ),
                    ),
            )
    }
}

pub struct Goals {
    key: Key,
    journal: Signal<Journal>,
}

component!(Goals);

#[allow(dead_code)]
impl Goals {
    #[track_caller]
    pub fn new(journal: Signal<Journal>) -> Self {
        Self {
            key: Key::here(),
            journal,
        }
    }
}

impl RenderOnce for Goals {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { journal, .. } = self;

        let total = journal.read().habits.len();
        div()
            .look(
                Look::new()
                    .grid()
                    .gap_3()
                    .at_container(px(896.0), |look| look.grid_cols(2)),
            )
            .role(Role::List)
            .aria_label("Goals")
            .children((0..total).map(|index| GoalRow::new(journal).key(index).index(index)))
    }
}
