use gpui::{Empty, FocusHandle};
use ndekoui_gpui::icons::{ImageIcon, PlusIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, SpringOptions, Target, Transition, use_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::cursor::{Cursor, CursorVariants};

const FADE_IN: Transition = Transition::tween(0.15, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const FOLLOW_SPRING: SpringOptions = SpringOptions {
    bounce: Some(0.001),
    ..SpringOptions::NONE
};

const SHRUNK: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.3),
    ..Target::NONE
};

const FULL: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const CURSOR_VARIANTS: CursorVariants = CursorVariants {
    initial: SHRUNK,
    animate: FULL,
    exit: SHRUNK,
};

const LABEL_SPRING: Transition = Transition::Spring(SpringOptions {
    stiffness: Some(550.0),
    damping: Some(30.0),
    rest_speed: Some(10.0),
    ..SpringOptions::NONE
});

const LABEL_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

fn label_look_of(opacity: f64, scale: f64, reduces_motion: bool) -> Target {
    let scale = (!reduces_motion).then_some(scale);
    Target {
        opacity: Some(opacity),
        scale,
        opacity_transition: Some(LABEL_FADE),
        ..Target::NONE
    }
}

fn label_motion_of(reduces_motion: bool) -> PresenceMotion {
    let hidden = label_look_of(0.0, 0.6, reduces_motion);
    PresenceMotion {
        initial: hidden,
        animate: label_look_of(1.0, 1.0, reduces_motion),
        exit: hidden,
        transition: LABEL_SPRING,
        delay: 0.0,
        exit_transition: LABEL_SPRING,
        exit_delay: 0.0,
    }
}

fn pill_size_of(is_hovering: bool) -> Look {
    if is_hovering {
        return Look::new().w(px(80.0)).h(px(32.0));
    }
    Look::new().w(px(16.0)).h(px(16.0))
}

fn pill_style_of(is_hovering: bool, reduces_motion: bool) -> Look {
    let size = pill_size_of(is_hovering);
    if reduces_motion {
        return size;
    }
    cn([
        size,
        Look::new().transition(Moves::SIZE, 300, Curve::Bezier(0.25, 0.1, 0.35, 1.0)),
    ])
}

fn is_point_inside(rect: &page::Rect, x: f64, y: f64) -> bool {
    let right = rect.origin.x + rect.size.width;
    let bottom = rect.origin.y + rect.size.height;
    let is_within_x = x >= rect.origin.x && x <= right;
    let is_within_y = y >= rect.origin.y && y <= bottom;
    is_within_x && is_within_y
}

struct PillLabel {
    key: Key,
    is_shown: bool,
    reduces_motion: bool,
}

component!(PillLabel);

impl PillLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_shown: false,
            reduces_motion: false,
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn reduces_motion(mut self, reduces_motion: bool) -> Self {
        self.reduces_motion = reduces_motion;
        self
    }
}

impl RenderOnce for PillLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_shown,
            reduces_motion,
            ..
        } = self;

        let presence = use_presence(window, cx, is_shown, label_motion_of(reduces_motion));

        if presence.is_mounted() {
            div()
                .look(cn([
                    Look::new().flex().w_full().items_center().justify_center(),
                    presence.look(),
                ]))
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().background)
                                .flex()
                                .items_center()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child("More ")
                        .child(PlusIcon::new().look(Look::new().ml_1().size_4())),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

pub struct Cursor1 {
    key: Key,
}

component!(Cursor1);
ndekoui_gpui::default_new!(Cursor1);

#[allow(dead_code)]
impl Cursor1 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Cursor1 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_hovering = use_signal(window, cx, || false);
        let target = use_signal(window, cx, || None::<FocusHandle>);
        let prefers_reduced_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = prefers_reduced_motion();

        let follow = move |(x, y): (f64, f64)| {
            let element = target.peek().clone();
            let Some(element) = element else {
                return;
            };
            let Ok(rect) = page::rect_of(&element) else {
                return;
            };
            let is_inside = is_point_inside(&rect, x, y);
            if is_inside != *is_hovering.peek() {
                is_hovering.set(is_inside);
            }
        };
        let pill_style = pill_style_of(is_hovering(), reduces_motion);

        div()
            .look(
                Look::new()
                    .flex()
                    .h(px(400.0))
                    .w_full()
                    .items_center()
                    .justify_center(),
            )
            .child(
                Cursor::new()
                    .attach_to_parent(true)
                    .variants(CURSOR_VARIANTS)
                    .spring_config(FOLLOW_SPRING)
                    .transition(FADE_IN)
                    .on_position_change(follow)
                    .child(
                        div()
                            .look(cn([
                                pill_style,
                                Look::new()
                                    .bg(theme().foreground.opacity(0.7))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .backdrop_blur(px(12.0)),
                            ]))
                            .child(
                                PillLabel::new()
                                    .is_shown(is_hovering())
                                    .reduces_motion(reduces_motion),
                            ),
                    ),
            )
            .child(
                html::tag()
                    .on_mounted(move |event| target.set(Some(event)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().primary.opacity(0.1))
                                    .flex()
                                    .h(rems(13.0))
                                    .w_48()
                                    .flex_col()
                                    .justify_between()
                                    .rounded(theme().radius_xl)
                                    .p_4(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .gem_plate(theme().primary)
                                            .size_9()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_lg),
                                    )
                                    .child(ImageIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Riverside market"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Poster series, 2025"),
                                    ),
                            ),
                    ),
            )
    }
}
