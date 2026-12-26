#![allow(dead_code, reason = "a project calls it where it draws one")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::slider_input::{
    allowed_value, is_decimal_draft, shows_reset, texts_of, typed_number,
};

#[derive(Clone, Debug, PartialEq)]
pub struct SliderWithInputOptions {
    pub min_value: f64,
    pub max_value: f64,
    pub initial_value: Option<Vec<f64>>,
    pub default_value: Option<Vec<f64>>,
}

impl Default for SliderWithInputOptions {
    fn default() -> Self {
        Self {
            min_value: 0.0,
            max_value: 100.0,
            initial_value: None,
            default_value: None,
        }
    }
}

#[derive(Clone, Copy)]
pub struct SliderWithInput {
    pub slider_value: Signal<Vec<f64>>,
    pub input_values: Signal<Vec<String>>,
    pub show_reset: Signal<bool>,
    values: RwSignal<Vec<f64>>,
    texts: RwSignal<Vec<String>>,
    defaults: StoredValue<Vec<f64>>,
    min_value: f64,
    max_value: f64,
}

impl SliderWithInput {
    pub fn validate_and_update_value(&self, raw_value: &str, index: usize) {
        let current = self.values.get_untracked();
        let Some(typed) = typed_number(raw_value) else {
            let current_texts = texts_of(&current);
            let restored = current_texts.get(index).cloned().unwrap_or_default();
            self.texts
                .update(|texts| replace_at(texts, index, restored));
            return;
        };
        let allowed = allowed_value(typed, index, &current, self.min_value, self.max_value);
        let allowed_texts = texts_of(&[allowed]);
        let allowed_text = allowed_texts.into_iter().next().unwrap_or_default();
        self.values
            .update(|values| replace_at(values, index, allowed));
        self.texts
            .update(|texts| replace_at(texts, index, allowed_text));
    }

    pub fn handle_input_change(&self, event: &ev::Event, index: usize) {
        let draft = event_target_value(event);
        let is_draft = is_decimal_draft(&draft);
        if !is_draft {
            return;
        }
        self.texts.update(|texts| replace_at(texts, index, draft));
    }

    pub fn handle_slider_change(&self, next_values: Vec<f64>) {
        let next_texts = texts_of(&next_values);
        self.values.set(next_values);
        self.texts.set(next_texts);
    }

    pub fn reset_to_default(&self) {
        let defaults = self.defaults.get_value();
        let default_texts = texts_of(&defaults);
        self.values.set(defaults);
        self.texts.set(default_texts);
    }
}

fn replace_at<Item>(items: &mut [Item], index: usize, item: Item) {
    if let Some(slot) = items.get_mut(index) {
        *slot = item;
    }
}

pub fn use_slider_with_input(options: SliderWithInputOptions) -> SliderWithInput {
    let minimum = vec![options.min_value];
    let initial = options.initial_value.unwrap_or_else(|| minimum.clone());
    let defaults = options.default_value.unwrap_or(minimum);
    let initial_texts = texts_of(&initial);
    let values = RwSignal::new(initial);
    let texts = RwSignal::new(initial_texts);
    let stored_defaults = StoredValue::new(defaults);
    let show_reset = Signal::derive(move || {
        let current = values.get();
        stored_defaults.with_value(|defaults| shows_reset(&current, defaults))
    });
    SliderWithInput {
        slider_value: values.into(),
        input_values: texts.into(),
        show_reset,
        values,
        texts,
        defaults: stored_defaults,
        min_value: options.min_value,
        max_value: options.max_value,
    }
}
