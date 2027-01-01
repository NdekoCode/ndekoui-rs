#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{Bounds, BoxShadow, FontWeight, Pixels, Role, black};
use gpui_base::A11yDisabledExt;
use ndekoui_gpui::Orientation;
use ndekoui_gpui::control;
use ndekoui_gpui::control::{
    Held, Place, Pressable, Roving, nothing, use_focus_handle, use_held, use_place, use_roving,
};
use ndekoui_gpui::prelude::*;

const LIST_GROUP: &str = "tabs-list";

const UNDERLINE: &str = "underline";

const SEGMENTED: &str = "segmented";

const UNDERLINE_KEY: &str = "variant=underline";

const SEGMENTED_KEY: &str = "variant=segmented";

const VERTICAL_KEY: &str = "orientation=vertical";

const HORIZONTAL_KEY: &str = "orientation=horizontal";

fn tabs() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_3()
        .when_data(VERTICAL_KEY, |look| look.flex_row())
}

fn underline_list() -> Look {
    Look::new()
        .relative()
        .flex()
        .items_center()
        .gap_5()
        .hairline_b()
        .border_color(theme().border)
}

fn segmented_list() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .flex()
        .w_fit()
        .items_center()
        .gap_0p5()
        .rounded(theme.radius_lg)
        .bg(theme.foreground.opacity(0.05))
        .p_0p5()
}

fn underline_indicator(tab: Bounds<Pixels>) -> Look {
    Look::new()
        .absolute()
        .bottom_0()
        .left_0()
        .h_0p5()
        .w(tab.size.width)
        .translate_x(tab.origin.x)
        .rounded_full()
        .bg(theme().primary)
        .transition(Moves::MOVE | Moves::SIZE, 300, Curve::OutStrong)
}

fn segmented_indicator(tab: Bounds<Pixels>) -> Look {
    let theme = theme();
    let ink = theme.foreground;
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0));
    Look::new()
        .absolute()
        .left_0()
        .top_0()
        .h(tab.size.height)
        .w(tab.size.width)
        .translate(tab.origin.x, tab.origin.y)
        .rounded(theme.radius_md)
        .bg(theme.card)
        .shadow_css(&[shade])
        .ring(theme.hairline, ink.opacity(0.1))
        .transition(Moves::MOVE | Moves::SIZE, 200, Curve::OutStrong)
        .dark(move |look| look.bg(ink.opacity(0.09)).ring_color(ink.opacity(0.15)))
}

pub fn tab() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    Look::new()
        .relative()
        .flex()
        .flex_shrink_0()
        .cursor_pointer()
        .select_none()
        .items_center()
        .justify_center()
        .gap_1p5()
        .whitespace_nowrap()
        .text_size(px(13.0))
        .line_height(relative(1.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.text_color(ink))
        .when_data("active", move |look| look.text_color(ink))
        .focus_visible(move |look| look.ring(px(3.0), theme.ring.opacity(0.25)))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
        .svg_look(|look| look.flex_shrink_0())
        .svg_default(|look| look.size_4())
        .group_data(LIST_GROUP, UNDERLINE_KEY, move |look| {
            look.h_9().rounded(theme.radius_sm).px_0p5()
        })
        .group_data(LIST_GROUP, SEGMENTED_KEY, move |look| {
            look.h_7().rounded(theme.radius_md).px_3()
        })
}

fn panel() -> Look {
    let theme = theme();
    Look::new()
        .flex_1()
        .rounded(theme.radius_md)
        .focus_visible(move |look| look.ring(px(3.0), theme.ring.opacity(0.25)))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsListVariant {
    #[default]
    Underline,
    Segmented,
}

impl TabsListVariant {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Underline => UNDERLINE,
            Self::Segmented => SEGMENTED,
        }
    }

    fn list_look(self) -> Look {
        match self {
            Self::Underline => underline_list(),
            Self::Segmented => segmented_list(),
        }
    }

    fn indicator_look(self, tab: Bounds<Pixels>) -> Look {
        match self {
            Self::Underline => underline_indicator(tab),
            Self::Segmented => segmented_indicator(tab),
        }
    }
}

#[derive(Clone, Copy)]
struct TabsScope {
    chosen: Held<Option<SharedString>>,
    is_given: bool,
    orientation: Orientation,
    place: Place,
}

#[derive(Clone, Copy)]
struct ListScope {
    roving: Roving,
    activate_on_focus: bool,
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
        let place = use_place(window, cx);
        let is_vertical = self.orientation == Orientation::Vertical;
        let look = cn([tabs(), self.look]);
        let content = self
            .attributes
            .draw(look)
            .data(VERTICAL_KEY, is_vertical)
            .data(HORIZONTAL_KEY, !is_vertical)
            .children(self.children);
        let scope = TabsScope {
            chosen,
            is_given,
            orientation: self.orientation,
            place,
        };
        provide(scope, content)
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
            variant: TabsListVariant = TabsListVariant::default(),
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
        let is_underline = self.variant == TabsListVariant::Underline;
        let indicator = tabs.place.in_row().map(|tab| {
            let look = self.variant.indicator_look(tab);
            div().id("tabs-indicator").look(look)
        });
        let own = self.variant.list_look().group(LIST_GROUP);
        let look = cn([own, self.look]);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::TabList);
        let list = attributes
            .draw(look)
            .data(UNDERLINE_KEY, is_underline)
            .data(SEGMENTED_KEY, !is_underline)
            .child(tabs.place.of_row())
            .children(indicator)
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
        let focus = self.attributes.focus_of(&held_focus, is_stop);
        let look = cn([tab(), self.look]);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Tab);
        let element = attributes
            .draw(look)
            .aria_selected(is_active)
            .data("active", is_active)
            .data("aria-selected", is_active);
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
        let is_vertical = tabs.orientation == Orientation::Vertical;
        let held_focus = use_focus_handle(window, cx);
        let focus = self.attributes.focus_of(&held_focus, is_open);
        let mut shown = Look::new();
        if !is_open {
            shown = shown.hidden();
        }
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::TabPanel);
        attributes
            .draw(cn([panel(), shown, self.look]))
            .data(VERTICAL_KEY, is_vertical)
            .data(HORIZONTAL_KEY, !is_vertical)
            .data("hidden", !is_open)
            .track_focus(&focus)
            .children(self.children)
            .into_any_element()
    }
}

#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::TabsPanel as TabsContent;
#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::TabsTab as TabsTrigger;
