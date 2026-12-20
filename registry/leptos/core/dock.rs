#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::ev;
use leptos::html::{A, Div};
use leptos::prelude::*;
use leptos::web_sys::DomRect;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    EASE_IN_OUT, PresenceMotion, SpringOptions, Target, Transition, use_presence, use_spring_value,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

/// What the dock shares with its items.
#[derive(Clone, Copy)]
struct DockContext {
    /// Where the pointer is across the page: infinite when it is away.
    pointer: RwSignal<f64>,
    spring: DockSpring,
    /// The width of the item under the pointer.
    peak_width: f64,
    distance: f64,
    item_size: f64,
}

/// What an item shares with its label and its icon.
#[derive(Clone, Copy)]
struct DockItemContext {
    width: Signal<f64>,
    is_hovered: RwSignal<bool>,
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

/// The width of an item whose middle stands `offset` pixels from the
/// pointer: the peak under it, the resting size from `distance` on.
fn width_of(offset: f64, dock: &DockContext) -> f64 {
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
fn offset_from(pointer: f64, rect: Option<DomRect>) -> f64 {
    let Some(rect) = rect else {
        return pointer;
    };
    let half = rect.width() / 2.0;
    pointer - rect.x() - half
}

fn is_activation_key(key: &str) -> bool {
    matches!(key, "Enter" | " ")
}

fn is_touch(event: &ev::PointerEvent) -> bool {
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
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// How far the pointer reaches, in pixels.
    #[prop(default = DEFAULT_DISTANCE)]
    distance: f64,
    /// The height of the panel, in pixels.
    #[prop(default = DEFAULT_PANEL_HEIGHT)]
    panel_height: f64,
    /// The width of the item under the pointer, in pixels.
    #[prop(default = DEFAULT_MAGNIFICATION)]
    magnification: f64,
    /// The width of an item at rest, in pixels.
    #[prop(default = DEFAULT_ITEM_SIZE)]
    item_size: f64,
    /// Keeps every item at its resting size.
    #[prop(optional)]
    disable_magnification: bool,
    /// The spring that carries the sizes.
    #[prop(optional)]
    spring: DockSpring,
    /// The `DockItem`s and `DockSeparator`s.
    children: Children,
) -> impl IntoView {
    let context = DockContext {
        pointer: RwSignal::new(f64::INFINITY),
        spring,
        peak_width: peak_width_of(disable_magnification, magnification, item_size),
        distance,
        item_size,
    };
    let max_height = max_height_of(magnification);
    let wanted_height = Memo::new(move |_| {
        let is_away = context.pointer.get().is_infinite();
        if is_away {
            return panel_height;
        }
        max_height
    });
    let reduces_motion = use_prefers_reduced_motion();
    let height = use_spring_value(wanted_height.into(), spring.options(), reduces_motion);
    let classes = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[PANEL, &caller_class])
    };
    let track = move |event: ev::MouseEvent| {
        let across = f64::from(event.client_x());
        context.pointer.set(across);
    };
    view! {
        <div
            style=move || format!("height:{}px;scrollbar-width:none", height.get())
            class="mx-2 flex max-w-full items-end overflow-x-auto"
        >
            <div
                on:mousemove=track
                on:mouseleave=move |_| context.pointer.set(f64::INFINITY)
                class=classes
                style=format!("height:{panel_height}px")
                role="toolbar"
                aria-label="Application dock"
            >
                <Provider value=context>{children()}</Provider>
            </div>
        </div>
    }
}

/// An item of a `Dock`: a link with `href`, a button otherwise. It holds a
/// `DockLabel` and a `DockIcon`.
#[component]
pub fn DockItem(
    /// Classes for the item.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Where the item leads. It is then a link.
    #[prop(into, optional)]
    href: Option<String>,
    /// Runs when the item is clicked, or pressed with Enter or Space.
    #[prop(into, optional)]
    on_click: Option<Callback<()>>,
    /// The item's label and icon.
    children: Children,
) -> impl IntoView {
    let dock = expect_context::<DockContext>();
    let link = NodeRef::<A>::new();
    let button = NodeRef::<Div>::new();
    let is_hovered = RwSignal::new(false);
    let wanted_width = Memo::new(move |_| {
        let pointer = dock.pointer.get();
        if pointer.is_infinite() {
            return dock.item_size;
        }
        let link_element = link.get_untracked();
        let link_rect = link_element.map(|link| link.get_bounding_client_rect());
        let button_element = button.get_untracked();
        let button_rect = button_element.map(|button| button.get_bounding_client_rect());
        let rect = link_rect.or(button_rect);
        let offset = offset_from(pointer, rect);
        width_of(offset, &dock)
    });
    let reduces_motion = use_prefers_reduced_motion();
    let width = use_spring_value(wanted_width.into(), dock.spring.options(), reduces_motion);
    let context = DockItemContext { width, is_hovered };
    let style = move || format!("width:{}px", width.get());
    let classes = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ITEM, &caller_class])
    };
    let activate = move || {
        if let Some(on_click) = on_click {
            on_click.run(());
        }
    };
    let enter = move |event: ev::PointerEvent| {
        if !is_touch(&event) {
            is_hovered.set(true);
        }
    };
    let leave = move |event: ev::PointerEvent| {
        if !is_touch(&event) {
            is_hovered.set(false);
        }
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let is_activation = is_activation_key(&event.key());
        if !is_activation {
            return;
        }
        event.prevent_default();
        activate();
    };
    let content = view! { <Provider value=context>{children()}</Provider> };
    if let Some(href) = href {
        return view! {
            <a
                node_ref=link
                href=href
                on:click=move |_| activate()
                style=style
                on:pointerenter=enter
                on:pointerleave=leave
                on:focusin=move |_| is_hovered.set(true)
                on:focusout=move |_| is_hovered.set(false)
                class=classes
            >
                {content}
            </a>
        }
        .into_any();
    }
    view! {
        <div
            node_ref=button
            tabindex="0"
            role="button"
            on:click=move |_| activate()
            on:keydown=press_key
            style=style
            on:pointerenter=enter
            on:pointerleave=leave
            on:focusin=move |_| is_hovered.set(true)
            on:focusout=move |_| is_hovered.set(false)
            class=classes
        >
            {content}
        </div>
    }
    .into_any()
}

/// The name of an item, shown above it under the pointer or the focus.
#[component]
pub fn DockLabel(
    /// Classes for the label.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The name of the item.
    children: ChildrenFn,
) -> impl IntoView {
    let item = expect_context::<DockItemContext>();
    let reduces_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || label_motion_of(reduces_motion.get()));
    let presence = use_presence(item.is_hovered, motion);
    let classes = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[LABEL, &caller_class])
    };
    let name = children.clone();
    view! {
        <span class="sr-only">{name()}</span>
        <Show when=move || presence.is_mounted()>
            <div
                node_ref=presence.node()
                class=classes
                aria-hidden="true"
                style=move || presence.style()
            >
                {children()}
            </div>
        </Show>
    }
}

/// A line between two groups of items.
#[component]
pub fn DockSeparator(
    /// Classes for the line.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[SEPARATOR, &caller_class])
    };
    view! { <div role="separator" aria-orientation="vertical" class=classes></div> }
}

/// The picture of an item, half as wide as the item.
#[component]
pub fn DockIcon(
    /// Classes for the picture's box.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The picture.
    children: Children,
) -> impl IntoView {
    let item = expect_context::<DockItemContext>();
    let style = move || {
        let half = item.width.get() / 2.0;
        format!("width:{half}px")
    };
    let classes = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ICON, &caller_class])
    };
    view! {
        <div style=style class=classes>
            {children()}
        </div>
    }
}
