use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::page_moves::focus_on;
use crate::components::ui::textarea::Textarea;

use super::parts::looks::card_look;

const MARKS: usize = 11;

const REASONS_LOW: [&str; 4] = ["Late van", "Wrong loaf", "Price", "Hard to reach you"];

const REASONS_HIGH: [&str; 4] = ["The crust", "On time", "Kind people", "Fair price"];

fn mark_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .flex()
        .h_11()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .active(|look| look.scale(0.95))
        .when_data("aria-checked", |look| {
            look.bg(theme().primary)
                .text_color(theme().primary_foreground)
        })
        .motion_reduce(|look| look.transition_moves(Moves::COLORS))
}

fn reason_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .flex()
        .h_8()
        .cursor_pointer()
        .items_center()
        .rounded_full()
        .px_3()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .when_data("aria-pressed", |look| {
            look.bg(theme().primary.opacity(0.12))
                .text_color(theme().primary_ink)
        })
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Opinion {
    mark: Option<usize>,
    reasons: Vec<&'static str>,
    note: String,
    is_sent: bool,
}

impl Opinion {
    fn set_mark(&mut self, mark: usize) {
        let was_high = self.is_high();
        self.mark = Some(mark);
        if was_high != self.is_high() {
            self.reasons.clear();
        }
    }

    fn is_high(&self) -> bool {
        self.mark.is_some_and(|mark| mark >= 7)
    }

    fn reasons_offered(&self) -> Vec<&'static str> {
        if self.is_high() {
            return REASONS_HIGH.to_vec();
        }
        REASONS_LOW.to_vec()
    }

    fn question(&self) -> &'static str {
        if self.is_high() {
            return "What did we do well?";
        }
        "What went wrong?"
    }

    fn toggle(&mut self, reason: &'static str) {
        if self.reasons.contains(&reason) {
            self.reasons.retain(|kept| *kept != reason);
            return;
        }
        self.reasons.push(reason);
    }

    fn press(&mut self, key: &str) -> Option<usize> {
        let last = MARKS - 1;
        let current = self.mark;
        let next = match key {
            "ArrowRight" | "ArrowUp" => current.map_or(0, |mark| (mark + 1).min(last)),
            "ArrowLeft" | "ArrowDown" => current.map_or(last, |mark| mark.saturating_sub(1)),
            "Home" => 0,
            "End" => last,
            _ => return None,
        };
        self.set_mark(next);
        Some(next)
    }

    fn is_stop(&self, mark: usize) -> bool {
        self.mark.unwrap_or(0) == mark
    }

    fn summary(&self) -> String {
        let mark = self.mark.unwrap_or_default();
        if self.reasons.is_empty() {
            return format!("You gave {mark} out of 10.");
        }
        format!(
            "You gave {mark} out of 10 for: {}.",
            self.reasons.join(", ")
        )
    }
}

fn mark_id_of(base: &str, mark: usize) -> String {
    format!("{base}-{mark}")
}

fn tab_stop_of(is_stop: bool) -> i32 {
    if is_stop {
        return 0;
    }
    -1
}

pub struct Questionnaire02 {
    key: Key,
}

component!(Questionnaire02);
ndekoui_gpui::default_new!(Questionnaire02);

#[allow(dead_code)]
impl Questionnaire02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Questionnaire02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let opinion = use_signal(window, cx, Opinion::default);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let press_key = {
            let base = base.clone();
            let opinion = opinion.clone();
            move |event: KeyDownEvent| {
                let next = opinion.write().press(&html::key_of(&event).to_string());
                if let Some(mark) = next {
                    prevent_default();
                    focus_on(&mark_id_of(&base.peek(), mark));
                }
            }
        };
        div()
            .look(cn([card_look(), Look::new().max_w(rems(36.0)).p_5()]))
            .role(Role::Region)
            .aria_label("Your last delivery")
            .child(AnimatedSize::new().map(|parent| {
                if opinion.read().is_sent {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_3()
                                    .py_8()
                                    .text_center()
                                    .transition(Moves::OPACITY, 300, Curve::Default)
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .role(Role::Status)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().success.opacity(0.1))
                                            .text_color(theme().success_foreground)
                                            .flex()
                                            .size_11()
                                            .items_center()
                                            .justify_center()
                                            .rounded_full(),
                                    )
                                    .child(CheckIcon::new().look(Look::new().size_5())),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_size(px(13.0)))
                                    .child(opinion.read().summary()),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| opinion.write().is_sent = false)
                                    .child("Change my answer"),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_5())
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_3())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_base()
                                                .line_height(rems(1.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .balance(),
                                        )
                                        .child("Would you tell a neighbour about our delivery?"),
                                )
                                .child(
                                    html::tag()
                                        .look(
                                            Look::new()
                                                .grid()
                                                .grid_cols(6)
                                                .gap_1()
                                                .sm(|look| look.grid_cols(11)),
                                        )
                                        .role(Role::RadioGroup)
                                        .aria_label("From 0, never, to 10, certainly")
                                        .on_key_down(press_key)
                                        .children((0..MARKS).map(|mark| {
                                            html::button()
                                                .key(mark)
                                                .look(mark_look())
                                                .role(Role::RadioButton)
                                                .id(mark_id_of(&base.peek(), mark))
                                                .tabindex(tab_stop_of(opinion.read().is_stop(mark)))
                                                .aria_checked(opinion.read().mark == Some(mark))
                                                .on_click({
                                                    let mark = mark.clone();
                                                    let opinion = opinion.clone();
                                                    move |_| opinion.write().set_mark(mark)
                                                })
                                                .child(mark.to_string())
                                        })),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex()
                                                .justify_between()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .data("aria-hidden", true)
                                        .child(div().child("Never"))
                                        .child(div().child("Certainly")),
                                ),
                        )
                        .when(opinion.read().mark.is_some(), |parent| {
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_3()
                                            .transition(Moves::OPACITY, 200, Curve::Default)
                                            .starting(|look| look.opacity(0.0)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(opinion.read().question()),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_wrap().gap_1p5())
                                            .role(Role::Group)
                                            .aria_label("Reasons")
                                            .children(
                                                opinion.read().reasons_offered().into_iter().map(
                                                    |reason| {
                                                        html::button()
                                                            .key(reason)
                                                            .look(reason_look())
                                                            .aria_pressed(
                                                                opinion
                                                                    .read()
                                                                    .reasons
                                                                    .contains(&reason),
                                                            )
                                                            .on_click({
                                                                let opinion = opinion.clone();
                                                                let reason = reason;
                                                                move |_| {
                                                                    opinion.write().toggle(reason)
                                                                }
                                                            })
                                                            .child(reason)
                                                    },
                                                ),
                                            ),
                                    )
                                    .child(
                                        Textarea::new()
                                            .look(Look::new().min_h_16())
                                            .aria_label("Anything to add")
                                            .placeholder("Anything to add")
                                            .value(opinion.read().note.clone())
                                            .on_value_change({
                                                let opinion = opinion.clone();
                                                move |next: String| opinion.write().note = next
                                            }),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().w_fit())
                                            .on_click(move |_| opinion.write().is_sent = true)
                                            .child("Send my answer"),
                                    ),
                            )
                        }),
                )
            }))
    }
}
