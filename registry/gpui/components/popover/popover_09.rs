use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::paint;
use ndekoui_gpui::popover::{
    PopoverArrow, PopoverDescription, PopoverPopup, PopoverPortal, PopoverPositioner, PopoverTitle,
};
use ndekoui_gpui::position::{Anchor, use_anchor};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::recipes::popup_transition;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverTrigger, Side};

#[derive(Clone)]
struct TourStep {
    title: &'static str,
    description: &'static str,
}

const TOUR_STEPS: [TourStep; 4] = [
    TourStep {
        title: "Your workspace",
        description: "This is your new workspace. Your projects, recent activity and settings all live here.",
    },
    TourStep {
        title: "Quick actions",
        description: "Use the toolbar above to create a project, invite a teammate or open the settings.",
    },
    TourStep {
        title: "Help center",
        description: "The support icon in the top right corner opens the help center and the documentation.",
    },
    TourStep {
        title: "Command palette",
        description: "Press ⌘K to open the command palette, the arrow keys to move and Enter to run an action.",
    },
];

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const TEXT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn tile_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .text_color(theme().muted_foreground)
        .flex()
        .size_10()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn popup_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .w_64()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_3()
        .text_size(px(13.0))
}
fn arrow_look() -> Look {
    Look::new()
        .flex()
        .fill(theme().popover)
        .stroke(theme().border)
        .transition(Moves::SIZE | Moves::OPACITY, 250, Curve::OutStrong)
        .when_data("side=bottom", |look| look.top(px(-6.0)))
        .when_data("side=top", |look| look.bottom(px(-6.0)).rotate(180.0))
        .when_data("side=left", |look| look.right(px(-9.0)).rotate(90.0))
        .when_data("side=right", |look| look.left(px(-9.0)).rotate(-90.0))
        .starting(|look| look.opacity(0.0))
}

fn text_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    TEXT_VARIANTS
}

fn next_label_of(is_last_step: bool) -> &'static str {
    if is_last_step {
        return "Start over";
    }
    "Next"
}

fn side_of(step_index: usize) -> Side {
    let is_left_column = step_index.is_multiple_of(2);
    if is_left_column {
        return Side::Left;
    }
    Side::Right
}

pub struct Popover09 {
    key: Key,
}

component!(Popover09);
ndekoui_gpui::default_new!(Popover09);

#[allow(dead_code)]
impl Popover09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Popover09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step_index = use_signal(window, cx, || 0_usize);
        let tile_anchors: [Anchor; 4] = [
            use_anchor(window, cx),
            use_anchor(window, cx),
            use_anchor(window, cx),
            use_anchor(window, cx),
        ];
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let text_variants = text_variants_of(should_reduce_motion());
        let current_step = step_index();
        let step_number = current_step + 1;
        let is_last_step = step_number == TOUR_STEPS.len();
        let side = side_of(current_step);
        let anchor = tile_anchors[current_step];
        let step_swap = use_swap(window, cx, &current_step, |step_index: &usize| *step_index);
        let step_rows = step_swap.rows();
        let label_swap = use_swap(window, cx, &is_last_step, |is_last: &bool| *is_last);
        let label_rows = label_swap.rows();
        let restart_when_opening = {
            let step_index = step_index.clone();
            move |(is_open, _reason): (bool, OpenChangeReason)| {
                if !is_open {
                    return;
                }
                step_index.set(0);
            }
        };
        let show_next_step = move |_| {
            if is_last_step {
                step_index.set(0);
                return;
            }
            step_index.set(current_step + 1);
        };
        let step_number_value = step_number as f64;
        let step_count = TOUR_STEPS.len();
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let positioner_look = Look::new().z(50);
        let own_popup_look = cn([popup_look(), popup_transition()]);
        let side_key = side.as_str();
        Popover::new()
            .on_open_change(restart_when_opening)
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_center().gap_4())
                    .child(
                        div()
                            .look(Look::new().grid().grid_cols(2).gap_4())
                            .children(tile_anchors.into_iter().enumerate().map(
                                |(index, tile_anchor)| {
                                    div()
                                        .id(index)
                                        .look(tile_look())
                                        .child((index + 1).to_string())
                                        .child(tile_anchor.probe())
                                },
                            )),
                    )
                    .child(PopoverTrigger::new().look(trigger_look).child("Start tour")),
            )
            .child(
                PopoverPortal::new().child(
                    PopoverPositioner::new()
                        .look(positioner_look)
                        .anchor(anchor)
                        .side(side)
                        .side_offset(10.0)
                        .child(
                            PopoverPopup::new()
                                .look(own_popup_look)
                                .child(
                                    AnimatedSize::new()
                                        .content_look(Look::new().relative().flex())
                                        .children(step_rows.into_iter().map(|row| {
                                            StepRow::new(row.presence, text_variants)
                                                .key(row.key)
                                                .step_index(row.item)
                                        })),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .items_center()
                                                .justify_between()
                                                .gap_2(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .flex()
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(MotionNumber::new().value(step_number_value))
                                                .child(format!("/{step_count}")),
                                        )
                                        .child(
                                            Button::new()
                                                .look(
                                                    Look::new()
                                                        .h_auto()
                                                        .p_0()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .variant(ButtonVariant::Link)
                                                .size(ButtonSize::Sm)
                                                .on_click(show_next_step)
                                                .children(label_rows.into_iter().map(|row| {
                                                    LabelRow::new(row.presence, text_variants)
                                                        .key(row.key.to_string())
                                                        .is_last_step(row.item)
                                                })),
                                        ),
                                )
                                .children([side_key].into_iter().map(|arrow_side| {
                                    PopoverArrow::new()
                                        .key(arrow_side)
                                        .look(arrow_look())
                                        .child(
                                            paint::vector(12.0, 6.0)
                                                .look(cn([
                                                    Look::new().h(px(6.0)),
                                                    Look::new().w(px(12.0)),
                                                ]))
                                                .data("aria-hidden", true)
                                                .shape(
                                                    paint::path("M0 6 6 0l6 6Z")
                                                        .attribute("stroke", "none"),
                                                )
                                                .shape(
                                                    paint::points("polyline", "0,6 6,0.5 12,6")
                                                        .look(Look::new().stroke_width(px(1.0)))
                                                        .attribute("fill", "none"),
                                                ),
                                        )
                                })),
                        ),
                ),
            )
    }
}

struct StepRow {
    key: Key,
    step_index: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(StepRow);

impl StepRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            step_index: 0,
            presence,
            motion,
        }
    }

    pub fn step_index(mut self, step_index: usize) -> Self {
        self.step_index = step_index;
        self
    }
}

impl RenderOnce for StepRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step_index,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let step = &TOUR_STEPS[step_index];
        div()
            .look(cn([Look::new().flex().flex_col().gap_1(), presence.look()]))
            .child(
                PopoverTitle::new()
                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                    .child(step.title),
            )
            .child(
                PopoverDescription::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(step.description),
            )
            .carried(presence)
    }
}

struct LabelRow {
    key: Key,
    is_last_step: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_last_step: false,
            presence,
            motion,
        }
    }

    pub fn is_last_step(mut self, is_last_step: bool) -> Self {
        self.is_last_step = is_last_step;
        self
    }
}

impl RenderOnce for LabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_last_step,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let label = next_label_of(is_last_step);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(label)
            .carried(presence)
    }
}
