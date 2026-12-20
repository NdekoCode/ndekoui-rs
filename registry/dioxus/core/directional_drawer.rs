use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::use_page_script;

/// The edge a drawer slides in from, and goes back to.
pub use crate::components::ui::sheet::SheetSide as DrawerSide;
use crate::components::ui::sheet::{Sheet, SheetContent};
pub use crate::components::ui::sheet::{
    SheetClose as DirectionalDrawerClose, SheetDescription as DirectionalDrawerDescription,
    SheetFooter as DirectionalDrawerFooter, SheetHeader as DirectionalDrawerHeader,
    SheetTitle as DirectionalDrawerTitle, SheetTrigger as DirectionalDrawerTrigger,
};

const DRAG_LOOK: &str = "data-[dragging=true]:cursor-grabbing data-[dragging=true]:select-none";

/// Where `DRAG_PANEL` takes the side of the drawer.
const SIDE_SLOT: &str = "__SIDE__";

/// Makes the panel around the grip follow the pointer. Dragged past a
/// third of its size, or flicked, toward its edge, it asks to close; let go
/// before that, it slides back.
const DRAG_PANEL: &str = r#"
const side = "__SIDE__";
// Pixels per millisecond.
const FLICK_VELOCITY = 0.11;
const DISMISS_FRACTION = 0.35;
// How far the pointer goes, in pixels, before a press becomes a drag.
const DRAG_THRESHOLD = 6;
// How far the panel gives when it is pulled the other way.
const WRONG_WAY_LIMIT = 28;
// The last stretch of the drag its speed is read from, in milliseconds.
const VELOCITY_WINDOW = 100;
const MAX_SAMPLES = 12;
const SNAP_BACK = { duration: 300, easing: "cubic-bezier(0.32, 0.72, 0, 1)" };
const CONTROLS =
  'button, a, input, select, textarea, label, [contenteditable="true"], [data-drawer-no-drag]';
const panel = element.parentElement;
const movesAcross = side === "left" || side === "right";
const goesBack = side === "top" || side === "left";
let dismissSign = 1;
if (goesBack) {
  dismissSign = -1;
}
const along = (x, y) => {
  if (movesAcross) {
    return x;
  }
  return y;
};
const dampened = (travel) => {
  if (travel >= 0) {
    return travel;
  }
  const left = Math.exp(travel / WRONG_WAY_LIMIT);
  return -(WRONG_WAY_LIMIT * (1 - left));
};
const translationOf = (shown) => {
  const offset = shown * dismissSign;
  const x = along(offset, 0);
  const y = along(0, offset);
  return `translate3d(${x}px, ${y}px, 0)`;
};
const velocityOf = (samples) => {
  const latest = samples.at(-1);
  if (!latest) {
    return 0;
  }
  const first = samples.find((sample) => latest.time - sample.time <= VELOCITY_WINDOW);
  const elapsed = latest.time - first.time;
  if (elapsed <= 0) {
    return 0;
  }
  return (latest.travel - first.travel) / elapsed;
};
const shouldDismiss = (session) => {
  const travel = session.samples.at(-1)?.travel ?? 0;
  const velocity = velocityOf(session.samples);
  const isFlick = velocity > FLICK_VELOCITY;
  const isPastThreshold = travel > session.panelSize * DISMISS_FRACTION;
  const isPullingBack = velocity < -FLICK_VELOCITY;
  const isFarEnough = isPastThreshold && !isPullingBack;
  return isFlick || isFarEnough;
};
let session = null;
let snap = null;
const press = (event) => {
  const canStart = session === null && event.button === 0;
  if (!canStart) {
    return;
  }
  const isElement = event.target instanceof Element;
  const isInside = isElement && panel.contains(event.target);
  if (!isInside) {
    return;
  }
  const control = event.target.closest(CONTROLS);
  if (control) {
    return;
  }
  snap?.cancel();
  snap = null;
  const bounds = panel.getBoundingClientRect();
  session = {
    pointerId: event.pointerId,
    startX: event.clientX,
    startY: event.clientY,
    panelSize: along(bounds.width, bounds.height),
    isActive: false,
    samples: [],
  };
};
const startDragging = (pointerId) => {
  session.isActive = true;
  panel.setPointerCapture(pointerId);
  window.getSelection()?.removeAllRanges();
  panel.setAttribute("data-dragging", "true");
};
const follow = (event) => {
  if (session?.pointerId !== event.pointerId) {
    return;
  }
  const distance = along(event.clientX - session.startX, event.clientY - session.startY);
  const travel = distance * dismissSign;
  const isShort = Math.abs(travel) < DRAG_THRESHOLD;
  const isStillAPress = !session.isActive && isShort;
  if (isStillAPress) {
    return;
  }
  if (!session.isActive) {
    startDragging(event.pointerId);
  }
  session.samples.push({ travel, time: event.timeStamp });
  if (session.samples.length > MAX_SAMPLES) {
    session.samples.shift();
  }
  panel.style.transform = translationOf(dampened(travel));
};
const snapBack = () => {
  const from = panel.style.transform;
  panel.style.removeProperty("transform");
  const query = window.matchMedia("(prefers-reduced-motion: reduce)");
  if (query.matches) {
    return;
  }
  snap = panel.animate([{ transform: from }, { transform: "none" }], SNAP_BACK);
};
const finish = (event, canDismiss) => {
  if (session?.pointerId !== event.pointerId) {
    return;
  }
  const finished = session;
  session = null;
  if (!finished.isActive) {
    return;
  }
  panel.setAttribute("data-dragging", "false");
  const dismisses = canDismiss && shouldDismiss(finished);
  if (dismisses) {
    dioxus.send(true);
    return;
  }
  snapBack();
};
panel.setAttribute("data-dragging", "false");
listen(window, "pointerdown", press);
listen(window, "pointermove", follow);
listen(window, "pointerup", (event) => finish(event, true));
listen(window, "pointercancel", (event) => finish(event, false));
"#;

fn moves_across(side: DrawerSide) -> bool {
    matches!(side, DrawerSide::Left | DrawerSide::Right)
}

fn touch_action_of(side: DrawerSide) -> &'static str {
    if moves_across(side) {
        return "touch-pan-y";
    }
    "touch-pan-x"
}

fn grip_of(side: DrawerSide) -> &'static str {
    match side {
        DrawerSide::Top => "bottom-2 left-1/2 h-1 w-10 -translate-x-1/2",
        DrawerSide::Right => "left-2 top-1/2 h-10 w-1 -translate-y-1/2",
        DrawerSide::Bottom => "top-2 left-1/2 h-1 w-10 -translate-x-1/2",
        DrawerSide::Left => "right-2 top-1/2 h-10 w-1 -translate-y-1/2",
    }
}

fn side_name_of(side: DrawerSide) -> &'static str {
    match side {
        DrawerSide::Top => "top",
        DrawerSide::Right => "right",
        DrawerSide::Bottom => "bottom",
        DrawerSide::Left => "left",
    }
}

#[derive(Clone, Copy)]
struct DrawerContext {
    own_open: Signal<bool>,
    on_open_change: CopyValue<Option<EventHandler<bool>>>,
}

impl DrawerContext {
    fn change_open(self, next: bool) {
        let mut own_open = self.own_open;
        own_open.set(next);
        let on_open_change = *self.on_open_change.peek();
        if let Some(on_open_change) = on_open_change {
            on_open_change.call(next);
        }
    }
}

/// A sheet the person can also drag back to its edge.
#[component]
pub fn DirectionalDrawer(
    /// Whether the drawer is open, for a drawer the caller controls.
    open: Option<bool>,
    /// Whether the drawer starts open.
    #[props(default)]
    default_open: bool,
    /// Called with whether the drawer is open when it opens or closes.
    on_open_change: Option<EventHandler<bool>>,
    children: Element,
) -> Element {
    let own_open = use_signal(|| default_open);
    let is_open = open.unwrap_or(own_open());
    let mut latest_change = use_hook(|| CopyValue::new(on_open_change));
    latest_change.set(on_open_change);
    let context = use_context_provider(|| DrawerContext {
        own_open,
        on_open_change: latest_change,
    });

    rsx! {
        Sheet { open: is_open, on_open_change: move |next| context.change_open(next), {children} }
    }
}

/// The panel. Dragged past a third of its size, or flicked, toward its
/// edge, it closes; let go before that, it slides back.
#[component]
pub fn DirectionalDrawerContent(
    /// The edge the drawer slides in from.
    #[props(default)]
    side: DrawerSide,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let caller_class = class.unwrap_or_default();
    let panel_class = cn(&[touch_action_of(side), DRAG_LOOK, &caller_class]);

    rsx! {
        SheetContent { side, class: panel_class,
            DragGrip { side }
            {children}
        }
    }
}

/// The grip along the panel's inner edge, which makes the panel around it
/// follow the pointer.
#[component]
fn DragGrip(side: DrawerSide) -> Element {
    let context = use_context::<DrawerContext>();
    let drag = DRAG_PANEL.replace(SIDE_SLOT, side_name_of(side));
    let page = use_page_script(&drag, move |_: bool| context.change_open(false));

    rsx! {
        span {
            aria_hidden: "true",
            class: cn(&["bg-foreground/15 absolute rounded-full", grip_of(side)]),
            "data-ndekoui-script": page.mark(),
            onmounted: move |event| page.on_mounted(event),
        }
    }
}
