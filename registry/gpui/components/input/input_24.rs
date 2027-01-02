use gpui::FocusHandle;
use ndekoui_gpui::icons::CircleXIcon;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

fn field_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_0()
        .bottom_0()
        .right_1()
        .my_auto()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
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

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

pub struct Input24 {
    key: Key,
}

component!(Input24);
ndekoui_gpui::default_new!(Input24);

#[allow(dead_code)]
impl Input24 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input24 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let project_name = use_signal(window, cx, || "Q3 launch plan".to_string());
        let input_ref = use_signal(window, cx, || None::<FocusHandle>);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let swap_variants = swap_variants_of(should_reduce_motion());
        let has_value = !project_name().is_empty();
        let presence = use_presence(window, cx, has_value, swap_variants);
        let change_project_name = {
            let project_name = project_name.clone();
            move |value: String| project_name.set(value.clone())
        };
        let clear_project_name = {
            let input_ref = input_ref.clone();
            let project_name = project_name.clone();
            move |_| {
                project_name.set("".to_string());
                if let Some(element) = input_ref() {
                    spawn(async move {
                        control::focus(&element);
                    });
                }
            }
        };
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Project name"))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().pr_8())
                            .on_mounted(move |event: FocusHandle| input_ref.set(Some(event)))
                            .placeholder("Name your project")
                            .value(project_name())
                            .on_value_change(change_project_name),
                    )
                    .when(presence.is_mounted(), |parent| {
                        parent.child(
                            html::button()
                                .look(cn([field_button_look(), presence.look()]))
                                .on_click(clear_project_name)
                                .aria_label("Clear project name")
                                .child(CircleXIcon::new().look(Look::new().size_4()))
                                .carried(presence),
                        )
                    }),
            )
    }
}
