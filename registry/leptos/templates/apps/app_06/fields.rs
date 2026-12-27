use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::input::Input;
use crate::components::ui::slider::Slider;

use super::data::PAINTS;
use super::dom::hold_typing;
use super::model::Field;
use super::store::{Store, act};

const SWATCH: &str = "has-checked:ring-primary has-focus-visible:ring-ring relative grid size-8 cursor-pointer place-items-center rounded-full ring-2 ring-transparent transition-[box-shadow,scale] duration-150 active:scale-[0.94] motion-reduce:active:scale-100";

const DOT: &str = "size-6 rounded-full shadow-[inset_0_0_0_1px_rgb(0_0_0/0.12)] dark:shadow-[inset_0_0_0_1px_rgb(255_255_255/0.16)]";

fn step_of(event: &ev::KeyboardEvent) -> f64 {
    let mut step = 1.0;
    if event.shift_key() {
        step = 10.0;
    }
    match event.key().as_str() {
        "ArrowUp" => step,
        "ArrowDown" => -step,
        _ => 0.0,
    }
}

#[component]
pub fn NumberInput(store: Store, field: Field, #[prop(into)] value: Signal<f64>) -> impl IntoView {
    let typed = RwSignal::new(None::<String>);
    let shown = Signal::derive(move || {
        let typed = typed.get();
        typed.unwrap_or_else(|| value.get().round().to_string())
    });
    let change = move |text: String| {
        let number = text.trim().parse::<i32>();
        typed.set(Some(text));
        if let Ok(number) = number {
            let number = f64::from(number);
            act(store, |studio| studio.set_field(field, number));
        }
    };
    let press = move |event: ev::KeyboardEvent| {
        hold_typing(&event);
        let step = step_of(&event);
        if step == 0.0 {
            return;
        }
        event.prevent_default();
        typed.set(None);
        let value = value.get_untracked().round();
        act(store, |studio| studio.set_field(field, value + step));
    };
    view! {
        <label class="flex items-center gap-2">
            <span class="text-muted-foreground w-11 shrink-0 text-xs">{field.name()}</span>
            <Input
                attr:inputmode="numeric"
                class="h-8 min-w-0 flex-1 tabular-nums"
                value=shown
                on_value_change=change
                on:keydown=press
                on:blur=move |_| typed.set(None)
            />
        </label>
    }
}

#[component]
pub fn RangeField(
    label: &'static str,
    #[prop(into)] value: Signal<f64>,
    #[prop(into)] max: Signal<f64>,
    unit: &'static str,
    #[prop(into)] on_change: Callback<f64>,
) -> impl IntoView {
    let values = Signal::derive(move || vec![value.get()]);
    let change = move |values: Vec<f64>| {
        if let Some(value) = values.first() {
            on_change.run(*value);
        }
    };
    view! {
        <div class="flex flex-col gap-2">
            <div class="flex items-center justify-between text-xs">
                <span class="text-muted-foreground">{label}</span>
                <span class="tabular-nums">
                    {move || value.get().round().to_string()} {unit}
                </span>
            </div>
            <Slider
                class="px-2"
                value=values
                max=max
                thumb_labels=vec![label.to_string()]
                on_value_change=change
            />
        </div>
    }
}

fn swatch(store: Store, chosen: Memo<Option<usize>>, index: usize) -> impl IntoView {
    let paint = &PAINTS[index];
    view! {
        <label class=SWATCH title=paint.name>
            <input
                type="radio"
                name="shape-fill"
                class="sr-only"
                aria-label=paint.name
                prop:checked=move || chosen.get() == Some(index)
                on:change=move |_| act(store, |studio| studio.set_paint(index))
                on:keydown=move |event| hold_typing(&event)
            />
            <span class=DOT style=format!("background-color:{}", paint.value)></span>
        </label>
    }
}

#[component]
pub fn PaintField(store: Store, chosen: Memo<Option<usize>>) -> impl IntoView {
    let swatches = (0..PAINTS.len()).map(|index| swatch(store, chosen, index));
    let swatches = swatches.collect_view();
    view! {
        <fieldset>
            <legend class="text-muted-foreground mb-2 text-xs">"Fill"</legend>
            <div class="-mx-0.5 grid w-fit grid-cols-4 gap-1">{swatches}</div>
        </fieldset>
    }
}
