use dioxus::prelude::*;
use ndekoui_dioxus::icons::CircleXIcon;
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const FIELD_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 absolute inset-y-0 end-1 my-auto flex size-6 items-center justify-center rounded-md outline-none transition-[color,background-color,box-shadow] focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50";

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

/// A clear button that appears with a value and empties the field.
#[component]
pub fn Input24() -> Element {
    let mut project_name = use_signal(|| "Q3 launch plan".to_string());
    let mut input_ref = use_signal(|| None::<std::rc::Rc<MountedData>>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = swap_variants_of(should_reduce_motion());
    let has_value = !project_name().is_empty();
    let presence = use_presence(has_value, swap_variants);
    let change_project_name = move |value: String| project_name.set(value.clone());
    let clear_project_name = move |_| {
        project_name.set("".to_string());
        if let Some(element) = input_ref() {
            spawn(async move {
                let _ = element.set_focus(true).await;
            });
        }
    };
    rsx! {
        Field { class: "w-full max-w-xs",
            FieldLabel { "Project name" }
            div { class: "relative",
                Input {
                    onmounted: move |event: MountedEvent| input_ref.set(Some(event.data())),
                    class: "pe-8",
                    placeholder: "Name your project",
                    value: "{project_name()}",
                    on_value_change: change_project_name,
                }
                if presence.is_mounted() {
                    button {
                        r#type: "button",
                        class: FIELD_BUTTON,
                        onclick: clear_project_name,
                        aria_label: "Clear project name",
                        style: presence.style(),
                        "data-ndekoui-presence": presence.mark(),
                        onmounted: move |event| presence.on_mounted(event),
                        CircleXIcon { class: "size-4" }
                    }
                }
            }
        }
    }
}
