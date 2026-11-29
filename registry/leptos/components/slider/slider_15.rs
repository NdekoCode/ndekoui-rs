use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::RotateCcwIcon;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_id;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_slider_with_input::{
    SliderWithInputOptions, use_slider_with_input,
};
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

const MIN_TEMPERATURE: i32 = 0;

const MAX_TEMPERATURE: i32 = 2;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const RESET_VARIANTS: PresenceMotion = PresenceMotion {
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

fn reset_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    RESET_VARIANTS
}

/// A temperature field and slider with a reset that appears once changed.
#[component]
pub fn Slider15() -> impl IntoView {
    let input_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let reset_variants = move || reset_variants_of(should_reduce_motion.get());
    let slider = use_slider_with_input(SliderWithInputOptions {
        min_value: f64::from(MIN_TEMPERATURE),
        max_value: f64::from(MAX_TEMPERATURE),
        initial_value: Some(vec![1.25]),
        default_value: Some(vec![1.0]),
    });
    let slider_value = slider.slider_value;
    let input_values = slider.input_values;
    let show_reset = slider.show_reset;
    let presence = use_presence(
        Signal::derive(move || show_reset.get()),
        Signal::derive(reset_variants),
    );
    let value_change_handler = move |value: Vec<f64>| slider.handle_slider_change(value);
    let class = StoredValue::new(cn(&[&button_variants(
        ButtonVariant::Ghost,
        ButtonSize::IconSm,
    )]));
    let value = Signal::derive(move || input_values.get()[0].clone());
    let min_temperature_value = f64::from(MIN_TEMPERATURE);
    let max_temperature_value = f64::from(MAX_TEMPERATURE);
    let thumb_labels = vec!["Temperature".to_string()];
    let commit_temperature =
        move || slider.validate_and_update_value(&input_values.get_untracked()[0], 0);
    let commit_on_enter = move |event: leptos::ev::KeyboardEvent| {
        if event.key() != "Enter" {
            return;
        }
        commit_temperature();
    };
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <div class="flex items-center justify-between gap-2">
                <Label attr:r#for=input_id.clone()>"Temperature"</Label>
                <div class="flex items-center gap-1">
                    <span class="flex size-7">
                        <Show when=move || presence.is_mounted()>
                            <span
                                class="flex"
                                style=move || presence.style()
                                node_ref=presence.node()
                            >
                                <Tooltip>
                                    <TooltipTrigger
                                        class=class.get_value()
                                        attr:aria-label="Reset to default"
                                        on_click=move |_| slider.reset_to_default()
                                    >
                                        <RotateCcwIcon />
                                    </TooltipTrigger>
                                    <TooltipContent>"Reset to default"</TooltipContent>
                                </Tooltip>
                            </span>
                        </Show>
                    </span>
                    <Input
                        id=input_id.clone()
                        size=ControlSize::Sm
                        class="w-12 tabular-nums"
                        attr:r#type="text"
                        attr:inputmode="decimal"
                        value=value
                        on:input=move |event| slider.handle_input_change(&event, 0)
                        on:blur=move |_| commit_temperature()
                        on:keydown=commit_on_enter
                    />
                </div>
            </div>
            <Slider
                value=slider_value
                on_value_change=value_change_handler
                min=min_temperature_value
                max=max_temperature_value
                step=0.01
                thumb_labels=thumb_labels
            />
        </div>
    }
}
