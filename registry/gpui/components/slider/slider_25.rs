use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::RotateCcwIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::hooks::use_slider_with_input::{
    SliderWithInputOptions, use_slider_with_input,
};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

#[derive(Clone)]
struct Axis {
    name: &'static str,
    initial_offset: f64,
}

const AXES: [Axis; 3] = [
    Axis {
        name: "X",
        initial_offset: -2.0,
    },
    Axis {
        name: "Y",
        initial_offset: 4.0,
    },
    Axis {
        name: "Z",
        initial_offset: 2.0,
    },
];

const MIN_OFFSET: f64 = -10.0;

const MAX_OFFSET: f64 = 10.0;

const DEFAULT_OFFSET: f64 = 0.0;

fn start_offset_of(axis: &Axis, has_been_reset: bool) -> Vec<f64> {
    if has_been_reset {
        return vec![DEFAULT_OFFSET];
    }
    vec![axis.initial_offset]
}

fn first_text_of(values: &[String]) -> String {
    let first = values.first();
    first.cloned().unwrap_or_default()
}

struct AxisSlider {
    key: Key,
    name: &'static str,
    start_offset: Vec<f64>,
}

component!(AxisSlider);

impl AxisSlider {
    #[track_caller]
    pub fn new(start_offset: Vec<f64>) -> Self {
        Self {
            key: Key::here(),
            name: "",
            start_offset,
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for AxisSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            name, start_offset, ..
        } = self;

        let input_id = use_id(window, cx);
        let slider = use_slider_with_input(
            window,
            cx,
            SliderWithInputOptions {
                min_value: MIN_OFFSET,
                max_value: MAX_OFFSET,
                initial_value: Some(start_offset),
                default_value: Some(vec![DEFAULT_OFFSET]),
            },
        );
        let slider_value = slider.slider_value;
        let input_values = slider.input_values;
        let change_slider = {
            let slider = slider.clone();
            move |value: Vec<f64>| slider.handle_slider_change(value)
        };
        let offset_text = first_text_of(&input_values());
        let thumb_labels = vec![format!("{name} position")];
        let commit_offset = {
            let slider = slider.clone();
            move || {
                let typed = first_text_of(&input_values());
                slider.validate_and_update_value(&typed, 0);
            }
        };
        let commit_on_enter = {
            let commit_offset = commit_offset.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event).to_string() != "Enter" {
                    return;
                }
                commit_offset();
            }
        };
        div()
            .look(Look::new().flex().items_center().gap_3())
            .child(
                Label::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_3()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .r#for(input_id.clone())
                    .child(name),
            )
            .child(
                Slider::new()
                    .look(Look::new().flex_grow_1().descendants("*", |look| {
                        look.when_data("index", |look| look.rounded(px(5.0)))
                    }))
                    .value(slider_value())
                    .on_value_change(change_slider)
                    .min(MIN_OFFSET)
                    .max(MAX_OFFSET)
                    .thumb_labels(thumb_labels),
            )
            .child(
                Input::new()
                    .look(Look::new().w_12().flex_shrink_0().tabular())
                    .id(input_id)
                    .r#type("text")
                    .value(offset_text)
                    .on_input(move |event: FormEvent| slider.handle_input_change(&event, 0))
                    .on_blur(move |_| commit_offset())
                    .on_key_down(commit_on_enter),
            )
    }
}

pub struct Slider25 {
    key: Key,
}

component!(Slider25);
ndekoui_gpui::default_new!(Slider25);

#[allow(dead_code)]
impl Slider25 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider25 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reset_count = use_signal(window, cx, || 0);
        let count = reset_count();
        let has_been_reset = count > 0;
        let reset_position = move |_: ClickEvent| *reset_count.write() += 1;
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_4())
            .role(Role::Group)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Object position"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .children(AXES.iter().map(|axis| {
                        AxisSlider::new(start_offset_of(axis, has_been_reset))
                            .key(format!("{}-{count}", axis.name))
                            .name(axis.name)
                    })),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .variant(ButtonVariant::Outline)
                    .on_click(reset_position)
                    .child(RotateCcwIcon::new().look(Look::new().ml_neg_1().opacity(0.6)))
                    .child("Reset position"),
            )
    }
}
