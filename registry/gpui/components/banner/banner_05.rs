use gpui::Empty;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowRightIcon, EclipseIcon, XIcon};
use ndekoui_gpui::motion::{CubicBezier, Length, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

const COLLAPSE_TRANSITION: Transition =
    Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const DISMISS_TRANSITION: Transition =
    Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const COLLAPSE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: COLLAPSE_TRANSITION,
    delay: 0.0,
    exit_transition: DISMISS_TRANSITION,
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
    transition: COLLAPSE_TRANSITION,
    delay: 0.0,
    exit_transition: DISMISS_TRANSITION,
    exit_delay: 0.0,
};

fn collapse_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    COLLAPSE_VARIANTS
}

pub struct Banner05 {
    key: Key,
}

component!(Banner05);
ndekoui_gpui::default_new!(Banner05);

#[allow(dead_code)]
impl Banner05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Banner05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_visible = use_signal(window, cx, || true);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let collapse_variants = collapse_variants_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_visible(), collapse_variants);
        let look = cn([
            Look::new()
                .group("group")
                .text_color(theme().primary_ink)
                .flex()
                .w_fit()
                .items_center()
                .gap_1()
                .rounded(theme().radius_sm)
                .text_size(px(13.0))
                .line_height(rems(1.25))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap(),
            focus_ring(),
        ]);
        let dismiss = move |_| is_visible.set(false);
        if presence.is_mounted() {
            div()
                .look(
                    cn([
                        Look::new()
                            .bg(theme().primary.opacity(0.06))
                            .ring(theme().hairline, theme().primary.opacity(0.15))
                            .container()
                            .w_full()
                            .overflow_hidden()
                            .rounded(theme().radius_xl)
                            .dark(|look| look.bg(theme().primary.opacity(0.1))),
                        presence.look(),
                    ]),
                )
                .child(
                    div()
                        .look(Look::new().flex().gap_2().px_4().py_3())
                        .child(
                            div()
                                .look(Look::new().flex().flex_grow_1().gap_3())
                                .child(
                                    StatusOrb::new()
                                        .tone(StatusOrbTone::Brand)
                                        .size(StatusOrbSize::Sm)
                                        .glyph(
                                            EclipseIcon::new().stroke_width(2.25).into_any_element(),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .flex_grow_1()
                                                .flex_col()
                                                .justify_between()
                                                .gap_2()
                                                .py_0p5()
                                                .at_container(px(576.0), |look| look.flex_row()),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new().text_size(px(13.0)).line_height(rems(1.25)),
                                                )
                                                .child(
                                                    "Saved views are here: keep your filters and reopen them in one click.",
                                                ),
                                        )
                                        .child(
                                            html::anchor()
                                                .look(look)
                                                .href("#")
                                                .child("Learn more")
                                                .child(
                                                    ArrowRightIcon::new()
                                                        .look(
                                                            Look::new()
                                                                .size_4()
                                                                .opacity(0.6)
                                                                .transition(Moves::MOVE, 150, Curve::Default)
                                                                .group_hover("group", |look| look.translate_x(rems(0.125))),
                                                        ),
                                                ),
                                        ),
                                ),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().my_neg_0p5().mr_neg_2())
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .aria_label("Dismiss banner")
                                .on_click(dismiss)
                                .child(XIcon::new().look(Look::new().opacity(0.6))),
                        ),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}
