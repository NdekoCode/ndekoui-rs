//! A slider beside number fields, as ndekoui's `useSliderWithInput`: the
//! slider's values and the fields' drafts follow each other, a typed number
//! stays in range and between its neighbours, and a reset brings the
//! default values back.

#![allow(dead_code, reason = "a project calls it where it draws one")]

use dioxus::prelude::*;
use ndekoui_dioxus::slider_input::{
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
#[derive(Clone, Copy, PartialEq)]
pub struct SliderWithInput {
    /// The slider's values.
    pub slider_value: Signal<Vec<f64>>,
    /// The text of each field.
    pub input_values: Signal<Vec<String>>,
    /// Whether the values left their default, so a reset shows.
    pub show_reset: Memo<bool>,
    defaults: CopyValue<Vec<f64>>,
    min_value: f64,
    max_value: f64,
}

impl SliderWithInput {
    /// Takes the field's draft at `index` as the thumb's value, kept in
    /// range and between its neighbours, or puts the thumb's value back in
    /// the field when the draft reads as no number. Call it when the field
    /// loses the focus or Enter is pressed.
    pub fn validate_and_update_value(&self, raw_value: &str, index: usize) {
        let current = self.slider_value.peek().clone();
        let mut texts = self.input_values;
        let Some(typed) = typed_number(raw_value) else {
            let current_texts = texts_of(&current);
            let restored = current_texts.get(index).cloned().unwrap_or_default();
            replace_at(&mut texts.write(), index, restored);
            return;
        };
        let allowed = allowed_value(typed, index, &current, self.min_value, self.max_value);
        let allowed_texts = texts_of(&[allowed]);
        let allowed_text = allowed_texts.into_iter().next().unwrap_or_default();
        let mut values = self.slider_value;
        replace_at(&mut values.write(), index, allowed);
        replace_at(&mut texts.write(), index, allowed_text);
    }

    /// Keeps the field's draft at `index` while it reads as a decimal
    /// number being typed. For the field's `oninput`.
    pub fn handle_input_change(&self, event: &FormEvent, index: usize) {
        let draft = event.value();
        let is_draft = is_decimal_draft(&draft);
        if !is_draft {
            return;
        }
        let mut texts = self.input_values;
        replace_at(&mut texts.write(), index, draft);
    }

    /// Takes the slider's new values, and writes them in the fields. For the
    /// slider's `on_value_change`.
    pub fn handle_slider_change(&self, next_values: Vec<f64>) {
        let next_texts = texts_of(&next_values);
        let mut values = self.slider_value;
        values.set(next_values);
        let mut texts = self.input_values;
        texts.set(next_texts);
    }

    /// Brings the default values back.
    pub fn reset_to_default(&self) {
        let defaults = self.defaults.peek().clone();
        let default_texts = texts_of(&defaults);
        let mut values = self.slider_value;
        values.set(defaults);
        let mut texts = self.input_values;
        texts.set(default_texts);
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
    let initial = options
        .initial_value
        .clone()
        .unwrap_or_else(|| minimum.clone());
    let defaults = options.default_value.clone().unwrap_or(minimum);
    let values = use_signal(|| initial.clone());
    let texts = use_signal(|| texts_of(&initial));
    let stored_defaults = use_hook(|| CopyValue::new(defaults));
    let show_reset = use_memo(move || {
        let current = values.read();
        let defaults = stored_defaults.read();
        shows_reset(&current, &defaults)
    });
    SliderWithInput {
        slider_value: values,
        input_values: texts,
        show_reset,
        defaults: stored_defaults,
        min_value: options.min_value,
        max_value: options.max_value,
    }
}
