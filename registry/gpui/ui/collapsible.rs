use gpui::Role;
use gpui_base::A11yDisabledExt;
use ndekoui_gpui::control;
use ndekoui_gpui::control::{Held, Pressable, use_focus_handle, use_held, use_unfolding};
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy)]
struct CollapsibleScope {
    open: Held<bool>,
    disabled: bool,
}

control! {
    Collapsible as "collapsible" {
        props { default_open: bool = false, disabled: bool = false }
        options { open: bool }
        events { on_open_change(bool) }
    }
}

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_open = self.default_open;
        let open = use_held(window, cx, self.open, || default_open, self.on_open_change);
        let is_open = open.get();
        let element = self
            .attributes
            .draw(self.look)
            .data("open", is_open)
            .data("closed", !is_open)
            .data("disabled", self.disabled)
            .children(self.children);
        let scope = CollapsibleScope {
            open,
            disabled: self.disabled,
        };
        provide(scope, element)
    }
}

control! {
    CollapsibleTrigger as "collapsible-trigger" {
        options { disabled: bool }
    }
}

impl RenderOnce for CollapsibleTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = use_context::<CollapsibleScope>(window, cx);
        let is_open = scope.open.get();
        let is_disabled = self.disabled.unwrap_or(scope.disabled);
        let held_focus = use_focus_handle(window, cx);
        let focus = self
            .attributes
            .focus_of(window, cx, &held_focus, !is_disabled);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Button);
        let own = Look::new().cursor_pointer();
        let element = attributes
            .draw(cn([own, self.look]))
            .aria_expanded(is_open)
            .data("aria-expanded", is_open)
            .data("panel-open", is_open);
        let pressable = Pressable {
            focus,
            is_disabled,
            is_focusable_when_disabled: false,
        };
        pressable
            .press(element, window, move |_, _, _| {
                scope.open.change(!scope.open.peek());
            })
            .children(self.children)
            .a11y_disabled(is_disabled)
    }
}

control! {
    CollapsibleContent as "collapsible-content" {
        props { hidden_until_found: bool = false, keep_mounted: bool = false }
    }
}

impl RenderOnce for CollapsibleContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = use_context::<CollapsibleScope>(window, cx);
        let is_open = scope.open.get();
        let unfolding = use_unfolding(window, cx, is_open);
        let panel = self
            .attributes
            .draw(self.look)
            .data("open", is_open)
            .data("closed", !is_open)
            .data("disabled", scope.disabled)
            .children(self.children);
        unfolding.draw(panel, self.keep_mounted)
    }
}

#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::CollapsibleContent as CollapsiblePanel;
