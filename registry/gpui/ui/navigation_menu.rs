#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{ClickEvent, Pixels};
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::layer::EXIT_MS;
use ndekoui_gpui::navigation_menu::{
    NavigationMenuContent as NavigationMenuContentPrimitive,
    NavigationMenuItem as NavigationMenuItemPrimitive,
    NavigationMenuLink as NavigationMenuLinkPrimitive,
    NavigationMenuList as NavigationMenuListPrimitive, NavigationMenuPopup, NavigationMenuPortal,
    NavigationMenuPositioner, NavigationMenuRoot,
    NavigationMenuTrigger as NavigationMenuTriggerPrimitive, NavigationMenuViewport,
};
use ndekoui_gpui::prelude::*;

pub use ndekoui_gpui::Orientation;
pub use ndekoui_gpui::popup::OpenChangeReason;

const TRIGGER_GROUP: &str = "navigation-menu-trigger";

const MORPH_MS: u64 = 250;

const EDGE_GAP: f64 = 16.0;

const SIDE_OFFSET: f64 = 8.0;

const NARROW: Pixels = px(640.0);

ndekoui_gpui::control! {
    NavigationMenu as "navigation-menu" {
        props { orientation: Orientation = Orientation::Horizontal }
        options { value: Signal<Option<String>> }
        texts { default_value }
        events { on_value_change((Option<String>, OpenChangeReason)) }
    }
}

impl RenderOnce for NavigationMenu {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let whole = Look::new().relative().flex_shrink_0();
        let popup = NavigationMenuPopup::new()
            .look(popup())
            .child(NavigationMenuViewport::new());
        let positioner = NavigationMenuPositioner::new()
            .side_offset(SIDE_OFFSET)
            .edge_gap(EDGE_GAP)
            .glide_ms(MORPH_MS)
            .child(popup);
        NavigationMenuRoot::new()
            .attributes(self.attributes)
            .look(cn([whole, self.look]))
            .orientation(self.orientation)
            .when_some(self.value, NavigationMenuRoot::value)
            .when_some(self.default_value, NavigationMenuRoot::default_value)
            .when_some(self.on_value_change, |menu, on_value_change| {
                menu.on_value_change(move |change| on_value_change.call(change))
            })
            .children(self.children)
            .child(NavigationMenuPortal::new().child(positioner))
    }
}

fn popup() -> Look {
    Look::new()
        .surface_raised()
        .relative()
        .using(|look, vars| {
            let width = vars.length("popup-width");
            let height = vars.length("popup-height");
            look.w(width).h(height)
        })
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .transition(
            Moves::OPACITY | Moves::MOVE | Moves::SIZE,
            MORPH_MS,
            Curve::OutStrong,
        )
        .starting(|look| look.scale(0.95).opacity(0.0))
        .ending(|look| look.scale(0.95).opacity(0.0).transition_duration(EXIT_MS))
}

ndekoui_gpui::control! { NavigationMenuList as "navigation-menu-list" {} }

impl RenderOnce for NavigationMenuList {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let row = Look::new().relative().flex().items_center().gap_1();
        NavigationMenuListPrimitive::new()
            .attributes(self.attributes)
            .look(cn([row, self.look]))
            .children(self.children)
    }
}

ndekoui_gpui::control! {
    NavigationMenuItem as "navigation-menu-item" {
        texts { value }
    }
}

impl RenderOnce for NavigationMenuItem {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        NavigationMenuItemPrimitive::new()
            .attributes(self.attributes)
            .look(cn([Look::new().relative(), self.look]))
            .when_some(self.value, NavigationMenuItemPrimitive::value)
            .children(self.children)
    }
}

pub fn navigation_menu_trigger_style() -> Look {
    let theme = theme();
    let lit = theme.foreground.opacity(0.05);
    let ring = theme.ring.opacity(0.25);
    Look::new()
        .flex()
        .h_8()
        .items_center()
        .justify_center()
        .gap_1()
        .rounded(theme.radius_md)
        .px_3()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(lit).text_color(theme.foreground))
        .focus_visible(move |look| look.ring(px(3.0), ring))
        .when_data("popup-open", move |look| {
            look.bg(lit).text_color(theme.foreground)
        })
}

fn chevron() -> Look {
    Look::new()
        .size_3p5()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .group_data(TRIGGER_GROUP, "popup-open", |look| look.rotate(180.0))
}

ndekoui_gpui::control! {
    NavigationMenuTrigger as "navigation-menu-trigger" {
        props { disabled: bool = false }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for NavigationMenuTrigger {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let own = navigation_menu_trigger_style().group(TRIGGER_GROUP);
        NavigationMenuTriggerPrimitive::new()
            .attributes(self.attributes)
            .look(cn([own, self.look]))
            .disabled(self.disabled)
            .when_some(self.on_click, |trigger, on_click| {
                trigger.on_click(move |event| on_click.call(event))
            })
            .children(self.children)
            .child(ChevronDownIcon::new().look(chevron()))
    }
}

/// The panel slides in from the side of its trigger, and out on the other side.
fn content_motion() -> Look {
    let half = relative(0.5);
    let minus_half = relative(-0.5);
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, MORPH_MS, Curve::OutStrong)
        .when_data("activation-direction=right", move |look| {
            look.starting(move |look| look.opacity(0.0).translate_x(half))
                .ending(move |look| look.opacity(0.0).translate_x(minus_half))
        })
        .when_data("activation-direction=left", move |look| {
            look.starting(move |look| look.opacity(0.0).translate_x(minus_half))
                .ending(move |look| look.opacity(0.0).translate_x(half))
        })
}

fn content_width(window: &Window) -> Look {
    let page = window.viewport_size().width;
    if page < NARROW {
        return Look::new().w(page - px(40.0));
    }
    Look::new().min_w_80()
}

ndekoui_gpui::control! { NavigationMenuContent as "navigation-menu-content" {} }

impl RenderOnce for NavigationMenuContent {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = cn([
            Look::new().p_2(),
            content_width(window),
            content_motion(),
            self.look,
        ]);
        NavigationMenuContentPrimitive::new()
            .attributes(self.attributes)
            .look(look)
            .children(self.children)
    }
}

pub fn link() -> Look {
    let theme = theme();
    let lit = theme.foreground.opacity(0.04);
    let current = theme.primary.opacity(0.06);
    let ring = theme.ring.opacity(0.25);
    Look::new()
        .flex()
        .flex_col()
        .gap_1()
        .rounded(theme.radius_lg)
        .p_2p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(lit))
        .when_data("active", move |look| look.bg(current))
        .focus_visible(move |look| look.ring(px(3.0), ring))
}

ndekoui_gpui::control! {
    NavigationMenuLink as "navigation-menu-link" {
        props {
            active: bool = false,
            close_on_click: bool = false,
        }
        texts { href }
        events { on_click(ClickEvent) }
    }
}

impl RenderOnce for NavigationMenuLink {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        NavigationMenuLinkPrimitive::new()
            .attributes(self.attributes)
            .look(cn([link(), self.look]))
            .active(self.active)
            .close_on_click(self.close_on_click)
            .when_some(self.href, NavigationMenuLinkPrimitive::href)
            .when_some(self.on_click, |link, on_click| {
                link.on_click(move |event| on_click.call(event))
            })
            .children(self.children)
    }
}
