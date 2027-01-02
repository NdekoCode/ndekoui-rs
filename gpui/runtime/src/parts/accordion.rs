//! An accordion without a style.

use gpui::{ClickEvent, Role};
use gpui_base::A11yDisabledExt;
pub use ndekoui_core::accordion::*;

use crate::control;
use crate::control::{Held, Pressable, handle, use_focus_handle};
use crate::prelude::*;

/// Provided by `Accordion` to its items.
#[derive(Clone, Copy)]
pub struct AccordionScope {
    pub values: Held<Vec<String>>,
    pub multiple: bool,
    pub disabled: bool,
    pub keep_mounted: bool,
}

/// Provided by an item to its header, its trigger and its panel.
#[derive(Clone)]
pub struct ItemScope {
    pub accordion: AccordionScope,
    pub value: SharedString,
    pub is_open: bool,
    pub is_disabled: bool,
    pub on_open_change: Option<EventHandler<bool>>,
}

impl ItemScope {
    pub fn toggle(&self) {
        let next_open = !self.is_open;
        if let Some(on_open_change) = &self.on_open_change {
            on_open_change.call(next_open);
        }
        let current = self.accordion.values.peek();
        let next = next_value(&current, &self.value, next_open, self.accordion.multiple);
        self.accordion.values.change(next);
    }
}

control! { AccordionHeader as "accordion-header" {} }

impl RenderOnce for AccordionHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let item = use_context::<ItemScope>(window, cx);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Heading);
        attributes
            .draw(self.look)
            .data("open", item.is_open)
            .data("closed", !item.is_open)
            .data("disabled", item.is_disabled)
            .children(self.children)
    }
}

control! {
    AccordionTrigger as "accordion-trigger" {
        props { disabled: bool = false }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for AccordionTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let item = use_context::<ItemScope>(window, cx);
        let is_open = item.is_open;
        let is_disabled = self.disabled || item.is_disabled;
        let held_focus = use_focus_handle(window, cx);
        let focus = self
            .attributes
            .focus_of(window, cx, &held_focus, !is_disabled);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Button);
        let element = attributes
            .draw(self.look)
            .aria_expanded(is_open)
            .data("aria-expanded", is_open)
            .data("panel-open", is_open);
        let pressable = Pressable {
            focus,
            is_disabled,
            is_focusable_when_disabled: false,
        };
        let on_click = self.on_click;
        pressable
            .press(element, window, move |event, window, cx| {
                if let Some(on_click) = &on_click {
                    let asked = handle(window, cx, || on_click.call(event.clone()));
                    if asked.prevents_default {
                        return;
                    }
                }
                item.toggle();
            })
            .children(self.children)
            .a11y_disabled(is_disabled)
    }
}
