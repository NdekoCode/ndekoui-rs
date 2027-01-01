use std::rc::Rc;

use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::{LabelScope, entering, nothing, text_of, use_label_scope};
pub use ndekoui_gpui::field::DescriptionElement;
use ndekoui_gpui::field::{FieldState, ValidityData};
pub use ndekoui_gpui::field_scope::{ErrorMatch, ValidationMode};
use ndekoui_gpui::field_scope::{
    FieldScope, FieldSettings, Validate, error_shows, mark_field, use_field_scope,
};
use ndekoui_gpui::motion::use_transition_status;
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::label_recipe;

const LEAVE_MS: f64 = 150.0;

fn field() -> Look {
    Look::new().group("group").flex().flex_col().gap_1p5()
}

fn small_text() -> Look {
    Look::new()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
}

fn field_description() -> Look {
    small_text().text_color(theme().muted_foreground)
}

fn raised(look: Look) -> Look {
    look.translate_y(px(-2.0)).opacity(0.0)
}

fn field_error() -> Look {
    small_text()
        .text_color(theme().destructive_ink)
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .ending(|look| look.opacity(0.0).transition_duration(150))
}

control! {
    Field as "field" {
        props {
            disabled: bool = false,
            invalid: bool = false,
            validation_mode: ValidationMode = ValidationMode::default(),
            validation_debounce_time: u32 = 0,
        }
        options { validate: Validate }
    }
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let settings = FieldSettings {
            is_disabled: self.disabled,
            is_invalid: self.invalid,
            mode: self.validation_mode,
            debounce_ms: self.validation_debounce_time,
            validate: self.validate,
        };
        let scope = use_field_scope(window, cx, settings);
        let labelled = use_label_scope(window, cx);
        let element = self.attributes.draw(cn([field(), self.look]));
        let element = mark_field(element, scope.state()).children(self.children);
        provide(scope, provide(labelled, element))
    }
}

fn state_of(field: Option<FieldScope>) -> FieldState {
    let state = field.map(FieldScope::state);
    state.unwrap_or_default()
}

fn validity_of(field: Option<FieldScope>) -> ValidityData {
    let validity = field.map(FieldScope::validity);
    validity.unwrap_or_default()
}

control! {
    FieldLabel as "field-label" {}
}

impl RenderOnce for FieldLabel {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let field = try_use_context::<FieldScope>(window, cx);
        let labelled = try_use_context::<LabelScope>(window, cx);
        let written = text_of(&mut self.children);
        let given = self.attributes.label();
        if let Some(labelled) = labelled {
            labelled.set_text(given.or(written));
        }
        let element = self.attributes.draw(cn([label_recipe(), self.look]));
        mark_field(element, state_of(field))
            .on_click(move |_, window, cx| {
                if let Some(labelled) = labelled {
                    labelled.press(window, cx);
                }
            })
            .children(self.children)
    }
}

control! {
    FieldDescription as "field-description" {
        props { element: DescriptionElement = DescriptionElement::default() }
    }
}

impl RenderOnce for FieldDescription {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let field = try_use_context::<FieldScope>(window, cx);
        let element = self.attributes.draw(cn([field_description(), self.look]));
        mark_field(element, state_of(field)).children(self.children)
    }
}

control! {
    FieldError as "field-error" {
        props { matching: ErrorMatch = ErrorMatch::default() }
    }
}

fn lines_of(errors: &[String]) -> Vec<AnyElement> {
    errors
        .iter()
        .map(|error| div().child(error.clone()).into_any_element())
        .collect()
}

impl RenderOnce for FieldError {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let field = try_use_context::<FieldScope>(window, cx);
        let state = state_of(field);
        let data = validity_of(field);
        let is_shown = error_shows(self.matching, state.disabled, data.validity);
        // The words stay while the error leaves.
        let last_errors = use_hook(window, cx, || CopyValue::new(Rc::<[String]>::from([])));
        if is_shown {
            last_errors.set(data.errors.into());
        }
        let presence = use_transition_status(window, cx, is_shown, LEAVE_MS);
        if !presence.is_mounted() {
            return nothing();
        }
        let mut content = self.children;
        if content.is_empty() {
            content = lines_of(&last_errors.get());
        }
        let look = entering(presence, field_error(), raised);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Alert);
        let element = attributes.draw(cn([look, self.look]));
        mark_field(element, state)
            .data("ending-style", presence.ending_style())
            .children(content)
            .into_any_element()
    }
}
