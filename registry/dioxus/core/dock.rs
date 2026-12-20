#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::rc::Rc;

use dioxus::html::geometry::PixelsRect;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    EASE_IN_OUT, PresenceMotion, SpringOptions, Target, Transition, use_presence, use_spring_value,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

const DOCK_HEIGHT: f64 = 128.0;
const DEFAULT_MAGNIFICATION: f64 = 80.0;
const DEFAULT_DISTANCE: f64 = 150.0;
const DEFAULT_PANEL_HEIGHT: f64 = 64.0;
const DEFAULT_ITEM_SIZE: f64 = 40.0;

/// The room above the largest icon, in pixels.
const HEADROOM: f64 = 4.0;

const TOUCH: &str = "touch";

const PANEL: &str = "bg-card hairline-ring ring-border mx-auto flex w-fit gap-4 rounded-2xl px-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ITEM: &str = "relative inline-flex items-center justify-center";

const LABEL: &str = "surface-raised absolute -top-6 left-1/2 w-fit rounded-lg px-2 py-0.5 text-xs font-medium whitespace-pre";

const SEPARATOR: &str = "hairline-l border-border h-8 shrink-0 self-center";

const ICON: &str = "flex items-center justify-center";

const LABEL_FADE: Transition = Transition::tween(0.2, EASE_IN_OUT);

const LABEL_LOW: Target = Target {
    opacity: Some(0.0),
    opacity_transition: Some(LABEL_FADE),
    css: &[("transform", "translateX(-50%)")],
    ..Target::NONE
};

const LABEL_RAISED: Target = Target {
    opacity: Some(1.0),
    opacity_transition: Some(LABEL_FADE),
    css: &[("transform", "translateX(-50%) translateY(-10px)")],
    ..Target::NONE
};

/// The spring that carries the sizes after the pointer.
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

/// How the dock sizes its items.
#[derive(Clone, Copy, PartialEq)]
struct DockSizes {
    /// The width of the item under the pointer.
    peak_width: f64,
    distance: f64,
    item_size: f64,
}

/// What the dock shares with its items.
#[derive(Clone, Copy)]
struct DockContext {
    /// Where the pointer is across the page: infinite when it is away.
    pointer: Signal<f64>,
    spring: DockSpring,
    sizes: Signal<DockSizes>,
}

/// What an item shares with its label and its icon.
#[derive(Clone, Copy)]
struct DockItemContext {
    width: Signal<f64>,
    is_hovered: Signal<bool>,
}

fn peak_width_of(disable_magnification: bool, magnification: f64, item_size: f64) -> f64 {
    if disable_magnification {
        return item_size;
    }
    magnification
}

/// The height the dock grows to, so the largest icon fits.
fn max_height_of(magnification: f64) -> f64 {
    let half = magnification / 2.0;
    let needed = magnification + half + HEADROOM;
    needed.max(DOCK_HEIGHT)
}

/// The height of the dock: the panel's while the pointer is away.
fn height_of(is_away: bool, panel_height: f64, magnification: f64) -> f64 {
    if is_away {
        return panel_height;
    }
    max_height_of(magnification)
}

/// The width of an item whose middle stands `offset` pixels from the
/// pointer: the peak under it, the resting size from `distance` on.
fn width_of(offset: f64, dock: &DockSizes) -> f64 {
    let away = offset.abs();
    let is_out_of_reach = away >= dock.distance;
    if is_out_of_reach {
        return dock.item_size;
    }
    let nearness = 1.0 - away / dock.distance;
    let growth = dock.peak_width - dock.item_size;
    let grown = growth * nearness;
    dock.item_size + grown
}

/// How far the pointer stands from the middle of the item.
fn offset_from(pointer: f64, rect: &PixelsRect) -> f64 {
    let half = rect.width() / 2.0;
    pointer - rect.origin.x - half
}

fn is_activation_key(key: &str) -> bool {
    matches!(key, "Enter" | " ")
}

fn is_touch(event: &PointerEvent) -> bool {
    event.pointer_type() == TOUCH
}

fn label_transition_of(reduces_motion: bool) -> Transition {
    if reduces_motion {
        return Transition::Instant;
    }
    LABEL_FADE
}

fn label_motion_of(reduces_motion: bool) -> PresenceMotion {
    let transition = label_transition_of(reduces_motion);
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

/// A row of items that grow as the pointer comes near, on springs. Under
/// reduced motion the sizes follow the pointer at once.
#[component]
pub fn Dock(
    /// Classes for the panel.
    #[props(into)]
    class: Option<String>,
    /// How far the pointer reaches, in pixels.
    #[props(default = DEFAULT_DISTANCE)]
    distance: f64,
    /// The height of the panel, in pixels.
    #[props(default = DEFAULT_PANEL_HEIGHT)]
    panel_height: f64,
    /// The width of the item under the pointer, in pixels.
    #[props(default = DEFAULT_MAGNIFICATION)]
    magnification: f64,
    /// The width of an item at rest, in pixels.
    #[props(default = DEFAULT_ITEM_SIZE)]
    item_size: f64,
    /// Keeps every item at its resting size.
    #[props(default)]
    disable_magnification: bool,
    /// The spring that carries the sizes.
    #[props(default)]
    spring: DockSpring,
    /// The `DockItem`s and `DockSeparator`s.
    children: Element,
) -> Element {
    let sizes = DockSizes {
        peak_width: peak_width_of(disable_magnification, magnification, item_size),
        distance,
        item_size,
    };
    let context = use_context_provider(|| DockContext {
        pointer: Signal::new(f64::INFINITY),
        spring,
        sizes: Signal::new(sizes),
    });
    let mut kept_sizes = context.sizes;
    let has_new_sizes = *kept_sizes.peek() != sizes;
    if has_new_sizes {
        kept_sizes.set(sizes);
    }
    let mut pointer = context.pointer;
    let is_away = pointer().is_infinite();
    let wanted_height = height_of(is_away, panel_height, magnification);
    let reduces_motion = use_prefers_reduced_motion();
    let height = use_spring_value(wanted_height, spring.options(), reduces_motion());
    let current_height = height();
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[PANEL, &caller_class]);
    rsx! {
        div {
            style: "height:{current_height}px;scrollbar-width:none",
            class: "mx-2 flex max-w-full items-end overflow-x-auto",
            div {
                onmousemove: move |event: MouseEvent| {
                    let across = event.client_coordinates().x;
                    pointer.set(across);
                },
                onmouseleave: move |_| pointer.set(f64::INFINITY),
                class: classes,
                style: "height:{panel_height}px",
                role: "toolbar",
                "aria-label": "Application dock",
                {children}
            }
        }
    }
}

/// An item of a `Dock`: a link with `href`, a button otherwise. It holds a
/// `DockLabel` and a `DockIcon`.
#[component]
pub fn DockItem(
    /// Classes for the item.
    #[props(into)]
    class: Option<String>,
    /// Where the item leads. It is then a link.
    #[props(into)]
    href: Option<String>,
    /// Runs when the item is clicked, or pressed with Enter or Space.
    onclick: Option<EventHandler<()>>,
    /// The item's label and icon.
    children: Element,
) -> Element {
    let dock = use_context::<DockContext>();
    let mut element = use_signal(|| None::<Rc<MountedData>>);
    let mut wanted_width = use_signal(|| dock.sizes.peek().item_size);
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let sizes = (dock.sizes)();
        let pointer = (dock.pointer)();
        if pointer.is_infinite() {
            wanted_width.set(sizes.item_size);
            return;
        }
        let Some(item) = element.peek().clone() else {
            return;
        };
        spawn(async move {
            let measured = item.get_client_rect().await;
            // The pointer may have moved on while the page answered.
            let is_stale = *dock.pointer.peek() != pointer;
            if is_stale {
                return;
            }
            let Ok(rect) = measured else {
                return;
            };
            let offset = offset_from(pointer, &rect);
            wanted_width.set(width_of(offset, &sizes));
        });
    });
    let reduces_motion = use_prefers_reduced_motion();
    let width = use_spring_value(wanted_width(), dock.spring.options(), reduces_motion());
    let context = use_context_provider(|| DockItemContext {
        width,
        is_hovered: Signal::new(false),
    });
    let mut is_hovered = context.is_hovered;
    let current_width = width();
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[ITEM, &caller_class]);
    let activate = move || {
        if let Some(onclick) = onclick {
            onclick.call(());
        }
    };
    let enter = move |event: PointerEvent| {
        if !is_touch(&event) {
            is_hovered.set(true);
        }
    };
    let leave = move |event: PointerEvent| {
        if !is_touch(&event) {
            is_hovered.set(false);
        }
    };
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let is_activation = is_activation_key(&key);
        if !is_activation {
            return;
        }
        event.prevent_default();
        activate();
    };
    if let Some(href) = href {
        return rsx! {
            a {
                href,
                onclick: move |_| activate(),
                onmounted: move |event: MountedEvent| element.set(Some(event.data())),
                style: "width:{current_width}px",
                onpointerenter: enter,
                onpointerleave: leave,
                onfocusin: move |_| is_hovered.set(true),
                onfocusout: move |_| is_hovered.set(false),
                class: classes,
                {children}
            }
        };
    }
    rsx! {
        div {
            tabindex: "0",
            role: "button",
            onclick: move |_| activate(),
            onkeydown: press_key,
            onmounted: move |event: MountedEvent| element.set(Some(event.data())),
            style: "width:{current_width}px",
            onpointerenter: enter,
            onpointerleave: leave,
            onfocusin: move |_| is_hovered.set(true),
            onfocusout: move |_| is_hovered.set(false),
            class: classes,
            {children}
        }
    }
}

/// The name of an item, shown above it under the pointer or the focus.
#[component]
pub fn DockLabel(
    /// Classes for the label.
    #[props(into)]
    class: Option<String>,
    /// The name of the item.
    children: Element,
) -> Element {
    let item = use_context::<DockItemContext>();
    let reduces_motion = use_prefers_reduced_motion();
    let is_hovered = (item.is_hovered)();
    let presence = use_presence(is_hovered, label_motion_of(reduces_motion()));
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[LABEL, &caller_class]);
    let name = children.clone();
    rsx! {
        span { class: "sr-only", {name} }
        if presence.is_mounted() {
            div {
                class: classes,
                "aria-hidden": "true",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                {children}
            }
        }
    }
}

/// A line between two groups of items.
#[component]
pub fn DockSeparator(
    /// Classes for the line.
    #[props(into)]
    class: Option<String>,
) -> Element {
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[SEPARATOR, &caller_class]);
    rsx! {
        div { role: "separator", "aria-orientation": "vertical", class: classes }
    }
}

/// The picture of an item, half as wide as the item.
#[component]
pub fn DockIcon(
    /// Classes for the picture's box.
    #[props(into)]
    class: Option<String>,
    /// The picture.
    children: Element,
) -> Element {
    let item = use_context::<DockItemContext>();
    let half = (item.width)() / 2.0;
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[ICON, &caller_class]);
    rsx! {
        div { style: "width:{half}px", class: classes, {children} }
    }
}
