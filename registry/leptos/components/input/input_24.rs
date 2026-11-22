use leptos::prelude::*;
use ndekoui_leptos::icons::CircleXIcon;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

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
pub fn Input24() -> impl IntoView {
    let project_name = RwSignal::new("Q3 launch plan".to_string());
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = move || swap_variants_of(should_reduce_motion.get());
    let has_value = move || !project_name.get().is_empty();
    let presence = use_presence(Signal::derive(has_value), Signal::derive(swap_variants));
    let value = Signal::derive(move || project_name.get());
    let change_project_name = move |value: String| project_name.set(value.clone());
    let clear_project_name = move |_| {
        project_name.set("".to_string());
        if let Some(element) = input_ref.get_untracked() {
            let _ = element.focus();
        }
    };
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Project name"</FieldLabel>
            <div class="relative">
                <Input
                    node_ref=input_ref
                    class="pe-8"
                    attr:placeholder="Name your project"
                    value=value
                    on_value_change=change_project_name
                />
                <Show when=move || presence.is_mounted()>
                    <button
                        type="button"
                        class=FIELD_BUTTON
                        on:click=clear_project_name
                        aria-label="Clear project name"
                        style=move || presence.style()
                        node_ref=presence.node()
                    >
                        <CircleXIcon class="size-4" />
                    </button>
                </Show>
            </div>
        </Field>
    }
}
