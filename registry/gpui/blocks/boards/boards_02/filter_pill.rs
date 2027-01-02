use gpui::Role;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, FADE};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn pill_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .h_10()
        .items_center()
        .gap_3()
        .rounded_full()
        .pr_1p5()
        .pl_4()
        .text_size(px(13.0))
}

const PILL_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const PILL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    y: Some(8.0),
    scale: Some(0.97),
    ..Target::NONE
};

const PILL_SHOWN: Target = Target {
    opacity: Some(1.0),
    y: Some(0.0),
    scale: Some(1.0),
    ..Target::NONE
};

const PILL_PRESENCE: PresenceMotion = PresenceMotion {
    initial: PILL_HIDDEN,
    animate: PILL_SHOWN,
    exit: PILL_HIDDEN,
    transition: FADE,
    delay: 0.0,
    exit_transition: PILL_OUT,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const PILL_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: FADE,
    delay: 0.0,
    exit_transition: PILL_OUT,
    exit_delay: 0.0,
};

fn pill_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return PILL_FADE;
    }
    PILL_PRESENCE
}

fn hidden_label_of(count: usize) -> &'static str {
    if count == 1 {
        return "task hidden by filters";
    }
    "tasks hidden by filters"
}

pub struct FilterPill {
    key: Key,
    hidden_count: usize,
    on_clear: EventHandler<()>,
}

component!(FilterPill);
ndekoui_gpui::default_new!(FilterPill);

#[allow(dead_code)]
impl FilterPill {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            hidden_count: 0,
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn hidden_count(mut self, hidden_count: usize) -> Self {
        self.hidden_count = hidden_count;
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for FilterPill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            hidden_count,
            on_clear,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = pill_motion_of(should_reduce_motion());
        let is_visible = hidden_count > 0;
        let presence = use_presence(window, cx, is_visible, motion);
        let count_value = hidden_count as f64;
        let hidden_label = hidden_label_of(hidden_count);
        div()
            .look(
                Look::new()
                    .pointer_events_none()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_4()
                    .z(10)
                    .flex()
                    .justify_center()
                    .px_4(),
            )
            .when(presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([pill_look(), presence.look()]))
                        .role(Role::Status)
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_1())
                                .child(
                                    MotionNumber::new()
                                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                                        .value(count_value),
                                )
                                .child(
                                    WordRoll::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .text(hidden_label)
                                        .value(count_value),
                                ),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_clear.call(()))
                                .child(XIcon::new())
                                .child("Clear filters"),
                        )
                        .carried(presence),
                )
            })
    }
}
