use gpui::{DefiniteLength, FocusHandle, KeyDownEvent, Length, Pixels};
use gpui_base::input::TextareaMode;
use ndekoui_gpui::control;
use ndekoui_gpui::field_scope::mark_field;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::{FormEvent, TextSettings, focus_act, paint_text, use_text_field};

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::label::use_labelled;

const LINE: f32 = 19.5;

const MOST_LINES: f32 = 12.0;

const PADDINGS: f32 = 16.0;

/// What the editor keeps free at the right of its lines, inside the padding of the box.
const EDITOR_MARGIN: f32 = 10.0;

fn textarea() -> Look {
    Look::new()
        .min_h_16()
        .max_h(px(LINE * MOST_LINES))
        .px_2p5()
        .py_2()
        .line_height(relative(1.5))
        .cursor_text()
}

/// The text grows with what is typed, then scrolls once it reaches the height of the look.
fn most_lines(look: &Look, rem: Pixels) -> usize {
    let height = look.clone().style().max_size.height;
    let Some(Length::Definite(DefiniteLength::Absolute(height))) = height else {
        return usize::MAX;
    };
    let height = height.to_pixels(rem);
    let room = f32::from(height) - PADDINGS;
    let lines = (room / LINE).floor();
    lines.max(1.0) as usize
}

/// The room kept for the caret is taken from the padding: the lines are as long as on the web.
fn give_editor_its_margin(look: &mut Look, rem: Pixels) {
    let right = look.style().padding.right;
    let Some(DefiniteLength::Absolute(right)) = right else {
        return;
    };
    let room = f32::from(right.to_pixels(rem)) - EDITOR_MARGIN;
    look.style().padding.right = Some(px(room.max(0.0)).into());
}

/// The editor cuts a long placeholder, this one goes on with the next line.
fn placeholder_look(look: &Look) -> Look {
    let ink = look
        .placeholder_look()
        .and_then(|look| look.clone().text_style().color);
    let mut over = Look::new()
        .absolute()
        .inset_0()
        .text_color(ink.unwrap_or(theme().muted_foreground));
    over.style().padding = look.clone().style().padding.clone();
    over
}

control! {
    Textarea as "textarea" {
        props {
            disabled: bool = false,
            readonly: bool = false,
            required: bool = false,
        }
        texts { value, default_value, placeholder }
        events {
            on_value_change(String),
            on_input(FormEvent),
            on_change(FormEvent),
            on_focus(()),
            on_blur(()),
            on_key_down(KeyDownEvent),
            on_key_up(KeyDownEvent),
            on_mounted(FocusHandle),
        }
        numbers { maxlength, rows }
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let name = self.attributes.name();
        let max_length = self.maxlength.map(|most| most as usize);
        let placeholder = self.placeholder.unwrap_or_default();
        let settings = TextSettings {
            value: self.value,
            default_value: self.default_value,
            placeholder: placeholder.clone(),
            label: self.attributes.label(),
            name: name.clone(),
            role: self.attributes.chosen_role(),
            is_disabled: self.disabled,
            is_readonly: self.readonly,
            is_required: self.required,
            max_length,
            on_value_change: self.on_value_change,
            on_input: self.on_input,
            on_change: self.on_change,
            on_focus: self.on_focus,
            on_blur: self.on_blur,
            on_key_down: self.on_key_down,
            on_mounted: self.on_mounted,
            wraps_placeholder: true,
            ..TextSettings::default()
        };
        let text = use_text_field::<TextareaMode>(window, cx, settings);
        text.answer_to(self.attributes.names());
        let take_focus = focus_act(&text.focus);
        if let Some(name) = name {
            let take_focus = take_focus.clone();
            use_labelled(window, cx, name, move |window, cx| take_focus(window, cx));
        }
        let mut look = cn([control_recipe(), textarea(), self.look]);
        let shows_placeholder = text.value.is_empty() && !placeholder.is_empty();
        let placeholder = shows_placeholder.then(|| {
            div()
                .look(placeholder_look(&look))
                .data("aria-hidden", true)
                .child(placeholder)
        });
        give_editor_its_margin(&mut look, window.rem_size());
        paint_text(&text.state, &look, cx);
        let lines = most_lines(&look, window.rem_size());
        let kept_lines = use_hook(window, cx, || CopyValue::new(0));
        let has_changed = *kept_lines.peek() != lines;
        if has_changed {
            kept_lines.set(lines);
            text.state
                .update(cx, |state, cx| state.set_auto_grow(1, lines, cx));
        }
        let is_disabled = text.field.disabled;
        let is_focused = text.focus.is_focused(window);
        let element = mark_field(self.attributes.silent().draw(look), text.field);
        element
            .data("readonly", self.readonly)
            .data("focus", is_focused)
            .data("focus-visible", is_focused)
            .when_some(self.on_key_up, |element, on_key_up| {
                element.on_key_up(move |event, window, cx| {
                    control::handle(window, cx, || on_key_up.call(html::let_go(event)));
                })
            })
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                let is_taken = window.default_prevented();
                if is_taken || is_disabled {
                    return;
                }
                window.prevent_default();
                take_focus(window, cx);
            })
            .child(TypedText::new(text.state))
            .children(placeholder)
    }
}
