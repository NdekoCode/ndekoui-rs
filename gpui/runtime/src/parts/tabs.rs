//! Tabs without a style: which one is chosen, the keys between them, and the place of the chosen
//! one for the plate that slides behind it.

use gpui::Role;
use gpui_base::A11yDisabledExt;
use ndekoui_core::Orientation;

use crate::control;
use crate::control::{
    Held, Place, Pressable, Roving, nothing, use_focus_handle, use_held, use_place, use_roving,
};
use crate::prelude::*;

/// What the web writes as `data-orientation`.
pub fn mark_orientation(element: Boxed, orientation: Orientation) -> Boxed {
    let is_vertical = orientation == Orientation::Vertical;
    element
        .data("orientation=vertical", is_vertical)
        .data("orientation=horizontal", !is_vertical)
}

/// Provided by the root to its parts.
#[derive(Clone, Copy)]
pub struct TabsScope {
    pub chosen: Held<Option<SharedString>>,
    pub is_given: bool,
    pub orientation: Orientation,
    pub place: Place,
}

/// Provided by the list to its tabs.
#[derive(Clone, Copy)]
pub struct ListScope {
    pub roving: Roving,
    pub activate_on_focus: bool,
}

control! {
    Tabs as "tabs" {
        props { orientation: Orientation = Orientation::default() }
        texts { value, default_value }
        events { on_value_change(String) }
    }
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_given = self.value.is_some();
        let on_value_change = self.on_value_change;
        let on_change = Callback::new(move |next: Option<SharedString>| {
            let next = next.unwrap_or_default();
            if let Some(on_value_change) = &on_value_change {
                on_value_change.call(next.to_string());
            }
        });
        let default_value = self.default_value;
        let given = self.value.map(Some);
        let chosen = use_held(window, cx, given, || default_value, Some(on_change));
        let scope = TabsScope {
            chosen,
            is_given,
            orientation: self.orientation,
            place: use_place(window, cx),
        };
        let content = self.attributes.draw(self.look);
        let content = mark_orientation(content, self.orientation);
        provide(scope, content.children(self.children))
    }
}

/// Without a choice of the caller, the first tab that can be chosen is.
fn use_fallback(window: &mut Window, cx: &mut App, tabs: TabsScope, roving: Roving) {
    use_effect(window, cx, move || {
        let current = tabs.chosen.get();
        let is_choice = current.is_some_and(|value| roving.can_choose(&value));
        if tabs.is_given || is_choice {
            return;
        }
        if let Some(first) = roving.first() {
            tabs.chosen.change(Some(first));
        }
    });
}

control! {
    TabsList as "tabs-list" {
        props {
            activate_on_focus: bool = false,
            loop_focus: bool = true,
        }
    }
}

impl RenderOnce for TabsList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tabs = use_context::<TabsScope>(window, cx);
        let roving = use_roving(window, cx, tabs.orientation.into(), self.loop_focus);
        use_fallback(window, cx, tabs, roving);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::TabList);
        let list = attributes.draw(self.look);
        let list = mark_orientation(list, tabs.orientation)
            .child(tabs.place.of_row())
            .children(self.children);
        let scope = ListScope {
            roving,
            activate_on_focus: self.activate_on_focus,
        };
        provide(scope, list)
    }
}

control! {
    TabsTab as "tabs-tab" {
        props { disabled: bool = false }
        texts { value }
    }
}

impl RenderOnce for TabsTab {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tabs = use_context::<TabsScope>(window, cx);
        let list = use_context::<ListScope>(window, cx);
        let value = self.value.unwrap_or_default();
        let chosen = tabs.chosen.get();
        let is_active = chosen.as_ref() == Some(&value);
        let held_focus = use_focus_handle(window, cx);
        let is_stop = list
            .roving
            .join(window, &value, &held_focus, self.disabled, chosen.as_ref());
        let focus = self.attributes.focus_of(window, cx, &held_focus, is_stop);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Tab);
        let element = attributes
            .draw(self.look)
            .aria_selected(is_active)
            .data("active", is_active)
            .data("aria-selected", is_active);
        let element = mark_orientation(element, tabs.orientation);
        let pressable = Pressable {
            focus,
            is_disabled: self.disabled,
            is_focusable_when_disabled: true,
        };
        let pressed = value.clone();
        let place = is_active.then(|| tabs.place.of_item());
        pressable
            .press(element, window, move |_, _, _| {
                let is_same = tabs.chosen.peek().as_ref() == Some(&pressed);
                if !is_same {
                    tabs.chosen.change(Some(pressed.clone()));
                }
            })
            .on_key_down(move |event, window, cx| {
                let next = list.roving.press(event, &value, window, cx);
                let activated = next.filter(|_| list.activate_on_focus);
                if let Some(next) = activated {
                    tabs.chosen.change(Some(next.value));
                }
            })
            .children(place)
            .children(self.children)
            .a11y_disabled(self.disabled)
    }
}

control! {
    TabsPanel as "tabs-panel" {
        props { keep_mounted: bool = false }
        texts { value }
    }
}

impl RenderOnce for TabsPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tabs = use_context::<TabsScope>(window, cx);
        let is_open = tabs.chosen.get() == self.value;
        let is_drawn = is_open || self.keep_mounted;
        if !is_drawn {
            return nothing();
        }
        let held_focus = use_focus_handle(window, cx);
        let focus = self.attributes.focus_of(window, cx, &held_focus, is_open);
        let mut look = self.look;
        if !is_open {
            look = look.hidden();
        }
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::TabPanel);
        let panel = attributes.draw(look).data("hidden", !is_open);
        mark_orientation(panel, tabs.orientation)
            .track_focus(&focus)
            .children(self.children)
            .into_any_element()
    }
}

control! { TabsIndicator as "tabs-indicator" {} }

/// Its look reads the box of the chosen tab in `active-tab-left`, `-top`, `-width` and `-height`.
impl RenderOnce for TabsIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tabs = use_context::<TabsScope>(window, cx);
        let is_chosen = tabs.chosen.get().is_some();
        let measured = tabs.place.in_row();
        let Some(tab) = measured.filter(|_| is_chosen) else {
            return nothing();
        };
        let measures = Look::new()
            .var("active-tab-left", tab.origin.x)
            .var("active-tab-top", tab.origin.y)
            .var("active-tab-width", tab.size.width)
            .var("active-tab-height", tab.size.height);
        let plate = self.attributes.draw(cn([measures, self.look]));
        mark_orientation(plate, tabs.orientation).into_any_element()
    }
}
