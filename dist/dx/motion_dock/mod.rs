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
    pointer: Signal<f64>,
    spring: DockSpring,
    sizes: Signal<DockSizes>,
}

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

#[component]
pub fn Dock(
    #[props(into)] class: Option<String>,
    #[props(default = DEFAULT_DISTANCE)] distance: f64,
    #[props(default = DEFAULT_PANEL_HEIGHT)] panel_height: f64,
    #[props(default = DEFAULT_MAGNIFICATION)] magnification: f64,
    #[props(default = DEFAULT_ITEM_SIZE)] item_size: f64,
    #[props(default)] disable_magnification: bool,
    #[props(default)] spring: DockSpring,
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

#[component]
pub fn DockItem(
    #[props(into)] class: Option<String>,
    #[props(into)] href: Option<String>,
    onclick: Option<EventHandler<()>>,
    children: Element,
) -> Element {
    let dock = use_context::<DockContext>();
    let mut element = use_signal(|| None::<Rc<MountedData>>);
    let mut wanted_width = use_signal(|| dock.sizes.peek().item_size);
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

#[component]
pub fn DockLabel(#[props(into)] class: Option<String>, children: Element) -> Element {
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

#[component]
pub fn DockSeparator(#[props(into)] class: Option<String>) -> Element {
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[SEPARATOR, &caller_class]);
    rsx! {
        div { role: "separator", "aria-orientation": "vertical", class: classes }
    }
}

#[component]
pub fn DockIcon(#[props(into)] class: Option<String>, children: Element) -> Element {
    let item = use_context::<DockItemContext>();
    let half = (item.width)() / 2.0;
    let caller_class = class.unwrap_or_default();
    let classes = cn(&[ICON, &caller_class]);
    rsx! {
        div { style: "width:{half}px", class: classes, {children} }
    }
}
