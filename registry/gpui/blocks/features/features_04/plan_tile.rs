use gpui::Role;
use ndekoui_gpui::icons::{HourglassIcon, LoaderIcon, MinusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};

use super::data::{PLAN_STEPS, TILES};
use super::session::PlanStatus;
use super::tile::Tile;

fn status_word_entry_of(plan_status: PlanStatus) -> &'static str {
    match plan_status {
        PlanStatus::Upcoming => "Upcoming",
        PlanStatus::Running => "Running",
        PlanStatus::Waiting => "Waiting for you",
        PlanStatus::Done => "Done",
        PlanStatus::Skipped => "Skipped",
    }
}

fn lifted_of(status: PlanStatus) -> Option<Look> {
    let is_active = status == PlanStatus::Running || status == PlanStatus::Waiting;
    if is_active {
        return Some(
            Look::new()
                .bg(theme().card)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
                .dark(|look| look.bg(theme().foreground.opacity(0.06))),
        );
    }
    None
}

fn muted_of(status: PlanStatus) -> Option<Look> {
    let is_quiet = status == PlanStatus::Upcoming || status == PlanStatus::Skipped;
    if is_quiet {
        return Some(Look::new().text_color(theme().muted_foreground));
    }
    None
}

fn plan_status_text(plan_status: PlanStatus) -> &'static str {
    match plan_status {
        PlanStatus::Upcoming => "upcoming",
        PlanStatus::Running => "running",
        PlanStatus::Waiting => "waiting",
        PlanStatus::Done => "done",
        PlanStatus::Skipped => "skipped",
    }
}

struct StepGlyph {
    key: Key,
    status: PlanStatus,
}

component!(StepGlyph);

impl StepGlyph {
    #[track_caller]
    pub fn new(status: PlanStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StepGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        if status == PlanStatus::Done {
            return DrawnCheck::new()
                .tone(DrawnCheckTone::Success)
                .entrance(DrawnCheckEntrance::Draw)
                .into_any_element();
        }
        if status == PlanStatus::Running {
            return LoaderIcon::new()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_4()
                        .animate(Animation::Spin),
                )
                .into_any_element();
        }
        if status == PlanStatus::Waiting {
            return HourglassIcon::new()
                .look(Look::new().text_color(theme().warning_foreground).size_4())
                .into_any_element();
        }
        if status == PlanStatus::Skipped {
            return MinusIcon::new()
                .look(Look::new().text_color(theme().muted_foreground).size_4())
                .into_any_element();
        }
        div()
            .look(
                Look::new()
                    .ring(theme().hairline, theme().foreground.opacity(0.25))
                    .size_3p5()
                    .rounded_full(),
            )
            .into_any_element()
    }
}

pub struct PlanTile {
    key: Key,
    steps: Vec<PlanStatus>,
    done_count: i32,
}

component!(PlanTile);

#[allow(dead_code)]
impl PlanTile {
    #[track_caller]
    pub fn new(steps: Vec<PlanStatus>) -> Self {
        Self {
            key: Key::here(),
            steps,
            done_count: 0,
        }
    }

    pub fn done_count(mut self, done_count: i32) -> Self {
        self.done_count = done_count;
        self
    }
}

impl RenderOnce for PlanTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            steps, done_count, ..
        } = self;

        let copy = &TILES.plan;
        let done_count_value = f64::from(done_count);
        let text = PLAN_STEPS.len();
        Tile::new(copy).child(
            div()
                .look(Look::new().flex().flex_col().gap_2())
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .items_baseline()
                                .gap_1()
                                .px_2()
                                .text_xs()
                                .line_height(rems(1.0))
                                .tabular(),
                        )
                        .child(MotionNumber::new().value(done_count_value))
                        .child(div().child(format!("of {text} done"))),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_0p5())
                        .role(Role::List)
                        .aria_label("Plan")
                        .children((0..).zip(PLAN_STEPS.iter().copied()).map(|(index, title)| {
                            let status = steps[usize::try_from(index).unwrap_or_default()];
                            div()
                                .id(title)
                                .look(cn([
                                    Look::new()
                                        .flex()
                                        .h_8()
                                        .items_center()
                                        .gap_2p5()
                                        .rounded(theme().radius_lg)
                                        .px_2()
                                        .text_size(px(13.0))
                                        .transition(
                                            Moves::COLORS | Moves::SHADOW,
                                            200,
                                            Curve::Default,
                                        ),
                                    lifted_of(status).unwrap_or_default(),
                                ]))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .size(px(18.0))
                                                .flex_shrink_0()
                                                .items_center()
                                                .justify_center(),
                                        )
                                        .child(
                                            Swap::new().swap_key(plan_status_text(status)).content(
                                                {
                                                    let status = status.clone();
                                                    move || StepGlyph::new(status)
                                                },
                                            ),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(cn([
                                            Look::new().min_w_0().flex_1().truncate().transition(
                                                Moves::COLORS,
                                                200,
                                                Curve::Default,
                                            ),
                                            muted_of(status).unwrap_or_default(),
                                        ]))
                                        .child(
                                            div()
                                                .look(Look::new().sr_only())
                                                .child(status_word_entry_of(status))
                                                .child(": "),
                                        )
                                        .child(title),
                                )
                                .into_any_element()
                        })),
                ),
        )
    }
}
