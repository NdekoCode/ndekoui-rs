use dioxus::prelude::*;

use crate::components::ui::input::Input;
use crate::components::ui::slider::Slider;

use super::data::PAINTS;
use super::dom::hold_typing;
use super::model::Field;
use super::store::{Store, act};

const SWATCH: &str = "has-checked:ring-primary has-focus-visible:ring-ring relative grid size-8 cursor-pointer place-items-center rounded-full ring-2 ring-transparent transition-[box-shadow,scale] duration-150 active:scale-[0.94] motion-reduce:active:scale-100";

const DOT: &str = "size-6 rounded-full shadow-[inset_0_0_0_1px_rgb(0_0_0/0.12)] dark:shadow-[inset_0_0_0_1px_rgb(255_255_255/0.16)]";

fn step_of(event: &KeyboardEvent) -> f64 {
    let mut step = 1.0;
    if event.modifiers().shift() {
        step = 10.0;
    }
    match event.key() {
        Key::ArrowUp => step,
        Key::ArrowDown => -step,
        _ => 0.0,
    }
}

#[component]
pub fn NumberInput(store: Store, field: Field, value: f64) -> Element {
    let mut typed = use_signal(|| None::<String>);
    let shown = typed().unwrap_or_else(|| value.round().to_string());
    let change = move |text: String| {
        let number = text.trim().parse::<i32>();
        typed.set(Some(text));
        if let Ok(number) = number {
            let number = f64::from(number);
            act(store, |studio| studio.set_field(field, number));
        }
    };
    let press = move |event: KeyboardEvent| {
        hold_typing(&event);
        let step = step_of(&event);
        if step == 0.0 {
            return;
        }
        event.prevent_default();
        typed.set(None);
        act(store, |studio| {
            studio.set_field(field, value.round() + step)
        });
    };
    rsx! {
        label { class: "flex items-center gap-2",
            span { class: "text-muted-foreground w-11 shrink-0 text-xs", {field.name()} }
            Input {
                inputmode: "numeric",
                class: "h-8 min-w-0 flex-1 tabular-nums",
                value: shown,
                on_value_change: change,
                onkeydown: press,
                onblur: move |_| typed.set(None),
            }
        }
    }
}

#[component]
pub fn RangeField(
    label: &'static str,
    value: f64,
    max: f64,
    unit: &'static str,
    on_change: EventHandler<f64>,
) -> Element {
    let change = move |values: Vec<f64>| {
        if let Some(value) = values.first() {
            on_change.call(*value);
        }
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex items-center justify-between text-xs",
                span { class: "text-muted-foreground", "{label}" }
                span { class: "tabular-nums", "{value.round()}{unit}" }
            }
            Slider {
                class: "px-2",
                value: vec![value],
                max,
                thumb_labels: vec![label.to_string()],
                on_value_change: change,
            }
        }
    }
}

#[component]
pub fn PaintField(store: Store, chosen: Option<usize>) -> Element {
    rsx! {
        fieldset {
            legend { class: "text-muted-foreground mb-2 text-xs", "Fill" }
            div { class: "-mx-0.5 grid w-fit grid-cols-4 gap-1",
                for (index, paint) in PAINTS.iter().enumerate() {
                    label { key: "{paint.name}", class: SWATCH, title: paint.name,
                        input {
                            r#type: "radio",
                            name: "shape-fill",
                            class: "sr-only",
                            aria_label: paint.name,
                            checked: chosen == Some(index),
                            onchange: move |_| act(store, |studio| studio.set_paint(index)),
                            onkeydown: move |event| hold_typing(&event),
                        }
                        span { class: DOT, style: "background-color:{paint.value}" }
                    }
                }
            }
        }
    }
}
