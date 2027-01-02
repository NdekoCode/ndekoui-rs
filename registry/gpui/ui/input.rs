use gpui::{ClickEvent, FocusHandle, KeyDownEvent};
use gpui_base::input::InputMode;
use ndekoui_gpui::control;
use ndekoui_gpui::field_scope::mark_field;
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::{
    FormEvent, TextKind, TextSettings, focus_act, paint_text, use_text_field,
};

use crate::components::lib::recipes::{ControlSize, control_recipe};
use crate::components::ui::label::use_labelled;

control! {
    Input as "input" {
        props {
            size: ControlSize = ControlSize::default(),
            disabled: bool = false,
            readonly: bool = false,
            required: bool = false,
        }
        texts { value, default_value, placeholder, r#type }
        events {
            on_value_change(String),
            on_input(FormEvent),
            on_change(FormEvent),
            on_focus(()),
            on_blur(()),
            on_key_down(KeyDownEvent),
            on_key_up(KeyDownEvent),
            on_click(ClickEvent),
            on_pointer_down(PointerEvent),
            on_mounted(FocusHandle),
        }
        numbers { maxlength }
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let name = self.attributes.name();
        let kind = self.r#type.as_deref().map(TextKind::named);
        let max_length = self.maxlength.map(|most| most as usize);
        let settings = TextSettings {
            value: self.value,
            default_value: self.default_value,
            placeholder: self.placeholder.unwrap_or_default(),
            wraps_placeholder: false,
            label: self.attributes.label(),
            name: name.clone(),
            role: self.attributes.chosen_role(),
            kind: kind.unwrap_or_default(),
            is_disabled: self.disabled,
            is_readonly: self.readonly,
            is_required: self.required,
            is_outside_field: false,
            max_length,
            on_value_change: self.on_value_change,
            on_input: self.on_input,
            on_change: self.on_change,
            on_focus: self.on_focus,
            on_blur: self.on_blur,
            on_key_down: self.on_key_down,
            on_mounted: self.on_mounted,
        };
        let text = use_text_field::<InputMode>(window, cx, settings);
        text.answer_to(self.attributes.names());
        let take_focus = focus_act(&text.focus);
        if let Some(name) = name {
            let take_focus = take_focus.clone();
            use_labelled(window, cx, name, move |window, cx| take_focus(window, cx));
        }
        let row = Look::new().flex().items_center().cursor_text();
        let look = cn([control_recipe(), row, self.size.look(), self.look]);
        paint_text(&text.state, &look, cx);
        let is_disabled = text.field.disabled;
        let is_focused = text.focus.is_focused(window);
        let element = mark_field(self.attributes.silent().draw(look), text.field);
        let editor = div()
            .look(Look::new().flex_1().min_w_0())
            .child(TypedText::new(text.state));
        element
            .data("readonly", self.readonly)
            .data("focus", is_focused)
            .data("focus-visible", is_focused)
            .when_some(self.on_key_up, |element, on_key_up| {
                element.on_key_up(move |event, window, cx| {
                    control::handle(window, cx, || on_key_up.call(html::let_go(event)));
                })
            })
            .when_some(self.on_click, |element, on_click| {
                element.on_click(move |event, window, cx| {
                    control::handle(window, cx, || on_click.call(event.clone()));
                })
            })
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                if let Some(on_pointer_down) = &self.on_pointer_down {
                    control::handle(window, cx, || {
                        on_pointer_down.call(PointerEvent::pressed(event))
                    });
                }
                let is_taken = window.default_prevented();
                if is_taken || is_disabled {
                    return;
                }
                window.prevent_default();
                take_focus(window, cx);
            })
            .child(editor)
    }
}
