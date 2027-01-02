#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{Bounds, ClickEvent, MouseMoveEvent, Pixels, Role, canvas};
use ndekoui_gpui::control::{text_of, use_focus_handle};
use ndekoui_gpui::motion::{
    Carry, EASE_IN_OUT, PresenceMotion, SpringOptions, Target, Transition, use_presence,
    use_spring_value,
};
use ndekoui_gpui::prelude::*;

const DOCK_HEIGHT: f64 = 128.0;

const DEFAULT_MAGNIFICATION: f64 = 80.0;

const DEFAULT_DISTANCE: f64 = 150.0;

const DEFAULT_PANEL_HEIGHT: f64 = 64.0;

const DEFAULT_ITEM_SIZE: f64 = 40.0;

const HEADROOM: f64 = 4.0;

const LABEL_RISE: f64 = 10.0;

const LABEL_FADE: Transition = Transition::tween(0.2, EASE_IN_OUT);

const LABEL_LOW: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const LABEL_RAISED: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DockSpring {
    pub mass: f64,
    pub stiffness: f64,
    pub damping: f64,
}

impl Default for DockSpring {
    fn default() -> Self {
        Self {
            mass: 0.1,
            stiffness: 150.0,
            damping: 12.0,
        }
    }
}

impl DockSpring {
    fn options(self) -> SpringOptions {
        SpringOptions::physical(self.stiffness, self.damping, self.mass)
    }
}

#[derive(Clone, Copy, PartialEq)]
struct DockSizes {
    peak_width: f64,
    distance: f64,
    item_size: f64,
}

#[derive(Clone, Copy)]
struct DockContext {
    /// Where the pointer is across the window, or nothing when it is away.
    pointer: Option<f64>,
    spring: DockSpring,
    sizes: DockSizes,
}

#[derive(Clone, Copy)]
struct DockItemContext {
    width: f64,
    is_named: bool,
}

fn peak_width_of(disable_magnification: bool, magnification: f64, item_size: f64) -> f64 {
    if disable_magnification {
        return item_size;
    }
    magnification
}

fn max_height_of(magnification: f64) -> f64 {
    let half = magnification / 2.0;
    let needed = magnification + half + HEADROOM;
    needed.max(DOCK_HEIGHT)
}

fn height_of(is_away: bool, panel_height: f64, magnification: f64) -> f64 {
    if is_away {
        return panel_height;
    }
    max_height_of(magnification)
}

impl DockContext {
    fn width_of(&self, item: Bounds<Pixels>) -> f64 {
        let sizes = self.sizes;
        let Some(pointer) = self.pointer else {
            return sizes.item_size;
        };
        let middle = f64::from(item.center().x);
        let away = (pointer - middle).abs();
        let is_out_of_reach = away >= sizes.distance;
        if is_out_of_reach {
            return sizes.item_size;
        }
        let nearness = 1.0 - away / sizes.distance;
        let growth = sizes.peak_width - sizes.item_size;
        sizes.item_size + growth * nearness
    }
}

fn label_motion_of(reduces_motion: bool) -> PresenceMotion {
    let mut transition = LABEL_FADE;
    if reduces_motion {
        transition = Transition::Instant;
    }
    PresenceMotion {
        initial: LABEL_LOW,
        animate: LABEL_RAISED,
        exit: LABEL_LOW,
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    }
}

fn panel_look() -> Look {
    let theme = theme();
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0));
    Look::new()
        .mx_auto()
        .flex()
        .w_fit()
        .gap_4()
        .rounded(theme.radius_2xl)
        .bg(theme.card)
        .px_4()
        .hairline_ring()
        .ring_color(theme.border)
        .shadow_css(&[shade])
}

pub struct Dock {
    key: Key,
    look: Look,
    distance: f64,
    panel_height: f64,
    magnification: f64,
    item_size: f64,
    disable_magnification: bool,
    spring: DockSpring,
    children: Vec<AnyElement>,
}

component!(Dock);
ndekoui_gpui::default_new!(Dock);

impl Dock {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            distance: DEFAULT_DISTANCE,
            panel_height: DEFAULT_PANEL_HEIGHT,
            magnification: DEFAULT_MAGNIFICATION,
            item_size: DEFAULT_ITEM_SIZE,
            disable_magnification: false,
            spring: DockSpring::default(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn distance(mut self, distance: f64) -> Self {
        self.distance = distance;
        self
    }

    pub fn panel_height(mut self, panel_height: f64) -> Self {
        self.panel_height = panel_height;
        self
    }

    pub fn magnification(mut self, magnification: f64) -> Self {
        self.magnification = magnification;
        self
    }

    pub fn item_size(mut self, item_size: f64) -> Self {
        self.item_size = item_size;
        self
    }

    pub fn disable_magnification(mut self, disable_magnification: bool) -> Self {
        self.disable_magnification = disable_magnification;
        self
    }

    pub fn spring(mut self, spring: DockSpring) -> Self {
        self.spring = spring;
        self
    }
}

impl ParentElement for Dock {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Dock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pointer = use_signal(window, cx, || None::<f64>);
        let is_still = prefers_reduced_motion(cx);
        let peak_width = peak_width_of(
            self.disable_magnification,
            self.magnification,
            self.item_size,
        );
        let context = DockContext {
            pointer: pointer.get(),
            spring: self.spring,
            sizes: DockSizes {
                peak_width,
                distance: self.distance,
                item_size: self.item_size,
            },
        };
        let is_away = context.pointer.is_none();
        let wanted_height = height_of(is_away, self.panel_height, self.magnification);
        let options = self.spring.options();
        let height = use_spring_value(window, cx, wanted_height, options, is_still);
        let panel = div()
            .id("panel")
            .role(Role::Toolbar)
            .aria_label("Application dock")
            .look(cn([panel_look(), self.look]))
            .h(px(self.panel_height as f32))
            .on_mouse_move(move |event: &MouseMoveEvent, _, _| {
                pointer.set(Some(f64::from(event.position.x)));
            })
            .on_hover(move |is_over, _, _| {
                if !is_over {
                    pointer.set(None);
                }
            })
            .children(self.children);
        let dock = div()
            .id("dock")
            .mx_2()
            .h(px(height.get() as f32))
            .flex()
            .max_w_full()
            .items_end()
            .overflow_x_scroll()
            .child(panel);
        provide(context, dock)
    }
}

pub struct DockItem {
    key: Key,
    look: Look,
    href: Option<SharedString>,
    on_click: Option<Callback<()>>,
    children: Vec<AnyElement>,
}

component!(DockItem);
ndekoui_gpui::default_new!(DockItem);

impl DockItem {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            href: None,
            on_click: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(()) + 'static) -> Self {
        self.on_click = Some(Callback::new(on_click));
        self
    }
}

impl ParentElement for DockItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DockItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dock = use_context::<DockContext>(window, cx);
        let is_still = prefers_reduced_motion(cx);
        let focus = use_focus_handle(window, cx);
        let is_hovered = use_signal(window, cx, || false);
        let place = use_hook(window, cx, || CopyValue::new(Bounds::default()));
        let wanted_width = dock.width_of(place.get());
        let options = dock.spring.options();
        let width = use_spring_value(window, cx, wanted_width, options, is_still);
        let width = width.get();
        let context = DockItemContext {
            width,
            is_named: is_hovered.get() || focus.is_focused(window),
        };
        let mut role = Role::Button;
        if self.href.is_some() {
            role = Role::Link;
        }
        let address = self.href.filter(|href| href.contains(':'));
        let on_click = self.on_click;
        let press = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            if let Some(on_click) = &on_click {
                on_click.call(());
            }
            if let Some(address) = &address {
                cx.open_url(address);
            }
        };
        let probe = canvas(move |bounds, _, _| place.set(bounds), |_, (), _, _| {});
        let look = Look::new()
            .relative()
            .flex()
            .items_center()
            .justify_center();
        let item = div()
            .id("item")
            .role(role)
            .track_focus(&focus.tab_stop(true))
            .look(cn([look, self.look]))
            .w(px(width as f32))
            .flex_shrink_0()
            .on_click(press)
            .on_hover(move |is_over, _, _| is_hovered.set(*is_over))
            .child(probe.absolute().inset_0())
            .children(self.children);
        provide(context, item)
    }
}

pub struct DockLabel {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(DockLabel);
ndekoui_gpui::default_new!(DockLabel);

impl DockLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for DockLabel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn label_look(share: f64) -> Look {
    let rise = LABEL_RISE * share;
    Look::new()
        .surface_raised()
        .absolute()
        .top(px(-24.0))
        .left(relative(0.5))
        .translate(relative(-0.5), px(-rise as f32))
        .w_fit()
        .rounded(theme().radius_lg)
        .px_2()
        .py_0p5()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
}

impl RenderOnce for DockLabel {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let item = use_context::<DockItemContext>(window, cx);
        let is_still = prefers_reduced_motion(cx);
        let motion = label_motion_of(is_still);
        let presence = use_presence(window, cx, item.is_named, motion);
        let name = text_of(&mut self.children);
        let spoken = name.map(|name| div().look(Look::new().sr_only()).child(name));
        let is_shown = presence.is_mounted();
        let place = Look::new().absolute().inset_0();
        div().look(place).children(spoken).when(is_shown, |label| {
            let look = cn([label_look(presence.share()), presence.look(), self.look]);
            let raised = div().look(look).children(self.children);
            label.child(raised.carried(presence))
        })
    }
}

pub struct DockSeparator {
    key: Key,
    look: Look,
}

component!(DockSeparator);
ndekoui_gpui::default_new!(DockSeparator);

impl DockSeparator {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for DockSeparator {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let line = Look::new()
            .hairline_l()
            .border_color(theme().border)
            .h_8()
            .flex_shrink_0()
            .self_center();
        div()
            .id("separator")
            .role(Role::Splitter)
            .look(cn([line, self.look]))
    }
}

pub struct DockIcon {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(DockIcon);
ndekoui_gpui::default_new!(DockIcon);

impl DockIcon {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for DockIcon {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DockIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let item = use_context::<DockItemContext>(window, cx);
        let half = item.width / 2.0;
        let icon = Look::new().flex().items_center().justify_center();
        div()
            .look(cn([icon, self.look]))
            .w(px(half as f32))
            .h(px(half as f32))
            .children(self.children)
    }
}
