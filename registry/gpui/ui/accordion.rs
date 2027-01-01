use gpui::Role;
use gpui_base::A11yDisabledExt;
use ndekoui_gpui::Orientation;
use ndekoui_gpui::accordion::{is_item_open, next_value};
use ndekoui_gpui::control;
use ndekoui_gpui::control::{Held, Pressable, use_focus_handle, use_held, use_unfolding};
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

const TRIGGER_GROUP: &str = "accordion-trigger";

fn accordion() -> Look {
    Look::new().flex().w_full().flex_col()
}

fn item() -> Look {
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .last(|look| look.border_b_0())
}

fn trigger() -> Look {
    let theme = theme();
    Look::new()
        .group(TRIGGER_GROUP)
        .flex()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap_4()
        .rounded(theme.radius_md)
        .py_3()
        .text_left()
        .text_size(px(13.0))
        .line_height(relative(1.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(move |look| look.ring(px(3.0), theme.ring.opacity(0.25)))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
}

fn chevron() -> Look {
    Look::new()
        .size_4()
        .flex_shrink_0()
        .text_color(theme().muted_foreground)
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .group_data(TRIGGER_GROUP, "panel-open", |look| look.rotate(180.0))
}

fn content() -> Look {
    Look::new()
        .pb_3()
        .text_size(px(13.0))
        .line_height(relative(1.5))
        .text_color(theme().muted_foreground)
}

#[derive(Clone, Copy)]
struct AccordionScope {
    values: Held<Vec<String>>,
    multiple: bool,
    disabled: bool,
    keep_mounted: bool,
}

control! {
    Accordion as "accordion" {
        props {
            default_value: Vec<String> = Vec::new(),
            multiple: bool = false,
            disabled: bool = false,
            hidden_until_found: bool = false,
            keep_mounted: bool = false,
        }
        options { value: Vec<String>, orientation: Orientation }
        events { on_value_change(Vec<String>) }
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_value = self.default_value;
        let values = use_held(
            window,
            cx,
            self.value,
            || default_value,
            self.on_value_change,
        );
        let scope = AccordionScope {
            values,
            multiple: self.multiple,
            disabled: self.disabled,
            keep_mounted: self.keep_mounted,
        };
        let is_horizontal = self.orientation == Some(Orientation::Horizontal);
        let element = self
            .attributes
            .draw(cn([accordion(), self.look]))
            .data("orientation=horizontal", is_horizontal)
            .data("orientation=vertical", !is_horizontal)
            .data("disabled", self.disabled)
            .children(self.children);
        provide(scope, element)
    }
}

#[derive(Clone)]
struct ItemScope {
    accordion: AccordionScope,
    value: SharedString,
    is_open: bool,
    is_disabled: bool,
    on_open_change: Option<EventHandler<bool>>,
}

impl ItemScope {
    fn toggle(&self) {
        let next_open = !self.is_open;
        if let Some(on_open_change) = &self.on_open_change {
            on_open_change.call(next_open);
        }
        let current = self.accordion.values.peek();
        let next = next_value(&current, &self.value, next_open, self.accordion.multiple);
        self.accordion.values.change(next);
    }
}

control! {
    AccordionItem as "accordion-item" {
        props { disabled: bool = false }
        texts { value }
        events { on_open_change(bool) }
    }
}

impl RenderOnce for AccordionItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let accordion = use_context::<AccordionScope>(window, cx);
        let made_value = use_id(window, cx);
        let value = self.value.unwrap_or_else(|| made_value.into());
        let is_open = is_item_open(&accordion.values.get(), &value);
        let is_disabled = accordion.disabled || self.disabled;
        let scope = ItemScope {
            accordion,
            value,
            is_open,
            is_disabled,
            on_open_change: self.on_open_change,
        };
        let element = self
            .attributes
            .draw(cn([item(), self.look]))
            .data("open", is_open)
            .data("closed", !is_open)
            .data("disabled", is_disabled)
            .children(self.children);
        provide(scope, element)
    }
}

control! {
    AccordionTrigger as "accordion-trigger" {
        props { disabled: bool = false }
    }
}

impl RenderOnce for AccordionTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let item = use_context::<ItemScope>(window, cx);
        let is_open = item.is_open;
        let is_disabled = self.disabled || item.is_disabled;
        let held_focus = use_focus_handle(window, cx);
        let focus = self.attributes.focus_of(&held_focus, !is_disabled);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Button);
        let element = attributes
            .draw(cn([trigger(), self.look]))
            .aria_expanded(is_open)
            .data("aria-expanded", is_open)
            .data("panel-open", is_open);
        let pressable = Pressable {
            focus,
            is_disabled,
            is_focusable_when_disabled: false,
        };
        let button = pressable
            .press(element, window, move |_, _, _| item.toggle())
            .children(self.children)
            .child(ChevronDownIcon::new().look(chevron()))
            .a11y_disabled(is_disabled);
        div().flex().child(button)
    }
}

control! {
    AccordionContent as "accordion-content" {
        options { hidden_until_found: bool, keep_mounted: bool }
    }
}

impl RenderOnce for AccordionContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let item = use_context::<ItemScope>(window, cx);
        let is_kept = self.keep_mounted.unwrap_or(item.accordion.keep_mounted);
        let unfolding = use_unfolding(window, cx, item.is_open);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Region);
        let panel = attributes
            .draw(cn([content(), self.look]))
            .data("open", item.is_open)
            .data("closed", !item.is_open)
            .data("disabled", item.is_disabled)
            .children(self.children);
        unfolding.draw(panel, is_kept)
    }
}

#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::AccordionContent as AccordionPanel;
