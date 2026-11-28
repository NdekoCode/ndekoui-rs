//! A slider beside number fields, as ndekoui's `useSliderWithInput`: the
//! slider's values and the fields' drafts follow each other, a typed number
//! stays in range and between its neighbours, and a reset brings the
//! default values back.

#![allow(dead_code, reason = "a project calls it where it draws one")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::slider_input::{
    allowed_value, is_decimal_draft, shows_reset, texts_of, typed_number,
};

/// The bounds and the starting values of a slider with fields.
#[derive(Clone, Debug, PartialEq)]
pub struct SliderWithInputOptions {
    /// The smallest value, 0 by default.
    pub min_value: f64,
    /// The largest value, 100 by default.
    pub max_value: f64,
    /// The values the slider starts with, the minimum when left out.
    pub initial_value: Option<Vec<f64>>,
    /// The values a reset brings back, the minimum when left out.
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

/// The slider's values and the fields' drafts, with the handlers that keep
/// them in step.
#[derive(Clone, Copy)]
pub struct SliderWithInput {
    /// The slider's values.
    pub slider_value: Signal<Vec<f64>>,
    /// The text of each field.
    pub input_values: Signal<Vec<String>>,
    /// Whether the values left their default, so a reset shows.
    pub show_reset: Signal<bool>,
    values: RwSignal<Vec<f64>>,
    texts: RwSignal<Vec<String>>,
    defaults: StoredValue<Vec<f64>>,
    min_value: f64,
    max_value: f64,
}

impl SliderWithInput {
    /// Takes the field's draft at `index` as the thumb's value, kept in
    /// range and between its neighbours, or puts the thumb's value back in
    /// the field when the draft reads as no number. Call it when the field
    /// loses the focus or Enter is pressed.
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

    /// Keeps the field's draft at `index` while it reads as a decimal
    /// number being typed. For the field's `on:input`.
    pub fn handle_input_change(&self, event: &ev::Event, index: usize) {
        let draft = event_target_value(event);
        let is_draft = is_decimal_draft(&draft);
        if !is_draft {
            return;
        }
        self.texts.update(|texts| replace_at(texts, index, draft));
    }

    /// Takes the slider's new values, and writes them in the fields. For the
    /// slider's `on_value_change`.
    pub fn handle_slider_change(&self, next_values: Vec<f64>) {
        let next_texts = texts_of(&next_values);
        self.values.set(next_values);
        self.texts.set(next_texts);
    }

    /// Brings the default values back.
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

/// A slider beside number fields, starting at `options.initial_value`.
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
