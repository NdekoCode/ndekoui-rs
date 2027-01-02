#![allow(dead_code, reason = "a project calls it where it draws one")]

use ndekoui_gpui::prelude::*;
use ndekoui_gpui::slider_input::{
    allowed_value, is_decimal_draft, shows_reset, texts_of, typed_number,
};
use ndekoui_gpui::text_field::FormEvent;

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

#[derive(Clone, Copy, PartialEq)]
pub struct SliderWithInput {
    pub slider_value: Signal<Vec<f64>>,
    pub input_values: Signal<Vec<String>>,
    pub show_reset: Memo<bool>,
    defaults: CopyValue<Vec<f64>>,
    min_value: f64,
    max_value: f64,
}

impl SliderWithInput {
    pub fn validate_and_update_value(&self, raw_value: &str, index: usize) {
        let current = self.slider_value.peek().clone();
        let texts = self.input_values;
        let Some(typed) = typed_number(raw_value) else {
            let current_texts = texts_of(&current);
            let restored = current_texts.get(index).cloned().unwrap_or_default();
            replace_at(&mut texts.write(), index, restored);
            return;
        };
        let allowed = allowed_value(typed, index, &current, self.min_value, self.max_value);
        let allowed_texts = texts_of(&[allowed]);
        let allowed_text = allowed_texts.into_iter().next().unwrap_or_default();
        replace_at(&mut self.slider_value.write(), index, allowed);
        replace_at(&mut texts.write(), index, allowed_text);
    }

    pub fn handle_input_change(&self, event: &FormEvent, index: usize) {
        let draft = &event.value();
        let is_draft = is_decimal_draft(draft);
        if !is_draft {
            return;
        }
        let mut texts = self.input_values.write();
        replace_at(&mut texts, index, draft.to_string());
    }

    pub fn handle_slider_change(&self, next_values: Vec<f64>) {
        let next_texts = texts_of(&next_values);
        self.slider_value.set(next_values);
        self.input_values.set(next_texts);
    }

    pub fn reset_to_default(&self) {
        let defaults = self.defaults.peek().clone();
        self.handle_slider_change(defaults);
    }
}

fn replace_at<Item>(items: &mut [Item], index: usize, item: Item) {
    if let Some(slot) = items.get_mut(index) {
        *slot = item;
    }
}

#[track_caller]
pub fn use_slider_with_input(
    window: &mut Window,
    cx: &mut App,
    options: SliderWithInputOptions,
) -> SliderWithInput {
    let minimum = vec![options.min_value];
    let initial = options.initial_value.unwrap_or_else(|| minimum.clone());
    let defaults = options.default_value.unwrap_or(minimum);
    let values = use_signal(window, cx, || initial.clone());
    let texts = use_signal(window, cx, || texts_of(&initial));
    let stored_defaults = use_hook(window, cx, || CopyValue::new(defaults));
    let show_reset = use_memo(window, cx, move || {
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
