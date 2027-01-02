use ndekoui_gpui::icons::{ArrowLeftIcon, ArrowRightIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger, Side};

#[derive(Clone)]
struct Tip {
    title: &'static str,
    description: &'static str,
}

const TIPS: [Tip; 5] = [
    Tip {
        title: "Welcome to your dashboard",
        description: "This is your new workspace. Your projects, recent activity and settings all live here.",
    },
    Tip {
        title: "Quick actions",
        description: "Use the toolbar above to create a project, invite a teammate or open the settings.",
    },
    Tip {
        title: "Need help?",
        description: "The support icon in the top right corner opens the help center and the documentation.",
    },
    Tip {
        title: "Keyboard shortcuts",
        description: "Press ⌘K to open the command palette, the arrow keys to move and Enter to run an action.",
    },
    Tip {
        title: "Stay updated",
        description: "Turn on notifications to hear about your projects, your team and the deadlines that matter.",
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

fn text_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    TEXT_VARIANTS
}

pub struct Popover06 {
    key: Key,
}

component!(Popover06);
ndekoui_gpui::default_new!(Popover06);

#[allow(dead_code)]
impl Popover06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Popover06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tip_index = use_signal(window, cx, || 0);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let text_variants = text_variants_of(should_reduce_motion());
        let tip_number = tip_index() + 1;
        let is_first_tip = tip_index() == 0;
        let is_last_tip = tip_number == TIPS.len();
        let swap = use_swap(window, cx, &tip_index(), |tip_index: &usize| *tip_index);
        let swap_rows = swap.rows();
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let tip_number_value = tip_number as f64;
        let text = TIPS.len();
        let show_previous_tip = {
            let is_first_tip = is_first_tip.clone();
            let tip_index = tip_index.clone();
            move |_| {
                if is_first_tip {
                    return;
                }
                tip_index.set(tip_index() - 1);
            }
        };
        let show_next_tip = {
            let is_last_tip = is_last_tip.clone();
            move |_| {
                if is_last_tip {
                    return;
                }
                tip_index.set(tip_index() + 1);
            }
        };
        Popover::new()
            .child(PopoverTrigger::new().look(look).child("Quick tour"))
            .child(
                PopoverContent::new()
                    .look(Look::new().flex().w_64().flex_col().gap_3().p_3())
                    .side(Side::Top)
                    .child(
                        AnimatedSize::new()
                            .content_look(Look::new().relative().flex())
                            .children(swap_rows.into_iter().map(|row| {
                                SwapRow::new(row.presence, text_variants)
                                    .key(row.key)
                                    .tip_index(row.item)
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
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
                                    .child(MotionNumber::new().value(tip_number_value))
                                    .child(format!("/{text}")),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().gap_0p5())
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .on_click(show_previous_tip)
                                            .disabled(is_first_tip)
                                            .focusable_when_disabled(true)
                                            .aria_label("Previous tip")
                                            .child(ArrowLeftIcon::new()),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .on_click(show_next_tip)
                                            .disabled(is_last_tip)
                                            .focusable_when_disabled(true)
                                            .aria_label("Next tip")
                                            .child(ArrowRightIcon::new()),
                                    ),
                            ),
                    ),
            )
    }
}

struct SwapRow {
    key: Key,
    tip_index: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            tip_index: 0,
            presence,
            motion,
        }
    }

    pub fn tip_index(mut self, tip_index: usize) -> Self {
        self.tip_index = tip_index;
        self
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tip_index,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let tip = &TIPS[tip_index];
        div()
            .look(cn([Look::new().flex().flex_col().gap_1(), presence.look()]))
            .child(
                div()
                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                    .child(tip.title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(tip.description),
            )
            .carried(presence)
    }
}
