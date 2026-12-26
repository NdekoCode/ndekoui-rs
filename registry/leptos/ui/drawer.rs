#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element as PageElement;
use ndekoui_leptos::cn;
use ndekoui_leptos::dialog::{
    DialogBackdrop, DialogClose as DialogClosePrimitive,
    DialogDescription as DialogDescriptionPrimitive, DialogPopup, DialogPortal, DialogRoot,
    DialogTitle as DialogTitlePrimitive, DialogTrigger as DialogTriggerPrimitive,
};
use ndekoui_leptos::motion::{ValueVelocity, use_measured_size};
use ndekoui_leptos::time::now_ms;

use crate::components::lib::recipes::OVERLAY_BACKDROP;

const POPUP: &str = "pointer-events-none fixed inset-x-0 bottom-0 z-50 mx-auto w-full max-w-lg outline-none transition-[translate] duration-300 ease-(--ease-drawer) data-ending-style:translate-y-full data-ending-style:duration-200 data-starting-style:translate-y-full motion-reduce:transition-none";

const PANEL: &str = "bg-card text-card-foreground hairline-ring ring-border pointer-events-auto relative flex max-h-[92dvh] flex-col rounded-t-2xl shadow-xl shadow-black/8 after:absolute after:inset-x-0 after:top-full after:h-40 after:bg-card";

const PANEL_SETTLES: &str =
    "transition-[translate] duration-300 ease-(--ease-drawer) motion-reduce:transition-none";

const GRIP: &str = "group/grip flex h-7 w-full shrink-0 cursor-grab touch-none items-center justify-center rounded-t-2xl outline-none active:cursor-grabbing";

const GRIP_BAR: &str = "bg-foreground/20 group-hover/grip:bg-foreground/35 group-focus-visible/grip:bg-primary h-1 w-9 rounded-full transition-colors duration-150";

const BODY: &str = "flex min-h-0 flex-col";

const HEADER: &str = "flex shrink-0 flex-col gap-1 px-5 pb-3";

const CONTENT: &str = "min-h-0 flex-1 overflow-y-auto overscroll-contain px-5 pb-4";

const FOOTER: &str =
    "flex shrink-0 flex-col gap-2 px-5 pt-3 pb-[max(1.25rem,env(safe-area-inset-bottom))]";

const TITLE: &str = "text-base font-semibold text-balance";

const DESCRIPTION: &str = "text-muted-foreground text-[13px]";

const WHOLE: f64 = 100.0;

const STRETCH: f64 = 0.2;

const THROW_SECONDS: f64 = 0.18;

const DRAG_SLACK_PX: f64 = 4.0;

const CLOSE_SHARE: f64 = 0.35;

const GRIP_ROW: &str = "1.75rem";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Landing {
    Snap(usize),
    Close,
}

fn highest_of(snap_points: &[f64]) -> Option<f64> {
    snap_points.iter().copied().reduce(f64::max)
}

fn stretched_of(distance: f64, room_above: f64) -> f64 {
    let past = -room_above - distance;
    if past <= 0.0 {
        return distance;
    }
    -room_above - past * STRETCH
}

fn landing_of(snap_points: &[f64], snap: usize, thrown: f64, panel_height: f64) -> Landing {
    let Some(highest) = highest_of(snap_points) else {
        let is_far = thrown > panel_height * CLOSE_SHARE;
        if is_far {
            return Landing::Close;
        }
        return Landing::Snap(0);
    };
    let viewport = panel_height / highest;
    let shown = snap_points[snap] - thrown / viewport;
    let mut landing = Landing::Close;
    let mut nearest = shown.abs();
    for (index, point) in snap_points.iter().enumerate() {
        let distance = (shown - point).abs();
        if distance < nearest {
            nearest = distance;
            landing = Landing::Snap(index);
        }
    }
    landing
}

fn neighbour_of(snap_points: &[f64], snap: usize, is_up: bool) -> Landing {
    if is_up {
        let last = snap_points.len().saturating_sub(1);
        return Landing::Snap(last.min(snap + 1));
    }
    if snap == 0 {
        return Landing::Close;
    }
    Landing::Snap(snap - 1)
}

fn clicked_of(snap_points: &[f64], snap: usize) -> Landing {
    if snap_points.len() < 2 {
        return Landing::Close;
    }
    let is_highest = snap + 1 == snap_points.len();
    if is_highest {
        return Landing::Snap(0);
    }
    Landing::Snap(snap + 1)
}

fn hidden_share_of(snap_points: &[f64], snap: usize) -> f64 {
    let highest = highest_of(snap_points).unwrap_or_default();
    let shown = snap_points.get(snap).copied().unwrap_or_default();
    (highest - shown) * WHOLE
}

fn panel_style_of(snap_points: &[f64], snap: usize, pulled: Option<f64>) -> String {
    let hidden = hidden_share_of(snap_points, snap);
    let distance = pulled.unwrap_or_default();
    let place = format!("translate:0 calc({hidden}dvh + {distance}px)");
    let Some(highest) = highest_of(snap_points) else {
        return place;
    };
    let height = highest * WHOLE;
    format!("height:{height}dvh;{place}")
}

fn body_style_of(snap_points: &[f64], snap: usize) -> Option<String> {
    let shown = snap_points.get(snap)?;
    let height = shown * WHOLE;
    Some(format!("height:calc({height}dvh - {GRIP_ROW})"))
}

fn grip_label_of(snap_points: &[f64], snap: usize) -> String {
    if snap_points.len() < 2 {
        return "Close the drawer".to_string();
    }
    let shown = snap_points.get(snap).copied().unwrap_or_default();
    let percent = (shown * WHOLE).round();
    format!("Resize the drawer, {percent}% of the screen. Use the up and down arrows")
}

fn settle_class_of(is_pulled: bool) -> &'static str {
    if is_pulled {
        return "";
    }
    PANEL_SETTLES
}

#[derive(Clone, Copy)]
struct DrawerContext {
    set_open: Callback<bool>,
}

#[component]
pub fn Drawer(
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    let own_open = RwSignal::new(default_open);
    let is_open = Signal::derive(move || {
        let held = open.get();
        held.unwrap_or_else(|| own_open.get())
    });
    let set_open = Callback::new(move |next: bool| {
        own_open.set(next);
        if let Some(on_open_change) = on_open_change {
            on_open_change.run(next);
        }
    });
    let drawer = DrawerContext { set_open };
    view! {
        <DialogRoot open=is_open on_open_change=set_open>
            <Provider value=drawer>{children()}</Provider>
        </DialogRoot>
    }
}

#[component]
pub fn DrawerTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <DialogTriggerPrimitive class=class disabled=disabled attr:data-slot="drawer-trigger">
            {children()}
        </DialogTriggerPrimitive>
    }
}

#[component]
pub fn DrawerClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    children: Children,
) -> impl IntoView {
    view! {
        <DialogClosePrimitive
            class=class
            disabled=disabled
            nostrip:on_click=on_click
            attr:data-slot="drawer-close"
        >
            {children()}
        </DialogClosePrimitive>
    }
}

#[component]
pub fn DrawerContent(
    #[prop(into, optional)] snap_points: Vec<f64>,
    #[prop(optional)] default_snap: usize,
    #[prop(into, optional)] on_snap_change: Option<Callback<usize>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let snap_points = StoredValue::new(snap_points);
    let children = StoredValue::new(children);
    let classes = Signal::derive(move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[POPUP, &caller_classes])
    });
    view! {
        <DialogPortal>
            <DialogBackdrop class=OVERLAY_BACKDROP />
            <DialogPopup class=classes attr:data-slot="drawer-content">
                <DrawerPanel
                    snap_points=snap_points.get_value()
                    default_snap=default_snap
                    on_snap_change=on_snap_change
                >
                    {children.with_value(|children| children())}
                </DrawerPanel>
            </DialogPopup>
        </DialogPortal>
    }
}

fn capture_pointer(event: &ev::PointerEvent) {
    let current = event.current_target();
    let grip = current.and_then(|current| current.dyn_into::<PageElement>().ok());
    if let Some(grip) = grip {
        let _ = grip.set_pointer_capture(event.pointer_id());
    }
}

#[component]
fn DrawerPanel(
    snap_points: Vec<f64>,
    default_snap: usize,
    on_snap_change: Option<Callback<usize>>,
    children: Children,
) -> impl IntoView {
    let drawer = expect_context::<DrawerContext>();
    let measured = use_measured_size();
    let points = StoredValue::new(snap_points);
    let snap = RwSignal::new(default_snap);
    let start_y = StoredValue::new(None::<f64>);
    let pulled = RwSignal::new(None::<f64>);
    let speed = StoredValue::new(ValueVelocity::new(0.0, 0.0));
    let was_dragged = StoredValue::new(false);
    let panel_height = move || {
        let size = untrack(|| measured.size());
        size.map(|size| size.height).unwrap_or_default()
    };
    let land = move |landing: Landing| match landing {
        Landing::Close => drawer.set_open.run(false),
        Landing::Snap(next) => {
            pulled.set(None);
            let is_new = snap.get_untracked() != next;
            if !is_new {
                return;
            }
            snap.set(next);
            if let Some(on_snap_change) = on_snap_change {
                on_snap_change.run(next);
            }
        }
    };
    let start_pull = move |event: ev::PointerEvent| {
        capture_pointer(&event);
        start_y.set_value(Some(f64::from(event.client_y())));
        speed.set_value(ValueVelocity::new(0.0, now_ms()));
        was_dragged.set_value(false);
    };
    let pull = move |event: ev::PointerEvent| {
        let Some(origin) = start_y.get_value() else {
            return;
        };
        let distance = f64::from(event.client_y()) - origin;
        speed.update_value(|speed| speed.set(distance, now_ms()));
        if distance.abs() > DRAG_SLACK_PX {
            was_dragged.set_value(true);
        }
        let at = snap.get_untracked();
        let hidden = points.with_value(|points| hidden_share_of(points, at));
        let highest = points
            .with_value(|points| highest_of(points))
            .unwrap_or(1.0);
        let room_above = panel_height() / highest * hidden / WHOLE;
        pulled.set(Some(stretched_of(distance, room_above)));
    };
    let release = move |_: ev::PointerEvent| {
        let was_pulling = start_y.get_value().is_some();
        start_y.set_value(None);
        if !was_pulling {
            return;
        }
        let distance = pulled.get_untracked().unwrap_or_default();
        let velocity = speed.with_value(|speed| speed.velocity(now_ms()));
        let thrown = distance + velocity * THROW_SECONDS;
        let at = snap.get_untracked();
        let landing = points.with_value(|points| landing_of(points, at, thrown, panel_height()));
        land(landing);
    };
    let click_grip = move |_: ev::MouseEvent| {
        let is_drag_end = was_dragged.get_value();
        was_dragged.set_value(false);
        if !is_drag_end {
            let at = snap.get_untracked();
            land(points.with_value(|points| clicked_of(points, at)));
        }
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_up = key == "ArrowUp";
        let is_down = key == "ArrowDown";
        let is_arrow = is_up || is_down;
        if !is_arrow {
            return;
        }
        event.prevent_default();
        let at = snap.get_untracked();
        land(points.with_value(|points| neighbour_of(points, at, is_up)));
    };
    let panel_class = move || {
        let is_pulled = pulled.get().is_some();
        cn(&[PANEL, settle_class_of(is_pulled)])
    };
    let panel_style = move || {
        let at = snap.get();
        let distance = pulled.get();
        points.with_value(|points| panel_style_of(points, at, distance))
    };
    let body_style = move || {
        let at = snap.get();
        points.with_value(|points| body_style_of(points, at))
    };
    let grip_label = move || {
        let at = snap.get();
        points.with_value(|points| grip_label_of(points, at))
    };
    view! {
        <div node_ref=measured.node() class=panel_class style=panel_style>
            <button
                type="button"
                aria-label=grip_label
                class=GRIP
                on:pointerdown=start_pull
                on:pointermove=pull
                on:pointerup=release
                on:pointercancel=release
                on:click=click_grip
                on:keydown=press_key
            >
                <span class=GRIP_BAR></span>
            </button>
            <div class=BODY style=body_style>
                {children()}
            </div>
        </div>
    }
}

#[component]
pub fn DrawerHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[HEADER, &caller_classes])
    };
    view! {
        <div data-slot="drawer-header" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn DrawerBody(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[CONTENT, &caller_classes])
    };
    view! {
        <div data-slot="drawer-body" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn DrawerFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[FOOTER, &caller_classes])
    };
    view! {
        <div data-slot="drawer-footer" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn DrawerTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[TITLE, &caller_classes])
    });
    view! {
        <DialogTitlePrimitive class=classes attr:data-slot="drawer-title">
            {children()}
        </DialogTitlePrimitive>
    }
}

#[component]
pub fn DrawerDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[DESCRIPTION, &caller_classes])
    });
    view! {
        <DialogDescriptionPrimitive class=classes attr:data-slot="drawer-description">
            {children()}
        </DialogDescriptionPrimitive>
    }
}
