use leptos::context::Provider;
use leptos::ev;
use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::{Array, Function, Object, Reflect};
use leptos::web_sys::{Element, HtmlElement, Node, PointerEvent};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

/// The edge a drawer slides in from, and goes back to.
pub use crate::components::ui::sheet::SheetSide as DrawerSide;
use crate::components::ui::sheet::{Sheet, SheetContent};
pub use crate::components::ui::sheet::{
    SheetClose as DirectionalDrawerClose, SheetDescription as DirectionalDrawerDescription,
    SheetFooter as DirectionalDrawerFooter, SheetHeader as DirectionalDrawerHeader,
    SheetTitle as DirectionalDrawerTitle, SheetTrigger as DirectionalDrawerTrigger,
};

/// The speed of a flick, in pixels per millisecond.
const FLICK_VELOCITY: f64 = 0.11;

/// The share of the panel a drag has to cover to close it.
const DISMISS_FRACTION: f64 = 0.35;

/// How far the pointer goes, in pixels, before a press becomes a drag.
const DRAG_THRESHOLD: f64 = 6.0;

/// How far the panel gives when it is pulled the other way.
const WRONG_WAY_LIMIT: f64 = 28.0;

/// The last stretch of the drag its speed is read from, in milliseconds.
const VELOCITY_WINDOW: f64 = 100.0;

const MAX_SAMPLES: usize = 12;

const SNAP_BACK_MS: f64 = 300.0;

const DRAWER_EASE: &str = "cubic-bezier(0.32, 0.72, 0, 1)";

const CONTROLS: &str =
    "button, a, input, select, textarea, label, [contenteditable=\"true\"], [data-drawer-no-drag]";

const DRAGGING: &str = "data-dragging";

const DRAG_LOOK: &str = "data-[dragging=true]:cursor-grabbing data-[dragging=true]:select-none";

fn moves_across(side: DrawerSide) -> bool {
    matches!(side, DrawerSide::Left | DrawerSide::Right)
}

/// The way out: toward larger offsets or smaller ones.
fn dismiss_sign_of(side: DrawerSide) -> f64 {
    match side {
        DrawerSide::Top | DrawerSide::Left => -1.0,
        DrawerSide::Right | DrawerSide::Bottom => 1.0,
    }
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

fn along(side: DrawerSide, x: f64, y: f64) -> f64 {
    if moves_across(side) {
        return x;
    }
    y
}

/// The drag so far, positive toward the way out.
fn travel_of(side: DrawerSide, delta_x: f64, delta_y: f64) -> f64 {
    let distance = along(side, delta_x, delta_y);
    distance * dismiss_sign_of(side)
}

/// The travel the panel shows: the wrong way, it resists more and more.
fn dampened_travel(travel: f64) -> f64 {
    if travel >= 0.0 {
        return travel;
    }
    let pull = -travel;
    let ratio = pull / WRONG_WAY_LIMIT;
    let left = (-ratio).exp();
    let reach = 1.0 - left;
    -(WRONG_WAY_LIMIT * reach)
}

fn translation_of(side: DrawerSide, shown: f64) -> String {
    let offset = shown * dismiss_sign_of(side);
    if moves_across(side) {
        return format!("translate3d({offset}px, 0, 0)");
    }
    format!("translate3d(0, {offset}px, 0)")
}

#[derive(Clone, Copy)]
struct DragSample {
    travel: f64,
    time: f64,
}

/// The speed at the end of the drag, in pixels per millisecond.
fn velocity_of(samples: &[DragSample]) -> f64 {
    let Some(latest) = samples.last() else {
        return 0.0;
    };
    let mut recent = samples.iter();
    let first = recent.find(|sample| latest.time - sample.time <= VELOCITY_WINDOW);
    let Some(first) = first else {
        return 0.0;
    };
    let elapsed = latest.time - first.time;
    if elapsed <= 0.0 {
        return 0.0;
    }
    let covered = latest.travel - first.travel;
    covered / elapsed
}

/// A drag in progress.
struct DragSession {
    pointer_id: i32,
    start_x: f64,
    start_y: f64,
    panel_size: f64,
    is_active: bool,
    samples: Vec<DragSample>,
}

/// Whether the drag went far enough, or fast enough, to close the panel.
fn should_dismiss(session: &DragSession) -> bool {
    let last = session.samples.last();
    let travel = last.map(|sample| sample.travel).unwrap_or_default();
    let velocity = velocity_of(&session.samples);
    let is_flick = velocity > FLICK_VELOCITY;
    let is_past_threshold = travel > session.panel_size * DISMISS_FRACTION;
    let is_pulling_back = velocity < -FLICK_VELOCITY;
    let is_far_enough = is_past_threshold && !is_pulling_back;
    is_flick || is_far_enough
}

#[derive(Clone, Copy)]
struct DrawerContext {
    own_open: RwSignal<bool>,
    on_open_change: Option<Callback<bool>>,
}

impl DrawerContext {
    fn change_open(self, next: bool) {
        self.own_open.set(next);
        if let Some(on_open_change) = self.on_open_change {
            on_open_change.run(next);
        }
    }
}

/// A sheet the person can also drag back to its edge.
#[component]
pub fn DirectionalDrawer(
    /// Whether the drawer is open, for a drawer the caller controls.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Whether the drawer starts open.
    #[prop(optional)]
    default_open: bool,
    /// Called with whether the drawer is open when it opens or closes.
    #[prop(into, optional)]
    on_open_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    let own_open = RwSignal::new(default_open);
    let is_open = Signal::derive(move || {
        let given = open.get();
        given.unwrap_or_else(|| own_open.get())
    });
    let context = DrawerContext {
        own_open,
        on_open_change,
    };

    view! {
        <Provider value=context>
            <Sheet open=is_open on_open_change=move |next| context.change_open(next)>
                {children()}
            </Sheet>
        </Provider>
    }
}

/// The panel. Dragged past a third of its size, or flicked, toward its
/// edge, it closes; let go before that, it slides back.
#[component]
pub fn DirectionalDrawerContent(
    /// The edge the drawer slides in from.
    #[prop(into, optional)]
    side: Signal<DrawerSide>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let children = StoredValue::new(children);

    move || {
        let side = side.get();
        let panel_class = Signal::derive(move || {
            let caller_class = class.get().unwrap_or_default();
            cn(&[touch_action_of(side), DRAG_LOOK, &caller_class])
        });
        view! {
            <SheetContent side=side class=panel_class>
                <DragGrip side=side />
                {children.with_value(|children| children())}
            </SheetContent>
        }
    }
}

/// The grip along the panel's inner edge, which makes the panel around it
/// follow the pointer.
#[component]
fn DragGrip(side: DrawerSide) -> impl IntoView {
    let context = expect_context::<DrawerContext>();
    let should_reduce_motion = use_prefers_reduced_motion();
    let grip = NodeRef::<Span>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(panel) = grip.get().and_then(|grip| grip.parent_element()) else {
            return;
        };
        let _ = panel.set_attribute(DRAGGING, "false");
        let panel: HtmlElement = panel.unchecked_into();
        let drag = PanelDrag {
            side,
            context,
            should_reduce_motion,
            panel: StoredValue::new_local(panel),
            session: StoredValue::new_local(None),
            snap: StoredValue::new_local(None),
        };
        let handles = [
            window_event_listener(ev::pointerdown, move |event| drag.press(&event)),
            window_event_listener(ev::pointermove, move |event| drag.follow(&event)),
            window_event_listener(ev::pointerup, move |event| drag.finish(&event, true)),
            window_event_listener(ev::pointercancel, move |event| drag.finish(&event, false)),
        ];
        on_cleanup(move || {
            for handle in handles {
                handle.remove();
            }
        });
    });

    view! {
        <span
            node_ref=grip
            aria-hidden="true"
            class=cn(&["bg-foreground/15 absolute rounded-full", grip_of(side)])
        ></span>
    }
}

/// The panel under the pointer.
#[derive(Clone, Copy)]
struct PanelDrag {
    side: DrawerSide,
    context: DrawerContext,
    should_reduce_motion: Signal<bool>,
    panel: StoredValue<HtmlElement, LocalStorage>,
    session: StoredValue<Option<DragSession>, LocalStorage>,
    /// The slide back that plays, if any.
    snap: StoredValue<Option<JsValue>, LocalStorage>,
}

impl PanelDrag {
    /// Whether the press starts on the panel, and on nothing that takes a
    /// press itself.
    fn can_start(self, event: &PointerEvent) -> bool {
        let is_dragged = self.session.with_value(Option::is_some);
        let is_main_button = event.button() == 0;
        if is_dragged || !is_main_button {
            return false;
        }
        let target = event.target();
        let element = target.and_then(|target| target.dyn_into::<Element>().ok());
        let Some(element) = element else {
            return false;
        };
        let node: &Node = &element;
        let is_inside = self.panel.with_value(|panel| panel.contains(Some(node)));
        let control = element.closest(CONTROLS).ok().flatten();
        is_inside && control.is_none()
    }

    fn press(self, event: &PointerEvent) {
        if !self.can_start(event) {
            return;
        }
        if let Some(snap) = self.snap.get_value() {
            call(&snap, "cancel", &Array::new());
        }
        self.snap.set_value(None);
        let bounds = self
            .panel
            .with_value(|panel| panel.get_bounding_client_rect());
        let panel_size = along(self.side, bounds.width(), bounds.height());
        self.session.set_value(Some(DragSession {
            pointer_id: event.pointer_id(),
            start_x: f64::from(event.client_x()),
            start_y: f64::from(event.client_y()),
            panel_size,
            is_active: false,
            samples: Vec::new(),
        }));
    }

    fn follow(self, event: &PointerEvent) {
        let side = self.side;
        let mut has_started = false;
        let shown = self.session.try_update_value(|session| {
            let session = session.as_mut()?;
            if event.pointer_id() != session.pointer_id {
                return None;
            }
            let delta_x = f64::from(event.client_x()) - session.start_x;
            let delta_y = f64::from(event.client_y()) - session.start_y;
            let travel = travel_of(side, delta_x, delta_y);
            let is_short = travel.abs() < DRAG_THRESHOLD;
            let is_still_a_press = !session.is_active && is_short;
            if is_still_a_press {
                return None;
            }
            has_started = !session.is_active;
            session.is_active = true;
            session.samples.push(DragSample {
                travel,
                time: event.time_stamp(),
            });
            if session.samples.len() > MAX_SAMPLES {
                session.samples.remove(0);
            }
            Some(dampened_travel(travel))
        });
        let Some(shown) = shown.flatten() else {
            return;
        };
        let transform = translation_of(side, shown);
        self.panel.with_value(|panel| {
            if has_started {
                start_dragging(panel, event.pointer_id());
            }
            let style = HtmlElement::style(panel);
            let _ = style.set_property("transform", &transform);
        });
    }

    fn finish(self, event: &PointerEvent, can_dismiss: bool) {
        let is_same = self.session.with_value(|session| {
            let session = session.as_ref();
            session.is_some_and(|session| session.pointer_id == event.pointer_id())
        });
        if !is_same {
            return;
        }
        let session = self.session.try_update_value(Option::take);
        let Some(session) = session.flatten() else {
            return;
        };
        if !session.is_active {
            return;
        }
        self.panel.with_value(|panel| {
            let _ = panel.set_attribute(DRAGGING, "false");
        });
        let dismisses = can_dismiss && should_dismiss(&session);
        if dismisses {
            self.context.change_open(false);
            return;
        }
        self.snap_back();
    }

    fn snap_back(self) {
        let panel = self.panel.get_value();
        let style = HtmlElement::style(&panel);
        let from = style.remove_property("transform").unwrap_or_default();
        if self.should_reduce_motion.get_untracked() {
            return;
        }
        let keyframes = Array::of2(&transform_frame(&from), &transform_frame("none"));
        let options = Object::new();
        set(&options, "duration", &JsValue::from_f64(SNAP_BACK_MS));
        set(&options, "easing", &JsValue::from_str(DRAWER_EASE));
        let arguments = Array::of2(&keyframes, &options);
        let animation = call(&panel, "animate", &arguments);
        self.snap.set_value(animation);
    }
}

/// The pointer now belongs to the panel, and selects no text.
fn start_dragging(panel: &HtmlElement, pointer_id: i32) {
    let _ = panel.set_pointer_capture(pointer_id);
    let selection = window().get_selection();
    if let Some(selection) = selection.ok().flatten() {
        let _ = selection.remove_all_ranges();
    }
    let _ = panel.set_attribute(DRAGGING, "true");
}

fn transform_frame(transform: &str) -> Object {
    let frame = Object::new();
    set(&frame, "transform", &JsValue::from_str(transform));
    frame
}

fn set(object: &Object, name: &str, value: &JsValue) {
    let key = JsValue::from_str(name);
    let _ = Reflect::set(object, &key, value);
}

/// Calls the method `name` of `object`, if the page has it.
fn call(object: &JsValue, name: &str, arguments: &Array) -> Option<JsValue> {
    let key = JsValue::from_str(name);
    let method = Reflect::get(object, &key).ok()?;
    let method: Function = method.dyn_into().ok()?;
    method.apply(object, arguments).ok()
}
