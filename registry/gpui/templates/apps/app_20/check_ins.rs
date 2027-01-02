use gpui::Role;
use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::glyphs::HabitGlyph;
use super::model::{Journal, fill_of, streak_text_of};

fn plate_look() -> Look {
    Look::new()
        .flex()
        .size_9()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
        .svg_look(|look| look.size_4())
}

fn fill_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn plate_look_of(is_met: bool) -> Look {
    if is_met {
        return Look::new()
            .bg(theme().success.opacity(0.1))
            .text_color(theme().success_foreground);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .text_color(theme().muted_foreground)
}

struct CheckIn {
    key: Key,
    index: usize,
    journal: Signal<Journal>,
}

component!(CheckIn);

impl CheckIn {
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

impl RenderOnce for CheckIn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { index, journal, .. } = self;

        let journal = journal;
        let habit = journal.read().habits[index];
        let amount = journal.read().amount(index);
        let is_met = journal.read().has_met(index);
        let share = journal.read().share(index);
        let streak = journal.read().streak(index);
        div()
            .look(Look::new().flex().items_center().gap_3().py_2p5())
            .child(
                div()
                    .look(cn([plate_look(), plate_look_of(is_met)]))
                    .data("aria-hidden", true)
                    .child(HabitGlyph::new(habit.kind)),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .text_size(px(13.0))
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
                                    .child(format!(
                                        "{amount} of {}",
                                        habit.amount_text(habit.target)
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.1))
                                    .mt_1p5()
                                    .h_1p5()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true)
                            .child(div().look(cn([fill_look(), fill_of(share)]))),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(streak_text_of(streak)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_shrink_0().gap_1())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .disabled(amount == 0)
                            .aria_label(format!(
                                "Take {} off {}",
                                habit.amount_text(habit.step),
                                habit.name
                            ))
                            .on_click({
                                let index = index.clone();
                                let journal = journal.clone();
                                move |_| journal.write().remove(index)
                            })
                            .child(MinusIcon::new()),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Icon)
                            .aria_label(format!(
                                "Add {} to {}",
                                habit.amount_text(habit.step),
                                habit.name
                            ))
                            .aria_keyshortcuts((index + 1).to_string())
                            .on_click(move |_| journal.write().add(index))
                            .child(PlusIcon::new()),
                    ),
            )
    }
}

pub struct CheckIns {
    key: Key,
    journal: Signal<Journal>,
}

component!(CheckIns);

#[allow(dead_code)]
impl CheckIns {
    #[track_caller]
    pub fn new(journal: Signal<Journal>) -> Self {
        Self {
            key: Key::here(),
            journal,
        }
    }
}

impl RenderOnce for CheckIns {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { journal, .. } = self;

        let selected = journal.read().selected;
        let met = journal.read().met_count(selected);
        let total = journal.read().habits.len();
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .min_w_0()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Region)
            .aria_label("Habits")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Habits"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("{met} of {total} reached")),
                    ),
            )
            .child(
                div().look(Look::new().mt_1()).role(Role::List).children(
                    (0..total).map(|index| CheckIn::new(journal).key(index).index(index)),
                ),
            )
    }
}
