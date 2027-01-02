use gpui::KeyDownEvent;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::RotateCcwIcon;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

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

pub struct Slider15 {
    key: Key,
}

component!(Slider15);
ndekoui_gpui::default_new!(Slider15);

#[allow(dead_code)]
impl Slider15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let input_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reset_variants = reset_variants_of(should_reduce_motion());
        let slider = use_slider_with_input(
            window,
            cx,
            SliderWithInputOptions {
                min_value: f64::from(MIN_TEMPERATURE),
                max_value: f64::from(MAX_TEMPERATURE),
                initial_value: Some(vec![1.25]),
                default_value: Some(vec![1.0]),
            },
        );
        let slider_value = slider.slider_value;
        let input_values = slider.input_values;
        let show_reset = slider.show_reset;
        let presence = use_presence(window, cx, show_reset(), reset_variants);
        let value_change_handler = {
            let slider = slider.clone();
            move |value: Vec<f64>| slider.handle_slider_change(value)
        };
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let value = input_values()[0].clone();
        let value_2 = slider_value();
        let min_temperature_value = f64::from(MIN_TEMPERATURE);
        let max_temperature_value = f64::from(MAX_TEMPERATURE);
        let thumb_labels = vec!["Temperature".to_string()];
        let commit_temperature = {
            let slider = slider.clone();
            move || slider.validate_and_update_value(&input_values()[0], 0)
        };
        let commit_on_enter = {
            let commit_temperature = commit_temperature.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event).to_string() != "Enter" {
                    return;
                }
                commit_temperature();
            }
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(Label::new().r#for(input_id.clone()).child("Temperature"))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .child(div().look(Look::new().flex().size_7()).when(
                                presence.is_mounted(),
                                |parent| {
                                    parent.child(
                                        div()
                                            .look(cn([Look::new().flex(), presence.look()]))
                                            .child(
                                                Tooltip::new()
                                                    .child(
                                                        TooltipTrigger::new()
                                                            .look(look)
                                                            .aria_label("Reset to default")
                                                            .on_click({
                                                                let slider = slider.clone();
                                                                move |_| slider.reset_to_default()
                                                            })
                                                            .child(RotateCcwIcon::new()),
                                                    )
                                                    .child(
                                                        TooltipContent::new()
                                                            .child("Reset to default"),
                                                    ),
                                            )
                                            .carried(presence),
                                    )
                                },
                            ))
                            .child(
                                Input::new()
                                    .look(Look::new().w_12().tabular())
                                    .id(input_id)
                                    .size(ControlSize::Sm)
                                    .r#type("text")
                                    .value(value)
                                    .on_input(move |event: FormEvent| {
                                        slider.handle_input_change(&event, 0)
                                    })
                                    .on_blur(move |_| commit_temperature())
                                    .on_key_down(commit_on_enter),
                            ),
                    ),
            )
            .child(
                Slider::new()
                    .value(value_2)
                    .on_value_change(value_change_handler)
                    .min(min_temperature_value)
                    .max(max_temperature_value)
                    .step(0.01)
                    .thumb_labels(thumb_labels),
            )
    }
}
