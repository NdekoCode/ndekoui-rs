//! The progress bar of Base UI 1.9.0, without a DOM: its status, how far
//! it went as a share of its range, the value it announces and the style
//! its indicator takes.

use crate::js::js_number;
use crate::number_format::{NumberFormat, NumberFormatOptions, NumberStyle};

/// What a progress bar with no measurable value announces.
pub const INDETERMINATE_VALUE_TEXT: &str = "indeterminate progress";

/// The share of the range, as `Intl.NumberFormat` writes a percentage.
const PERCENT_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Percent,
    ..NumberFormatOptions::new()
};

/// Where a task stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProgressStatus {
    /// No value tells how far the task went.
    Indeterminate,
    /// The task is under way.
    Progressing,
    /// The value reached the end of the range.
    Complete,
}

impl ProgressStatus {
    /// The data attribute each part carries for the status.
    pub fn data_attribute(self) -> &'static str {
        match self {
            Self::Indeterminate => "data-indeterminate",
            Self::Progressing => "data-progressing",
            Self::Complete => "data-complete",
        }
    }

    /// Whether no value tells how far the task went.
    pub fn is_indeterminate(self) -> bool {
        self == Self::Indeterminate
    }
}

/// A progress bar's state, as Base UI's `Progress.Root` works it out from
/// its `value`, `min`, `max` and `format`.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgressState {
    /// Where the task stands.
    pub status: ProgressStatus,
    /// How far the value went, from 0 to 100, when it is measurable.
    pub percentage: Option<f64>,
    /// The value kept inside the range, when it is measurable.
    pub value: Option<f64>,
    /// The value as `Progress.Value` writes it: the share as a percentage,
    /// or the value in `format`; empty when it is not measurable.
    pub formatted: String,
}

impl ProgressState {
    /// The state of a bar from `min` to `max` at `value`. A missing or
    /// non-finite value leaves the bar indeterminate.
    pub fn new(value: Option<f64>, min: f64, max: f64, format: Option<&NumberFormat>) -> Self {
        let Some(measured) = value.filter(|number| number.is_finite()) else {
            return Self::indeterminate();
        };
        let raw_percentage = value_to_percent(measured, min, max);
        let percentage = clamp(zero_if_nan(raw_percentage), 0.0, 100.0);
        let clamped = clamp(measured, min, max);
        let status = status_of(clamped, max);
        let formatted = formatted_of(clamped, percentage, format);
        Self {
            status,
            percentage: Some(percentage),
            value: Some(clamped),
            formatted,
        }
    }

    fn indeterminate() -> Self {
        Self {
            status: ProgressStatus::Indeterminate,
            percentage: None,
            value: None,
            formatted: String::new(),
        }
    }

    /// The default `aria-valuetext`: the formatted value, or
    /// "indeterminate progress".
    pub fn default_value_text(&self) -> String {
        if self.status.is_indeterminate() {
            return INDETERMINATE_VALUE_TEXT.to_string();
        }
        self.formatted.clone()
    }

    /// `aria-valuenow`, as React writes the number.
    pub fn value_now_text(&self) -> Option<String> {
        self.value.map(js_number)
    }

    /// What `Progress.Value` shows: nothing while indeterminate.
    pub fn value_display(&self) -> Option<String> {
        if self.status.is_indeterminate() {
            return None;
        }
        Some(self.formatted.clone())
    }

    /// The `style` of `Progress.Indicator`: its own width as the share of
    /// the range, then `caller_style` over it. A caller's property takes the
    /// place of the indicator's own, as an object spread does. `None` when
    /// both are empty, as React leaves out an empty style.
    pub fn indicator_style(&self, caller_style: Option<&str>) -> Option<String> {
        let mut declarations = self.own_indicator_declarations();
        let caller_text = caller_style.unwrap_or_default();
        for (property, value) in declarations_of(caller_text) {
            set_declaration(&mut declarations, property, value);
        }
        if declarations.is_empty() {
            return None;
        }
        let written = write_declarations(&declarations);
        Some(written)
    }

    fn own_indicator_declarations(&self) -> Vec<(String, String)> {
        let Some(percentage) = self.percentage else {
            return Vec::new();
        };
        let width = percent_length(percentage);
        vec![
            ("inset-inline-start".to_string(), "0".to_string()),
            ("height".to_string(), "inherit".to_string()),
            ("width".to_string(), width),
        ]
    }
}

/// A number as React writes it in an attribute.
pub fn number_text(value: f64) -> String {
    js_number(value)
}

/// `share` as a CSS percentage, as a template string writes it: `40%`.
pub fn percent_length(share: f64) -> String {
    let number = js_number(share);
    format!("{number}%")
}

/// Base UI's `valueToPercent`.
fn value_to_percent(value: f64, min: f64, max: f64) -> f64 {
    let span = max - min;
    let travelled = (value - min) * 100.0;
    travelled / span
}

fn zero_if_nan(value: f64) -> f64 {
    if value.is_nan() {
        return 0.0;
    }
    value
}

/// Base UI's `clamp`: `Math.max(min, Math.min(value, max))`.
fn clamp(value: f64, min: f64, max: f64) -> f64 {
    let capped = value.min(max);
    min.max(capped)
}

fn status_of(clamped: f64, max: f64) -> ProgressStatus {
    if clamped == max {
        return ProgressStatus::Complete;
    }
    ProgressStatus::Progressing
}

/// The value in `format`, or else the share as a percentage.
fn formatted_of(clamped: f64, percentage: f64, format: Option<&NumberFormat>) -> String {
    if let Some(chosen) = format {
        return chosen.format(clamped);
    }
    let percent = NumberFormat::new(Default::default(), &PERCENT_FORMAT)
        .expect("the percent options are valid");
    let fraction = percentage / 100.0;
    percent.format(fraction)
}

/// The `property: value` pairs of a style text, in order.
fn declarations_of(style: &str) -> Vec<(String, String)> {
    let mut declarations = Vec::new();
    for declaration in style.split(';') {
        let Some((property, value)) = declaration.split_once(':') else {
            continue;
        };
        let property_name = property.trim().to_string();
        let property_value = value.trim().to_string();
        declarations.push((property_name, property_value));
    }
    declarations
}

/// Sets `property` in place when it is there, else at the end.
fn set_declaration(declarations: &mut Vec<(String, String)>, property: String, value: String) {
    let existing = declarations.iter_mut().find(|(name, _)| *name == property);
    if let Some(entry) = existing {
        entry.1 = value;
        return;
    }
    declarations.push((property, value));
}

fn write_declarations(declarations: &[(String, String)]) -> String {
    let mut written = Vec::new();
    for (property, value) in declarations {
        written.push(format!("{property}:{value}"));
    }
    written.join(";")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_value_is_indeterminate() {
        let state = ProgressState::new(None, 0.0, 100.0, None);
        assert_eq!(state.status, ProgressStatus::Indeterminate);
        assert_eq!(state.percentage, None);
        assert_eq!(state.value_now_text(), None);
        assert_eq!(state.default_value_text(), "indeterminate progress");
        assert_eq!(state.value_display(), None);
        assert_eq!(state.indicator_style(None), None);
    }

    #[test]
    fn a_non_finite_value_is_indeterminate() {
        let state = ProgressState::new(Some(f64::NAN), 0.0, 100.0, None);
        assert_eq!(state.status, ProgressStatus::Indeterminate);
        let infinite = ProgressState::new(Some(f64::INFINITY), 0.0, 100.0, None);
        assert_eq!(infinite.status, ProgressStatus::Indeterminate);
    }

    #[test]
    fn a_value_inside_the_range_progresses() {
        let state = ProgressState::new(Some(36.0), 0.0, 100.0, None);
        assert_eq!(state.status, ProgressStatus::Progressing);
        assert_eq!(state.percentage, Some(36.0));
        assert_eq!(state.value_now_text().as_deref(), Some("36"));
        assert_eq!(state.default_value_text(), "36%");
        assert_eq!(state.value_display().as_deref(), Some("36%"));
    }

    #[test]
    fn the_end_of_the_range_is_complete() {
        let state = ProgressState::new(Some(100.0), 0.0, 100.0, None);
        assert_eq!(state.status, ProgressStatus::Complete);
        assert_eq!(state.default_value_text(), "100%");
    }

    #[test]
    fn a_value_outside_the_range_is_clamped() {
        let over = ProgressState::new(Some(140.0), 0.0, 100.0, None);
        assert_eq!(over.status, ProgressStatus::Complete);
        assert_eq!(over.value, Some(100.0));
        assert_eq!(over.percentage, Some(100.0));
        let under = ProgressState::new(Some(-5.0), 0.0, 100.0, None);
        assert_eq!(under.value, Some(0.0));
        assert_eq!(under.percentage, Some(0.0));
        assert_eq!(under.default_value_text(), "0%");
    }

    #[test]
    fn the_share_follows_min_and_max() {
        let state = ProgressState::new(Some(15.0), 10.0, 30.0, None);
        assert_eq!(state.percentage, Some(25.0));
        assert_eq!(state.default_value_text(), "25%");
    }

    #[test]
    fn an_empty_range_counts_as_zero_or_full() {
        let at_min = ProgressState::new(Some(5.0), 5.0, 5.0, None);
        assert_eq!(at_min.percentage, Some(0.0));
        assert_eq!(at_min.status, ProgressStatus::Complete);
    }

    #[test]
    fn a_format_writes_the_value_itself() {
        let options = NumberFormatOptions::new();
        let format = NumberFormat::new(Default::default(), &options).unwrap();
        let state = ProgressState::new(Some(1234.0), 0.0, 2000.0, Some(&format));
        assert_eq!(state.formatted, "1,234");
    }

    #[test]
    fn the_indicator_takes_the_share_as_its_width() {
        let state = ProgressState::new(Some(36.0), 0.0, 100.0, None);
        let style = state.indicator_style(None);
        assert_eq!(
            style.as_deref(),
            Some("inset-inline-start:0;height:inherit;width:36%")
        );
    }

    #[test]
    fn a_caller_style_overrides_in_place() {
        let state = ProgressState::new(Some(36.0), 0.0, 100.0, None);
        let caller = "width: 100%; --progress-remaining: 64%;";
        let style = state.indicator_style(Some(caller));
        assert_eq!(
            style.as_deref(),
            Some("inset-inline-start:0;height:inherit;width:100%;--progress-remaining:64%")
        );
    }

    #[test]
    fn a_fraction_prints_as_javascript_does() {
        assert_eq!(percent_length(100.0 / 3.0), "33.333333333333336%");
        assert_eq!(number_text(12.0), "12");
    }

    #[test]
    fn each_status_names_its_attribute() {
        assert_eq!(
            ProgressStatus::Progressing.data_attribute(),
            "data-progressing"
        );
        assert_eq!(ProgressStatus::Complete.data_attribute(), "data-complete");
        assert_eq!(
            ProgressStatus::Indeterminate.data_attribute(),
            "data-indeterminate"
        );
    }
}
