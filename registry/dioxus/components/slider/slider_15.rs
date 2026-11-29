use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::RotateCcwIcon;
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_id;
use ndekoui_dioxus::use_prefers_reduced_motion;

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
pub fn Slider15() -> Element {
    let input_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let reset_variants = reset_variants_of(should_reduce_motion());
    let slider = use_slider_with_input(SliderWithInputOptions {
        min_value: f64::from(MIN_TEMPERATURE),
        max_value: f64::from(MAX_TEMPERATURE),
        initial_value: Some(vec![1.25]),
        default_value: Some(vec![1.0]),
    });
    let slider_value = slider.slider_value;
    let input_values = slider.input_values;
    let show_reset = slider.show_reset;
    let presence = use_presence(show_reset(), reset_variants);
    let value_change_handler = move |value: Vec<f64>| slider.handle_slider_change(value);
    let class = cn(&[&button_variants(ButtonVariant::Ghost, ButtonSize::IconSm)]);
    let value = input_values()[0].clone();
    let value_2 = slider_value();
    let min_temperature_value = f64::from(MIN_TEMPERATURE);
    let max_temperature_value = f64::from(MAX_TEMPERATURE);
    let thumb_labels = vec!["Temperature".to_string()];
    let commit_temperature = move || slider.validate_and_update_value(&input_values()[0], 0);
    let commit_on_enter = move |event: KeyboardEvent| {
        if event.key().to_string() != "Enter" {
            return;
        }
        commit_temperature();
    };
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            div { class: "flex items-center justify-between gap-2",
                Label { r#for: "{input_id}", "Temperature" }
                div { class: "flex items-center gap-1",
                    span { class: "flex size-7",
                        if presence.is_mounted() {
                            span {
                                class: "flex",
                                style: presence.style(),
                                "data-ndekoui-presence": presence.mark(),
                                onmounted: move |event| presence.on_mounted(event),
                                Tooltip {
                                    TooltipTrigger {
                                        class,
                                        aria_label: "Reset to default",
                                        onclick: move |_| slider.reset_to_default(),
                                        RotateCcwIcon {
                                        }
                                    }
                                    TooltipContent { "Reset to default" }
                                }
                            }
                        }
                    }
                    Input {
                        id: "{input_id}",
                        size: ControlSize::Sm,
                        class: "w-12 tabular-nums",
                        r#type: "text",
                        inputmode: "decimal",
                        value,
                        oninput: move |event: FormEvent| slider.handle_input_change(&event, 0),
                        onblur: move |_| commit_temperature(),
                        onkeydown: commit_on_enter,
                    }
                }
            }
            Slider {
                value: value_2,
                on_value_change: value_change_handler,
                min: min_temperature_value,
                max: max_temperature_value,
                step: 0.01,
                thumb_labels,
            }
        }
    }
}
