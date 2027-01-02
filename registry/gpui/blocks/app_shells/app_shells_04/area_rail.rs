use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::BoxIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::tooltip::{Side, Tooltip, TooltipContent, TooltipTrigger};

use super::glyphs::icon_of_area;
use super::model::{AREAS, Area, Desk};

fn rail_look() -> Look {
    Look::new()
        .hairline_r()
        .border_color(theme().border)
        .bg(theme().sidebar)
        .hidden()
        .w(rems(3.5))
        .flex_shrink_0()
        .flex_col()
        .items_center()
        .gap_1()
        .py_3()
        .at_container_named("sidebar", px(768.0), |look| look.flex())
}

fn mark_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .mb_3()
        .flex()
        .size_8()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .svg_look(|look| look.size_4())
}

fn area_look() -> Look {
    Look::new()
        .flex()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size(rems(1.125)))
}

fn tabs_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .grid()
        .grid_cols(3)
        .gap_1()
        .rounded(theme().radius_lg)
        .p_1()
        .at_container_named("sidebar", px(768.0), |look| look.hidden())
}

fn look_of(is_active: bool) -> Look {
    if is_active {
        return Look::new()
            .bg(theme().foreground.opacity(0.08))
            .text_color(theme().foreground);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("true");
    }
    None
}

struct RailItem {
    key: Key,
    area: Area,
    desk: Signal<Desk>,
}

component!(RailItem);

impl RailItem {
    #[track_caller]
    pub fn new(area: Area, desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            area,
            desk,
        }
    }
}

impl RenderOnce for RailItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { area, desk, .. } = self;

        let desk = desk;
        let is_active = desk.read().area == area;
        Tooltip::new()
            .child(
                TooltipTrigger::new()
                    .look(cn([area_look(), Look::new().size_10(), look_of(is_active)]))
                    .plain(true)
                    .aria_label(area.label())
                    .when_some(current_of(is_active), |parent, text| {
                        parent.aria_current(text)
                    })
                    .on_click({
                        let area = area.clone();
                        move |_| desk.write().open_area(area)
                    })
                    .child(icon_of_area(area).draw().into_any_element()),
            )
            .child(TooltipContent::new().side(Side::Right).child(area.label()))
    }
}

pub struct AreaRail {
    key: Key,
    desk: Signal<Desk>,
}

component!(AreaRail);

#[allow(dead_code)]
impl AreaRail {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for AreaRail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        div()
            .look(rail_look())
            .role(Role::Navigation)
            .aria_label("Areas")
            .child(
                div()
                    .look(mark_look())
                    .data("aria-hidden", true)
                    .child(BoxIcon::new()),
            )
            .children(
                AREAS
                    .into_iter()
                    .map(|area| RailItem::new(area, desk).key(area.label())),
            )
            .child(
                Avatar::new()
                    .look(Look::new().mt_auto().size_8())
                    .seed("Sana Whitlock"),
            )
    }
}

pub struct AreaTabs {
    key: Key,
    desk: Signal<Desk>,
}

component!(AreaTabs);

#[allow(dead_code)]
impl AreaTabs {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for AreaTabs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let desk = desk;
        let current = desk.read().area;
        div()
            .look(tabs_look())
            .role(Role::Navigation)
            .aria_label("Areas")
            .children(AREAS.into_iter().map(|area| {
                html::button()
                    .key(area.label())
                    .look(cn([
                        area_look(),
                        Look::new()
                            .h_11()
                            .flex_col()
                            .gap_0p5()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM),
                        look_of(area == current),
                    ]))
                    .when_some(current_of(area == current), |parent, text| {
                        parent.aria_current(text)
                    })
                    .on_click({
                        let area = area.clone();
                        let desk = desk.clone();
                        move |_| desk.write().open_area(area)
                    })
                    .child(icon_of_area(area).draw().into_any_element())
                    .child(area.label())
            }))
    }
}
