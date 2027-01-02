use gpui::Empty;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ARRIVE: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

fn dot_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .size_1p5()
        .rounded_full()
}

fn hidden_scale_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 1.0;
    }
    0.4
}

fn dot_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let hidden_scale = hidden_scale_of(should_reduce_motion);
    let hidden = Target {
        opacity: Some(0.0),
        scale: Some(hidden_scale),
        ..Target::NONE
    };
    let shown = Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    };
    PresenceMotion {
        initial: hidden,
        animate: shown,
        exit: hidden,
        transition: ARRIVE,
        delay: 0.0,
        exit_transition: LEAVE,
        exit_delay: 0.0,
    }
}

pub struct UnreadDot {
    key: Key,
    is_unread: bool,
    look: Option<Look>,
}

component!(UnreadDot);
ndekoui_gpui::default_new!(UnreadDot);

#[allow(dead_code)]
impl UnreadDot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_unread: false,
            look: None,
        }
    }

    pub fn is_unread(mut self, is_unread: bool) -> Self {
        self.is_unread = is_unread;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for UnreadDot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_unread, look, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = dot_motion_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_unread, motion);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([dot_look(), caller_looks]);
        if presence.is_mounted() {
            div()
                .look(cn([looks, presence.look()]))
                .data("aria-hidden", true)
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}
