#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::dialog::{
    DialogBackdrop, DialogClose as DialogClosePrimitive,
    DialogDescription as DialogDescriptionPrimitive, DialogPopup, DialogPortal, DialogRoot,
    DialogTitle as DialogTitlePrimitive, DialogTrigger as DialogTriggerPrimitive,
};
use ndekoui_dioxus::motion::{ValueVelocity, use_measured_size};
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::{cn, use_id};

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

const CAPTURE_POINTER: &str = r#"
const [id, pointer] = await dioxus.recv();
const grip = document.getElementById(id);
if (grip) {
  try {
    grip.setPointerCapture(pointer);
  } catch (error) {}
}
"#;

#[derive(Clone, Copy)]
struct DrawerContext {
    set_open: Callback<bool>,
}

#[component]
pub fn Drawer(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    let mut own_open = use_signal(|| default_open);
    let is_open = open.unwrap_or(own_open());
    let set_open = use_callback(move |next: bool| {
        own_open.set(next);
        if let Some(on_open_change) = on_open_change {
            on_open_change.call(next);
        }
    });
    use_context_provider(|| DrawerContext { set_open });
    rsx! {
        DialogRoot { open: is_open, on_open_change: move |next: bool| set_open.call(next), {children} }
    }
}

#[component]
pub fn DrawerTrigger(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        DialogTriggerPrimitive {
            class,
            disabled,
            "data-slot": "drawer-trigger",
            attributes,
            {children}
        }
    }
}

#[component]
pub fn DrawerClose(
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        DialogClosePrimitive {
            class,
            disabled,
            onclick,
            "data-slot": "drawer-close",
            attributes,
            {children}
        }
    }
}

#[component]
pub fn DrawerContent(
    #[props(into, default)] snap_points: Vec<f64>,
    #[props(default)] default_snap: usize,
    on_snap_change: Option<EventHandler<usize>>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[POPUP, &caller_classes]);
    rsx! {
        DialogPortal {
            DialogBackdrop { class: OVERLAY_BACKDROP }
            DialogPopup { class: classes, "data-slot": "drawer-content",
                DrawerPanel {
                    snap_points,
                    default_snap,
                    on_snap_change,
                    {children}
                }
            }
        }
    }
}

#[component]
fn DrawerPanel(
    snap_points: Vec<f64>,
    default_snap: usize,
    on_snap_change: Option<EventHandler<usize>>,
    children: Element,
) -> Element {
    let drawer = use_context::<DrawerContext>();
    let grip_id = use_id();
    let measured = use_measured_size();
    let mut snap = use_signal(|| default_snap);
    let mut start_y = use_signal(|| None::<f64>);
    let mut pulled = use_signal(|| None::<f64>);
    let mut speed = use_hook(|| CopyValue::new(ValueVelocity::new(0.0, 0.0)));
    let mut was_dragged = use_hook(|| CopyValue::new(false));
    let points = snap_points.clone();
    let land = use_callback(move |landing: Landing| match landing {
        Landing::Close => drawer.set_open.call(false),
        Landing::Snap(next) => {
            pulled.set(None);
            let is_new = *snap.peek() != next;
            if !is_new {
                return;
            }
            snap.set(next);
            if let Some(on_snap_change) = on_snap_change {
                on_snap_change.call(next);
            }
        }
    });
    let capture_id = grip_id.clone();
    let start_pull = move |event: PointerEvent| {
        let script = document::eval(CAPTURE_POINTER);
        let _ = script.send((capture_id.clone(), event.pointer_id()));
        start_y.set(Some(event.client_coordinates().y));
        speed.set(ValueVelocity::new(0.0, now_ms()));
        was_dragged.set(false);
    };
    let pull_points = points.clone();
    let pull = move |event: PointerEvent| {
        let Some(origin) = *start_y.peek() else {
            return;
        };
        let distance = event.client_coordinates().y - origin;
        speed.with_mut(|speed| speed.set(distance, now_ms()));
        if distance.abs() > DRAG_SLACK_PX {
            was_dragged.set(true);
        }
        let panel_height = measured.size().map(|size| size.height).unwrap_or_default();
        let hidden = hidden_share_of(&pull_points, *snap.peek());
        let highest = highest_of(&pull_points).unwrap_or(1.0);
        let room_above = panel_height / highest * hidden / WHOLE;
        pulled.set(Some(stretched_of(distance, room_above)));
    };
    let release_points = points.clone();
    let release = use_callback(move |_: ()| {
        let was_pulling = start_y.peek().is_some();
        start_y.set(None);
        if !was_pulling {
            return;
        }
        let distance = pulled.peek().unwrap_or_default();
        let velocity = speed.with(|speed| speed.velocity(now_ms()));
        let thrown = distance + velocity * THROW_SECONDS;
        let panel_height = measured.size().map(|size| size.height).unwrap_or_default();
        let at = *snap.peek();
        let landing = landing_of(&release_points, at, thrown, panel_height);
        land.call(landing);
    });
    let click_points = points.clone();
    let click_grip = move |_: MouseEvent| {
        let is_drag_end = was_dragged.cloned();
        was_dragged.set(false);
        if !is_drag_end {
            let at = *snap.peek();
            land.call(clicked_of(&click_points, at));
        }
    };
    let key_points = points.clone();
    let press_key = move |event: KeyboardEvent| {
        let key = event.key();
        let is_up = key == Key::ArrowUp;
        let is_down = key == Key::ArrowDown;
        let is_arrow = is_up || is_down;
        if !is_arrow {
            return;
        }
        event.prevent_default();
        let at = *snap.peek();
        land.call(neighbour_of(&key_points, at, is_up));
    };
    let is_pulled = pulled().is_some();
    let panel_class = cn(&[PANEL, settle_class_of(is_pulled)]);
    rsx! {
        div {
            class: panel_class,
            style: panel_style_of(&points, snap(), pulled()),
            onresize: move |event| measured.measure(event),
            button {
                id: "{grip_id}",
                r#type: "button",
                aria_label: grip_label_of(&points, snap()),
                class: GRIP,
                onpointerdown: start_pull,
                onpointermove: pull,
                onpointerup: move |_| release.call(()),
                onpointercancel: move |_| release.call(()),
                onclick: click_grip,
                onkeydown: press_key,
                span { class: GRIP_BAR }
            }
            div { class: BODY, style: body_style_of(&points, snap()), {children} }
        }
    }
}

#[component]
pub fn DrawerHeader(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[HEADER, &caller_classes]);
    rsx! {
        div { "data-slot": "drawer-header", class: classes, {children} }
    }
}

#[component]
pub fn DrawerBody(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CONTENT, &caller_classes]);
    rsx! {
        div { "data-slot": "drawer-body", class: classes, {children} }
    }
}

#[component]
pub fn DrawerFooter(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[FOOTER, &caller_classes]);
    rsx! {
        div { "data-slot": "drawer-footer", class: classes, {children} }
    }
}

#[component]
pub fn DrawerTitle(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TITLE, &caller_classes]);
    rsx! {
        DialogTitlePrimitive { class: classes, "data-slot": "drawer-title", {children} }
    }
}

#[component]
pub fn DrawerDescription(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[DESCRIPTION, &caller_classes]);
    rsx! {
        DialogDescriptionPrimitive { class: classes, "data-slot": "drawer-description", {children} }
    }
}
