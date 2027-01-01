use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::LoaderIcon;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::Button;

const SAVE_DURATION_MS: u64 = 1000;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

fn spinner_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
}

fn label_shown_look() -> Look {
    Look::new().opacity(1.0).blur(px(0.0))
}

fn label_hidden_look() -> Look {
    Look::new().opacity(0.0).blur(px(2.0))
}

fn fade_shown_look() -> Look {
    Look::new().opacity(1.0)
}

fn fade_hidden_look() -> Look {
    Look::new().opacity(0.0)
}

const SPINNER_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SPINNER_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SPINNER_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SPINNER_HIDDEN,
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

fn spinner_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SPINNER_VARIANTS
}

fn fade_look_of(is_saving: bool) -> Look {
    if is_saving {
        return fade_hidden_look();
    }
    fade_shown_look()
}

fn label_look_of(is_saving: bool, should_reduce_motion: bool) -> Look {
    if should_reduce_motion {
        return fade_look_of(is_saving);
    }
    if is_saving {
        return label_hidden_look();
    }
    label_shown_look()
}

fn label_style_of(is_saving: bool, should_reduce_motion: bool, is_live: bool) -> Look {
    let look = label_look_of(is_saving, should_reduce_motion);
    if !is_live {
        return look;
    }
    let moves = Moves::OPACITY | Moves::MOVE;
    look.transition(moves, 150, Curve::Bezier(0.2, 0.0, 0.0, 1.0))
}

pub struct Button14 {
    key: Key,
}

component!(Button14);
ndekoui_gpui::default_new!(Button14);

#[allow(dead_code)]
impl Button14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_saving = use_signal(window, cx, || false);
        let is_live = use_signal(window, cx, || false);
        use_effect(window, cx, {
            let is_live = is_live.clone();
            move || is_live.set(true)
        });
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let spinner_variants = spinner_variants_of(should_reduce_motion());
        let spinner = use_presence(window, cx, is_saving(), spinner_variants);
        use_cleanup_effect(window, cx, {
            let is_saving = is_saving.clone();
            move || {
                if !is_saving() {
                    return;
                }
                let timeout = start_timeout(
                    {
                        let is_saving = is_saving.clone();
                        move || is_saving.set(false)
                    },
                    SAVE_DURATION_MS,
                );
                on_cleanup(move || timeout.clear());
            }
        });
        let label_style = label_style_of(is_saving(), should_reduce_motion(), is_live());
        Button::new()
            .look(Look::new().when_data("disabled", |look| look.opacity(1.0)))
            .on_click({
                let is_saving = is_saving.clone();
                move |_| is_saving.set(true)
            })
            .disabled(is_saving())
            .focusable_when_disabled(true)
            .child(div().look(label_style).child("Save changes"))
            .when(spinner.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([spinner_look(), spinner.look()]))
                        .child(LoaderIcon::new().look(Look::new().animate(Animation::Spin)))
                        .carried(spinner),
                )
            })
    }
}
