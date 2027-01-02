use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_motion::Swap;

use super::data::{Step, Way, stage_index_of, stages_of};

fn dot_idle_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn dot_current_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn dot_past_look() -> Look {
    Look::new()
        .bg(theme().success.opacity(0.1))
        .text_color(theme().success_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn dot_look_of(index: usize, current: usize) -> Look {
    if index < current {
        return dot_past_look();
    }
    if index == current {
        return dot_current_look();
    }
    dot_idle_look()
}

fn label_look_of(index: usize, current: usize) -> Look {
    if index == current {
        return Look::new()
            .text_color(theme().foreground)
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .transition(Moves::COLORS, 200, Curve::Default);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(13.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn current_mark_of(index: usize, current: usize) -> Option<&'static str> {
    (index == current).then_some("step")
}

fn short_line_of(current: usize, stages: &[&'static str]) -> String {
    let count = stages.len();
    let Some(label) = stages.get(current) else {
        return "All done".to_string();
    };
    let position = current + 1;
    format!("Step {position} of {count}, {label}")
}

pub struct StageRail {
    key: Key,
    step: Step,
    way: Way,
}

roots!(StageRail);

#[allow(dead_code)]
impl StageRail {
    #[track_caller]
    pub fn new(step: Step, way: Way) -> Self {
        Self {
            key: Key::here(),
            step,
            way,
        }
    }
}

impl RenderRoots for StageRail {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { step, way, .. } = self;

        let stages = stages_of(way);
        let current = stage_index_of(step, way);
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular()
                            .lg(|look| look.hidden()),
                    )
                    .child(short_line_of(current, stages)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hidden()
                            .flex_col()
                            .gap_5()
                            .lg(|look| look.flex()),
                    )
                    .role(Role::List)
                    .aria_label("Setup progress")
                    .children(stages.iter().copied().enumerate().map(|(index, label)| {
                        html::tag()
                            .key(label)
                            .look(Look::new().flex().items_center().gap_3())
                            .when_some(current_mark_of(index, current), |parent, text| {
                                parent.aria_current(text)
                            })
                            .child(
                                div()
                                    .look(dot_look_of(index, current))
                                    .data("aria-hidden", true)
                                    .child(
                                        Swap::new()
                                            .swap_key((index < current).to_string())
                                            .content({
                                                let current = current.clone();
                                                let index = index.clone();
                                                move || {
                                                    if index < current {
                                                        CheckIcon::new()
                                                            .look(Look::new().size_3p5())
                                                            .into_any_element()
                                                    } else {
                                                        (index + 1).to_string().into_any_element()
                                                    }
                                                }
                                            }),
                                    ),
                            )
                            .child(div().look(label_look_of(index, current)).child(label))
                    })),
            )
    }
}
