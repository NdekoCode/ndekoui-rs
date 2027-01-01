#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{Bounds, BoxShadow, FontWeight, Pixels, black};
use ndekoui_gpui::Orientation;
use ndekoui_gpui::control;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::{
    Tabs as TabsPrimitive, TabsList as TabsListPrimitive, TabsPanel as TabsPanelPrimitive,
    TabsScope, TabsTab as TabsTabPrimitive,
};

const LIST_GROUP: &str = "tabs-list";

const UNDERLINE: &str = "underline";

const SEGMENTED: &str = "segmented";

const UNDERLINE_KEY: &str = "variant=underline";

const SEGMENTED_KEY: &str = "variant=segmented";

const VERTICAL_KEY: &str = "orientation=vertical";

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
        .z(10)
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

control! {
    Tabs as "tabs" {
        props { orientation: Orientation = Orientation::default() }
        texts { value, default_value }
        events { on_value_change(String) }
    }
}

impl RenderOnce for Tabs {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        TabsPrimitive::new()
            .attributes(self.attributes)
            .look(cn([tabs(), self.look]))
            .orientation(self.orientation)
            .when_some(self.value, TabsPrimitive::value)
            .when_some(self.default_value, TabsPrimitive::default_value)
            .when_some(self.on_value_change, |tabs, on_value_change| {
                tabs.on_value_change(move |value| on_value_change.call(value))
            })
            .children(self.children)
    }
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
        let is_underline = self.variant == TabsListVariant::Underline;
        let indicator = tabs.place.in_row().map(|tab| {
            let look = self.variant.indicator_look(tab);
            div().id("tabs-indicator").look(look)
        });
        let own = self.variant.list_look().group(LIST_GROUP);
        TabsListPrimitive::new()
            .attributes(self.attributes)
            .look(cn([own, self.look]))
            .activate_on_focus(self.activate_on_focus)
            .loop_focus(self.loop_focus)
            .data(UNDERLINE_KEY, is_underline)
            .data(SEGMENTED_KEY, !is_underline)
            .children(indicator)
            .children(self.children)
    }
}

control! {
    TabsTab as "tabs-tab" {
        props { disabled: bool = false }
        texts { value }
    }
}

impl RenderOnce for TabsTab {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        TabsTabPrimitive::new()
            .attributes(self.attributes)
            .look(cn([tab(), self.look]))
            .disabled(self.disabled)
            .when_some(self.value, TabsTabPrimitive::value)
            .children(self.children)
    }
}

control! {
    TabsPanel as "tabs-panel" {
        props { keep_mounted: bool = false }
        texts { value }
    }
}

impl RenderOnce for TabsPanel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        TabsPanelPrimitive::new()
            .attributes(self.attributes)
            .look(cn([panel(), self.look]))
            .keep_mounted(self.keep_mounted)
            .when_some(self.value, TabsPanelPrimitive::value)
            .children(self.children)
    }
}

#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::TabsPanel as TabsContent;
#[allow(unused_imports, reason = "an app uses one of the two names")]
pub use self::TabsTab as TabsTrigger;
