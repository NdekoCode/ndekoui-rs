#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::collections::HashMap;
use std::f64::consts::PI;

use gpui::{Axis, Bounds, MouseMoveEvent, Pixels};
use ndekoui_gpui::Orientation;
use ndekoui_gpui::control;
use ndekoui_gpui::control::{Held, use_focus_handle, use_held};
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::motion::{SpringOptions, SpringValue, use_spring_follow};
use ndekoui_gpui::prelude::*;

use crate::components::core::image_tabs::{ImageTabs, TabLink, use_tab_link};
pub use crate::components::core::image_tabs::{
    ImageTabsFrame as MagnifiedDocStage, ImageTabsImage as MagnifiedDocImage,
    ImageTabsPanel as MagnifiedDocPanel,
};

const DEFAULT_MAGNIFICATION: f64 = 1.6;

const DEFAULT_DISTANCE: f64 = 120.0;

const RESTING_PRESENCE: f64 = 0.05;

const POINTER_SPRING: SpringOptions = following(520.0, 46.0);

const PRESENCE_SPRING: SpringOptions = following(320.0, 36.0);

const fn following(stiffness: f64, damping: f64) -> SpringOptions {
    let mut options = SpringOptions::physical(stiffness, damping, 1.0);
    options.rest_delta = Some(0.001);
    options.rest_speed = Some(0.01);
    options
}

/// The boxes of the items at rest, by value.
type Places = HashMap<SharedString, Bounds<Pixels>>;

#[derive(Clone, Copy)]
struct DocValue(Held<String>);

#[derive(Clone, Copy)]
struct DockContext {
    places: CopyValue<Places>,
    pointer_x: f64,
    presence: f64,
    magnification: f64,
    distance: f64,
}

fn weight_of(offset: f64, distance: f64) -> f64 {
    let ratio = offset.abs() / distance;
    if ratio >= 1.0 {
        return 0.0;
    }
    let angle = ratio * PI;
    let wave = angle.cos();
    f64::midpoint(wave, 1.0)
}

/// How an item is drawn: how much larger, and how far from its place.
#[derive(Clone, Copy)]
struct Magnified {
    growth: f64,
    scale: f64,
    shift: f64,
}

impl Magnified {
    const NONE: Self = Self {
        growth: 0.0,
        scale: 1.0,
        shift: 0.0,
    };
}

impl DockContext {
    fn growth_of(&self, place: Bounds<Pixels>) -> f64 {
        let center = f64::from(place.center().x);
        let size = f64::from(place.size.width);
        let weight = weight_of(self.pointer_x - center, self.distance);
        let maximum_growth = (self.magnification - 1.0) * size;
        weight * self.presence * maximum_growth
    }

    fn magnified(&self, value: &SharedString) -> Magnified {
        let places = self.places.peek();
        let Some(own) = places.get(value).copied() else {
            return Magnified::NONE;
        };
        let size = f64::from(own.size.width);
        if size == 0.0 {
            return Magnified::NONE;
        }
        let growth = self.growth_of(own);
        let mut total = 0.0;
        let mut before = 0.0;
        for place in places.values() {
            let other = self.growth_of(*place);
            total += other;
            if place.left() < own.left() {
                before += other;
            }
        }
        Magnified {
            growth,
            scale: 1.0 + growth / size,
            shift: before + growth / 2.0 - total / 2.0,
        }
    }
}

#[derive(Clone, Copy)]
struct Magnifier {
    pointer: SpringValue,
    presence: SpringValue,
}

impl Magnifier {
    fn follow(self, pointer_x: f64) {
        let is_resting = self.presence.get() < RESTING_PRESENCE;
        if is_resting {
            self.pointer.jump(pointer_x);
        } else {
            self.pointer.aim(pointer_x);
        }
        self.presence.aim(1.0);
    }
}

control! {
    MagnifiedDoc as "magnified-doc" {
        texts { default_value, value }
        events { on_value_change(String) }
    }
}

impl RenderOnce for MagnifiedDoc {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let given = self.value.map(|value| value.to_string());
        let first = self.default_value.unwrap_or_default().to_string();
        let value = use_held(window, cx, given, || first, self.on_value_change);
        let tabs = ImageTabs::new()
            .orientation(Orientation::Horizontal)
            .look(cn([Look::new().relative(), self.look]))
            .value(value.get())
            .on_value_change(move |next| value.change(next))
            .children(self.children);
        provide(DocValue(value), tabs)
    }
}

fn dock_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .w_fit()
        .items_end()
        .gap_2()
        .rounded(theme().radius_2xl)
        .px_2()
        .pt_2()
        .pb_1()
}

control! {
    MagnifiedDocDock as "magnified-doc-dock" {
        props {
            magnification: f64 = DEFAULT_MAGNIFICATION,
            distance: f64 = DEFAULT_DISTANCE,
        }
    }
}

impl RenderOnce for MagnifiedDocDock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_still = use_prefers_reduced_motion(cx);
        let magnifier = Magnifier {
            pointer: use_spring_follow(window, cx, 0.0, POINTER_SPRING),
            presence: use_spring_follow(window, cx, 0.0, PRESENCE_SPRING),
        };
        let context = DockContext {
            places: use_hook(window, cx, || CopyValue::new(Places::new())),
            pointer_x: magnifier.pointer.get(),
            presence: magnifier.presence.get(),
            magnification: self.magnification,
            distance: self.distance,
        };
        let label = self.attributes.label();
        let dock = self
            .attributes
            .draw(cn([dock_look(), self.look]))
            .on_mouse_move(move |event: &MouseMoveEvent, _, _| {
                if !is_still {
                    magnifier.follow(f64::from(event.position.x));
                }
            })
            .on_hover(move |is_over, _, _| {
                if !is_over {
                    magnifier.presence.aim(0.0);
                }
            })
            .children(self.children);
        let tabs = gpui_base::Tabs::new("dock")
            .axis(Axis::Horizontal)
            .when_some(label, |tabs, label| tabs.aria_label(label))
            .child(dock);
        let place = Look::new()
            .absolute()
            .bottom_3()
            .left(relative(0.5))
            .translate(relative(-0.5), px(0.0))
            .z(10);
        provide(context, div().look(place).child(tabs))
    }
}

fn label_look(is_named: bool, growth: f64) -> Look {
    let look = Look::new()
        .surface_raised()
        .absolute()
        .bottom(relative(1.0))
        .left(relative(0.5))
        .mb_2()
        .translate(relative(-0.5), px(-growth as f32))
        .rounded(theme().radius_lg)
        .px_2()
        .py_0p5()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .pointer_events_none()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default);
    if is_named {
        return look.opacity(1.0);
    }
    look
}

fn tab_look(scale: f64) -> Look {
    let theme = theme();
    Look::new()
        .keycap_3d()
        .flex()
        .size_10()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(theme.radius_xl)
        .text_color(theme.foreground)
        .cursor_pointer()
        .origin(0.5, 1.0)
        .scale(scale as f32)
        .svg_look(|look| look.size_5())
}

fn dot_look(is_active: bool) -> Look {
    let look = Look::new()
        .size_1()
        .rounded_full()
        .bg(theme().foreground)
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default);
    if is_active {
        return look.opacity(1.0);
    }
    look
}

control! {
    MagnifiedDocItem as "magnified-doc-item" {
        texts { value, label }
    }
}

impl RenderOnce for MagnifiedDocItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dock = use_context::<DockContext>(window, cx);
        let DocValue(shown) = use_context::<DocValue>(window, cx);
        let value = self.value.unwrap_or_default();
        let label = self.label.unwrap_or_default();
        let TabLink { id, .. } = use_tab_link(window, cx, &value);
        let focus = use_focus_handle(window, cx);
        let is_hovered = use_signal(window, cx, || false);
        let is_active = shown.get() == *value;
        let is_focused = focus.contains_focused(window, cx);
        let is_reached = is_focused && window.last_input_was_keyboard();
        let is_named = is_hovered.get() || is_reached;
        let focused_value = value.to_string();
        use_reactive_effect(window, cx, is_focused, move |is_focused| {
            let is_shown = shown.peek() == focused_value;
            if is_focused && !is_shown {
                shown.change(focused_value.clone());
            }
        });
        let gone = value.clone();
        use_drop(window, cx, move || {
            if let Ok(mut places) = dock.places.try_write() {
                places.remove(&gone);
            }
        });
        let magnified = dock.magnified(&value);
        let place = use_box(window, cx);
        if let Some(bounds) = place.get() {
            dock.places.write().insert(value.clone(), bounds);
        }
        let theme = theme();
        let face = div()
            .look(cn([tab_look(magnified.scale), self.look]))
            .children(self.children);
        let ring = BoxShadow::new(px(0.0), px(0.0), theme.ring).spread_radius(px(4.0));
        let gap = BoxShadow::new(px(0.0), px(0.0), theme.background).spread_radius(px(2.0));
        let chosen = value.to_string();
        let tab = gpui_base::Tab::new(SharedString::from(id))
            .selected(is_active)
            .accessibility_label(label.clone())
            .rounded(theme.radius_xl)
            .focus_visible(move |style| style.shadow(vec![ring, gap]))
            .on_click(move |_, _, _| shown.change(chosen.clone()))
            .child(face);
        let item = Look::new()
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .translate(px(magnified.shift as f32), px(0.0));
        let item = div()
            .look(item)
            .child(tab)
            .child(div().look(dot_look(is_active)))
            .child(
                div()
                    .look(label_look(is_named, magnified.growth))
                    .child(label),
            );
        div()
            .id("item")
            .relative()
            .track_focus(&focus)
            .on_hover(move |is_over, _, _| is_hovered.set(*is_over))
            .child(place.probe())
            .child(item)
    }
}
