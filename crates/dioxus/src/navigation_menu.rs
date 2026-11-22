//! Base UI 1.9.0's Navigation Menu for Dioxus: a root that holds the open
//! item, a list of items, triggers that open their content on hover, on a
//! press or with the arrow into it, links, and one shared popup that moves
//! under the active trigger, takes its content into its viewport and
//! morphs its size from one content to the next.
//!
//! ```ignore
//! rsx! {
//!     NavigationMenuRoot { "aria-label": "Product",
//!         NavigationMenuList {
//!             NavigationMenuItem {
//!                 NavigationMenuTrigger { "Product" NavigationMenuIcon {} }
//!                 NavigationMenuContent {
//!                     NavigationMenuLink { href: "#boards", "Boards" }
//!                 }
//!             }
//!         }
//!         NavigationMenuPortal {
//!             NavigationMenuPositioner { side_offset: 8.0,
//!                 NavigationMenuPopup { NavigationMenuViewport {} }
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! A script does the page work, since Dioxus desktop and mobile run Rust
//! outside the webview: it moves each content into the viewport as it
//! enters the page, writes the popup's size in `--popup-width` and
//! `--popup-height` and the positioner's in `--positioner-width` and
//! `--positioner-height` so a CSS transition morphs the popup, and runs the
//! focus guards around the active trigger and the viewport. The contents
//! enter and leave with `data-starting-style` and `data-ending-style`, and
//! say in `data-activation-direction` which way the menu moved.
//!
//! Not ported: nested menus, `keepMounted`, and a content that changes
//! while it is shown keeps the popup's size until the next move.

use std::rc::Rc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::composite::{CompositeOptions, CompositeOrientation};
use ndekoui_core::dismiss::{OutsidePressEvents, PressMode};
use ndekoui_core::navigation_menu::{
    DEFAULT_CLOSE_DELAY, DEFAULT_DELAY, OWNER_VISUALLY_HIDDEN_STYLE, PATIENT_CLICK_THRESHOLD,
    PressState, TriggerCorner, activation_direction, list_stops_key, opens_on_key, press_opens,
    returns_focus,
};
use ndekoui_core::popup::{closed_attribute, open_attribute};
use ndekoui_core::transition_status::TransitionOptions;
use serde::{Deserialize, Serialize};

pub use ndekoui_core::Orientation;
pub use ndekoui_core::hover_intent::TriggerId;
pub use ndekoui_core::navigation_menu::ActivationDirection;
pub use ndekoui_core::popup::OpenChangeReason;
pub use ndekoui_core::position::{
    Align, AlignAvoidance, CollisionAvoidance, FallbackAxisSide, Side, SideAvoidance, Sides,
};

use crate::composite::{Composite, use_composite, use_composite_item};
use crate::dismiss::{DismissOptions, Dismissal, use_dismiss};
use crate::focus_trap::FocusGuard;
use crate::hover_intent::{Hover, HoverOptions, HoverSettings, OpenedWith, use_hover_intent};
use crate::id::use_id;
use crate::motion::{
    TransitionPresence, TransitionStatus, use_open_change_complete, use_transition_status_with,
};
use crate::portal::Portal;
use crate::position::{
    Anchor, AnchorPosition, DROPDOWN_COLLISION_AVOIDANCE, PositionerOptions, use_anchor,
    use_anchor_position,
};
use crate::time::wait_ms;

/// The script that does the page work of one menu.
const SCRIPT: &str = include_str!("navigation_menu.js");
const ROOT_SLOT: &str = "__ROOT__";
const POPUP_SLOT: &str = "__POPUP__";
const VIEWPORT_SLOT: &str = "__VIEWPORT__";
const POSITIONER_SLOT: &str = "__POSITIONER__";

const PRESENT: &str = "";
const PRESENTATION: &str = "presentation";
const TRUE: &str = "true";
const FALSE: &str = "false";
const PAGE: &str = "page";
const BUTTON: &str = "button";
const TOUCH: &str = "touch";
const NONE: &str = "none";
const POPUP_TAB_INDEX: &str = "-1";
const LIST_SCOPE: &str = "ul";
const ABSOLUTE: &str = "absolute";
const ZERO: &str = "0px";
const DEFAULT_COLLISION_PADDING: f64 = 5.0;
const DEFAULT_ARROW_PADDING: f64 = 5.0;
/// Milliseconds the positioner keeps its transitions off after the window
/// resizes, as Base UI's positioner.
const RESIZE_INSTANT_MS: u64 = 100;

/// The number of the next trigger, unique in the page.
static NEXT_TRIGGER: AtomicU32 = AtomicU32::new(1);
/// The number of the next menu, for its script's marks.
static NEXT_MENU: AtomicU64 = AtomicU64::new(1);

fn next_trigger_id() -> TriggerId {
    NEXT_TRIGGER.fetch_add(1, Ordering::Relaxed)
}

fn next_menu_number() -> u64 {
    NEXT_MENU.fetch_add(1, Ordering::Relaxed)
}

/// A trigger in the page, with the item it opens.
#[derive(Clone)]
struct TriggerRecord {
    id: TriggerId,
    value: String,
    anchor: Anchor,
    dom_id: String,
    element: Option<Rc<MountedData>>,
}

/// Hears the open item change, with the reason.
pub type ValueChange = Callback<(Option<String>, OpenChangeReason)>;

/// What a trigger's event is, for the move it makes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum OpenEvent {
    MouseEnter,
    Click,
    KeyDown,
}

/// What the script tells Rust.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum ScriptEvent {
    /// The focus left the menu.
    Close,
    /// The window resized.
    Resize,
}

/// What Rust tells the script.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum PageMessage {
    /// The popup leaves the page: the focus goes back to `trigger` when
    /// `returns`.
    Unmount {
        returns: bool,
        trigger: Option<String>,
    },
    /// The menu leaves the page.
    Stop,
}

/// The state every part of one navigation menu reads, as Base UI's
/// `NavigationMenuRootContext`.
#[derive(Clone, Copy, PartialEq)]
pub struct NavigationMenuStore {
    mark: u64,
    value: Signal<Option<String>>,
    internal_value: CopyValue<Option<String>>,
    value_prop: CopyValue<Option<Signal<Option<String>>>>,
    on_value_change: CopyValue<Option<ValueChange>>,
    open: Signal<bool>,
    /// The trigger the popup sits under, kept while it leaves.
    anchor_trigger: Signal<Option<TriggerId>>,
    activation_direction: Signal<Option<ActivationDirection>>,
    triggers: Signal<Vec<TriggerRecord>>,
    /// The trigger that was active last, for the direction of the next
    /// move and for the focus once the popup leaves.
    previous_trigger: CopyValue<Option<TriggerId>>,
    close_reason: CopyValue<Option<OpenChangeReason>>,
    /// What opened the active trigger's content, Base UI's `openEvent`.
    opened_with: CopyValue<Option<OpenedWith>>,
    /// A press keeps the content a hover opened, Base UI's `stickIfOpen`.
    sticks: CopyValue<bool>,
    stick_run: CopyValue<u64>,
    pointer_type: CopyValue<String>,
    hover: CopyValue<Option<Hover>>,
    script: CopyValue<Option<Eval>>,
    positioner_id: Signal<Option<String>>,
    popup_id: CopyValue<String>,
    viewport_id: CopyValue<String>,
    instant: Signal<bool>,
    resize_run: CopyValue<u64>,
    delay: CopyValue<u32>,
    close_delay: CopyValue<u32>,
    orientation: CopyValue<Orientation>,
}

impl NavigationMenuStore {
    /// The value of the open item, tracked.
    pub fn value(&self) -> Option<String> {
        self.value.read().clone()
    }

    /// Whether the menu is open, tracked.
    pub fn is_open(&self) -> bool {
        *self.open.read()
    }

    fn value_now(&self) -> Option<String> {
        let value = self.value.try_peek();
        value.ok().and_then(|value| value.clone())
    }

    fn is_open_now(&self) -> bool {
        let open = self.open.try_peek();
        open.is_ok_and(|open| *open)
    }

    /// Draws the value again from the root's `value` prop and the state.
    fn sync_value(&self) {
        let prop = self.value_prop.try_peek().ok().and_then(|prop| *prop);
        let internal = self
            .internal_value
            .try_peek()
            .ok()
            .and_then(|held| held.clone());
        let next = match prop {
            Some(prop) => prop.try_peek().ok().and_then(|held| held.clone()),
            None => internal,
        };
        let is_open = next.is_some();
        set_if_changed(self.value, next);
        set_if_changed(self.open, is_open);
    }

    /// Opens the item `next`, or closes the menu with `None`, for
    /// `reason`, as Base UI's root `setValue`: `on_value_change` hears a
    /// change first, then the state changes.
    pub fn set_value(&self, next: Option<String>, reason: OpenChangeReason) {
        let current = self.value_now();
        let is_closing = next.is_none();
        if is_closing {
            set_copy(self.close_reason, Some(reason));
        }
        let has_changed = next != current;
        let on_value_change = self.on_value_change.try_peek().ok().and_then(|held| *held);
        if has_changed && let Some(on_value_change) = on_value_change {
            on_value_change.call((next.clone(), reason));
        }
        if is_closing {
            set_if_changed(self.activation_direction, None);
            set_copy(self.opened_with, None);
            set_copy(self.pointer_type, String::new());
        }
        let is_opening = next.is_some();
        let active = next
            .as_deref()
            .and_then(|value| self.record_of_value(value));
        if let Some(active) = active {
            set_if_changed(self.anchor_trigger, Some(active.id));
        }
        set_copy(self.internal_value, next);
        self.sync_value();
        self.tell_hover(is_opening, reason);
    }

    /// Closes the menu, as Base UI's `actionsRef.close`.
    pub fn close(&self) {
        self.set_value(None, OpenChangeReason::ImperativeAction);
    }

    fn tell_hover(&self, is_open: bool, reason: OpenChangeReason) {
        let hover = self.hover.try_peek().ok().and_then(|held| *held);
        let Some(hover) = hover else {
            return;
        };
        if is_open {
            let with = opened_with_of(reason);
            hover.opened(with);
            return;
        }
        let by_hover = reason == OpenChangeReason::TriggerHover;
        hover.closed(by_hover);
    }

    /// Whether the item `item` is open, tracked.
    fn is_active(&self, item: &str) -> bool {
        let value = self.value.read();
        value.as_deref() == Some(item)
    }

    fn is_active_now(&self, item: &str) -> bool {
        let value = self.value_now();
        value.as_deref() == Some(item)
    }

    /// Base UI's `interactionsEnabled`: the menu listens once its
    /// positioner is in the page, or while it is closed.
    fn interactions_enabled(&self) -> bool {
        let has_positioner = self.positioner_id.try_peek().is_ok_and(|id| id.is_some());
        let is_closed = !self.is_open_now();
        has_positioner || is_closed
    }

    fn record_of_value(&self, value: &str) -> Option<TriggerRecord> {
        let triggers = self.triggers.try_peek().ok()?;
        let record = triggers.iter().find(|record| record.value == value);
        record.cloned()
    }

    fn record_of(&self, id: TriggerId) -> Option<TriggerRecord> {
        let triggers = self.triggers.try_peek().ok()?;
        let record = triggers.iter().find(|record| record.id == id);
        record.cloned()
    }

    /// The anchor of the trigger the popup sits under, tracked.
    fn anchor(&self) -> Option<Anchor> {
        let active = (*self.anchor_trigger.read())?;
        let triggers = self.triggers.read();
        let record = triggers.iter().find(|record| record.id == active);
        record.map(|record| record.anchor)
    }

    /// The ids of the triggers, tracked.
    fn trigger_dom_ids(&self) -> Vec<String> {
        let triggers = self.triggers.read();
        let ids = triggers.iter().map(|record| record.dom_id.clone());
        ids.collect()
    }

    /// Starts the window during which a press keeps what a hover opened.
    fn start_sticking(&self) {
        set_copy(self.sticks, true);
        let number = next_run(self.stick_run);
        let store = *self;
        spawn(async move {
            wait_ms(u64::from(PATIENT_CLICK_THRESHOLD)).await;
            let is_current = is_run(store.stick_run, number);
            if is_current {
                set_copy(store.sticks, false);
            }
        });
    }

    /// A trigger is in the page.
    fn register_trigger(&self, record: TriggerRecord) {
        let id = record.id;
        let anchor = record.anchor;
        let mut triggers = self.triggers;
        if let Ok(mut triggers) = triggers.try_write() {
            triggers.retain(|existing| existing.id != id);
            triggers.push(record);
        }
        let hover = self.hover.try_peek().ok().and_then(|held| *held);
        if let Some(hover) = hover {
            hover.add_trigger(id, anchor);
        }
    }

    /// A trigger mounted: its element measures the next moves.
    fn trigger_mounted(&self, id: TriggerId, element: Rc<MountedData>) {
        let mut triggers = self.triggers;
        let Ok(mut triggers) = triggers.try_write() else {
            return;
        };
        let record = triggers.iter_mut().find(|record| record.id == id);
        if let Some(record) = record {
            record.element = Some(element);
        }
    }

    fn unregister_trigger(&self, id: TriggerId) {
        let mut triggers = self.triggers;
        if let Ok(mut triggers) = triggers.try_write() {
            triggers.retain(|record| record.id != id);
        }
        let hover = self.hover.try_peek().ok().and_then(|held| *held);
        if let Some(hover) = hover {
            hover.remove_trigger(id);
        }
    }

    fn send(&self, message: &PageMessage) {
        let script = self.script.try_peek().ok().and_then(|held| *held);
        let Some(script) = script else {
            return;
        };
        let _ = script.send(message);
    }

    fn handle(&self, event: ScriptEvent) {
        match event {
            ScriptEvent::Close => self.set_value(None, OpenChangeReason::FocusOut),
            ScriptEvent::Resize => self.window_resized(),
        }
    }

    /// Sets the direction from the trigger that was active to `trigger`,
    /// from where both stand now.
    async fn measure_direction(&self, trigger: TriggerId) {
        let store = *self;
        let previous = store
            .previous_trigger
            .try_peek()
            .ok()
            .and_then(|held| *held);
        let previous = previous.and_then(|id| store.record_of(id));
        let current = store.record_of(trigger);
        let previous_element = previous.and_then(|record| record.element);
        let current_element = current.and_then(|record| record.element);
        let (Some(previous_element), Some(current_element)) = (previous_element, current_element)
        else {
            return;
        };
        let orientation = *store.orientation.read();
        let previous_rect = previous_element.get_client_rect().await;
        let current_rect = current_element.get_client_rect().await;
        let (Ok(previous_rect), Ok(current_rect)) = (previous_rect, current_rect) else {
            return;
        };
        let previous_corner = TriggerCorner {
            left: previous_rect.min_x(),
            top: previous_rect.min_y(),
        };
        let current_corner = TriggerCorner {
            left: current_rect.min_x(),
            top: current_rect.min_y(),
        };
        let direction = activation_direction(orientation, previous_corner, current_corner);
        if let Some(direction) = direction {
            set_if_changed(store.activation_direction, Some(direction));
        }
    }

    /// The window resized: the positioner moves at once for a moment.
    fn window_resized(&self) {
        let is_open = self.is_open_now();
        if !is_open {
            return;
        }
        set_if_changed(self.instant, true);
        let number = next_run(self.resize_run);
        let store = *self;
        spawn(async move {
            wait_ms(RESIZE_INSTANT_MS).await;
            let is_current = is_run(store.resize_run, number);
            if is_current {
                set_if_changed(store.instant, false);
            }
        });
    }
}

/// The item a part belongs to, as Base UI's `NavigationMenuItemContext`.
#[derive(Clone, PartialEq)]
struct ItemContext {
    value: String,
}

/// The composite the arrows move through: the list's, or a content's.
#[derive(Clone, Copy, PartialEq)]
struct MenuComposite(Composite);

/// The menu's store and the transition of its popup.
#[derive(Clone, Copy)]
struct MenuContext {
    store: NavigationMenuStore,
    transition: TransitionPresence,
}

impl MenuContext {
    fn is_mounted(&self) -> bool {
        self.transition.is_mounted()
    }

    fn is_starting(&self) -> bool {
        let status = self.transition.status();
        status == Some(TransitionStatus::Starting)
    }

    fn is_ending(&self) -> bool {
        let status = self.transition.status();
        status == Some(TransitionStatus::Ending)
    }
}

fn use_menu() -> MenuContext {
    let context = try_consume_context::<MenuContext>();
    context.expect("a navigation menu part is drawn inside NavigationMenuRoot")
}

fn use_item() -> ItemContext {
    let context = try_consume_context::<ItemContext>();
    context.expect("a navigation menu trigger or content is drawn inside NavigationMenuItem")
}

/// Groups the parts of a navigation menu, as Base UI's
/// `NavigationMenu.Root`. Renders a `<nav>` element; attributes such as
/// `aria-label` land on it.
#[component]
pub fn NavigationMenuRoot(
    /// The open item, for a menu the caller controls: `None` while closed.
    value: Option<Signal<Option<String>>>,
    /// The item open at first, for a menu it controls itself.
    #[props(into)]
    default_value: Option<String>,
    /// Runs when an item opens or the menu closes, with the reason.
    on_value_change: Option<ValueChange>,
    /// Milliseconds the pointer rests on a trigger before it opens.
    #[props(default = DEFAULT_DELAY)]
    delay: u32,
    /// Milliseconds from the pointer leaving to the menu closing.
    #[props(default = DEFAULT_CLOSE_DELAY)]
    close_delay: u32,
    /// Which way the list lies.
    #[props(default)]
    orientation: Orientation,
    /// The root's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes, extends = nav)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let popup_id = use_id();
    let viewport_id = use_id();
    let store = use_hook(move || {
        let starts_open = default_value.is_some();
        NavigationMenuStore {
            mark: next_menu_number(),
            value: Signal::new(default_value.clone()),
            internal_value: CopyValue::new(default_value.clone()),
            value_prop: CopyValue::new(None),
            on_value_change: CopyValue::new(None),
            open: Signal::new(starts_open),
            anchor_trigger: Signal::new(None),
            activation_direction: Signal::new(None),
            triggers: Signal::new(Vec::new()),
            previous_trigger: CopyValue::new(None),
            close_reason: CopyValue::new(None),
            opened_with: CopyValue::new(None),
            sticks: CopyValue::new(true),
            stick_run: CopyValue::new(0),
            pointer_type: CopyValue::new(String::new()),
            hover: CopyValue::new(None),
            script: CopyValue::new(None),
            positioner_id: Signal::new(None),
            popup_id: CopyValue::new(popup_id),
            viewport_id: CopyValue::new(viewport_id),
            instant: Signal::new(starts_open),
            resize_run: CopyValue::new(0),
            delay: CopyValue::new(delay),
            close_delay: CopyValue::new(close_delay),
            orientation: CopyValue::new(orientation),
        }
    });
    set_copy(store.value_prop, value);
    set_copy(store.on_value_change, on_value_change);
    store.sync_value();
    let is_open = store.is_open();
    let transition = use_transition_status_with(is_open, TransitionOptions::default());
    let context = MenuContext { store, transition };
    follow_menu(context);
    use_context_provider(|| context);
    let mut is_mounted = use_signal(|| false);
    let mark = is_mounted().then(|| store.mark.to_string());
    let mounted = move |_event: MountedEvent| {
        is_mounted.set(true);
        start_script(store);
    };
    use_drop(move || {
        store.send(&PageMessage::Stop);
        set_copy(store.script, None);
    });
    let open = is_open.then_some(PRESENT);
    rsx! {
        nav {
            "data-ndekoui-navigation-menu": mark,
            onmounted: mounted,
            class,
            "data-open": open,
            ..attributes,
            {children}
        }
    }
}

/// Starts the menu's page script, once.
fn start_script(store: NavigationMenuStore) {
    let has_script = store.script.try_peek().is_ok_and(|held| held.is_some());
    if has_script {
        return;
    }
    let mark = store.mark.to_string();
    let popup_id = store.popup_id.cloned();
    let viewport_id = store.viewport_id.cloned();
    let positioner_id = positioner_dom_id(store.mark);
    let source = SCRIPT
        .replace(ROOT_SLOT, &mark)
        .replace(POPUP_SLOT, &popup_id)
        .replace(VIEWPORT_SLOT, &viewport_id)
        .replace(POSITIONER_SLOT, &positioner_id);
    let script = document::eval(&source);
    set_copy(store.script, Some(script));
    spawn(listen(store, script));
}

/// Hands the store each event of its page script, for as long as the menu
/// lives.
async fn listen(store: NavigationMenuStore, mut script: Eval) {
    loop {
        let received = script.recv::<ScriptEvent>().await;
        let event = match received {
            Ok(event) => event,
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        };
        store.handle(event);
    }
}

/// The id of the positioner of menu `mark`, which the dismissal and the
/// script find it by.
fn positioner_dom_id(mark: u64) -> String {
    format!("ndekoui-navigation-positioner-{mark}")
}

/// The hover, the dismissal and the unmount of one menu.
fn follow_menu(context: MenuContext) {
    let store = context.store;
    let is_open = store.is_open();
    let has_positioner = store.positioner_id.read().is_some();
    let enabled = has_positioner || !is_open;
    let is_placed = context.is_mounted() && has_positioner;
    let rest_ms = match is_placed {
        true => 0,
        false => *store.delay.read(),
    };
    let close_delay = *store.close_delay.read();
    let settings = HoverSettings {
        close_delay,
        rest_ms,
        safe_polygon: true,
        block_pointer_events: true,
        popup_close_delay: close_delay,
        ..HoverSettings::default()
    };
    let is_closing = use_callback(move |()| context.is_ending());
    let hover_open = use_callback(move |trigger: TriggerId| {
        let is_touch = *store.pointer_type.read() == TOUCH;
        if is_touch {
            return;
        }
        let enabled = store.interactions_enabled();
        if !enabled {
            return;
        }
        let record = store.record_of(trigger);
        let Some(record) = record else {
            return;
        };
        let is_open = store.is_open_now();
        if is_open {
            spawn(async move {
                store.measure_direction(trigger).await;
                store.set_value(Some(record.value), OpenChangeReason::TriggerHover);
            });
            return;
        }
        store.start_sticking();
        set_copy(store.opened_with, Some(OpenedWith::Hover));
        store.set_value(Some(record.value), OpenChangeReason::TriggerHover);
    });
    let hover_close = use_callback(move |()| {
        let is_touch = *store.pointer_type.read() == TOUCH;
        if is_touch {
            return;
        }
        let enabled = store.interactions_enabled();
        if !enabled {
            return;
        }
        store.set_value(None, OpenChangeReason::TriggerHover);
    });
    let hover = use_hover_intent(HoverOptions {
        enabled,
        settings,
        is_closing: Some(is_closing),
        scope: Some(LIST_SCOPE),
        ..HoverOptions::new(store.open, store.anchor_trigger, hover_open, hover_close)
    });
    use_hook(move || set_copy(store.hover, Some(hover)));
    let on_dismiss = use_callback(move |dismissal: Dismissal| {
        store.set_value(None, dismissal.reason);
    });
    let popup_id = store.positioner_id.read().clone();
    let trigger_ids = store.trigger_dom_ids();
    let events = OutsidePressEvents {
        mouse: PressMode::Intentional,
        touch: PressMode::Intentional,
    };
    let dismiss_open = is_open && has_positioner;
    use_dismiss(DismissOptions {
        open: dismiss_open,
        popup_id,
        trigger_ids,
        outside_press_events: events,
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    let is_closed = !is_open;
    use_open_change_complete(context.transition, is_open, is_closed, move || {
        let is_open = store.is_open_now();
        if is_open {
            return;
        }
        unmount_menu(context);
    });
    // The trigger that was active last, once the popup is there.
    let anchor_trigger = *store.anchor_trigger.read();
    use_effect(use_reactive((&anchor_trigger,), move |(anchor_trigger,)| {
        if anchor_trigger.is_some() {
            set_copy(store.previous_trigger, anchor_trigger);
        }
    }));
    use_effect(use_reactive((&is_open,), move |(is_open,)| {
        if is_open {
            return;
        }
        set_copy(store.sticks, true);
        let _ = next_run(store.stick_run);
        set_copy(store.pointer_type, String::new());
    }));
    // A menu open from the start draws its first frame without moving.
    use_hook(move || {
        let starts_instant = store.instant.try_peek().is_ok_and(|held| *held);
        if !starts_instant {
            return;
        }
        spawn(async move {
            wait_ms(0).await;
            let resizing = store.resize_run.try_peek().is_ok_and(|held| *held > 0);
            if !resizing {
                set_if_changed(store.instant, false);
            }
        });
    });
}

/// The popup left the page: the focus goes back to the trigger unless the
/// user moved it away, and the menu forgets its move.
fn unmount_menu(context: MenuContext) {
    let store = context.store;
    let reason = store.close_reason.try_peek().ok().and_then(|held| *held);
    let returns = returns_focus(reason);
    let previous = store
        .previous_trigger
        .try_peek()
        .ok()
        .and_then(|held| *held);
    let record = previous.and_then(|id| store.record_of(id));
    let trigger = record.map(|record| record.dom_id);
    store.send(&PageMessage::Unmount { returns, trigger });
    set_if_changed(store.activation_direction, None);
    set_copy(store.close_reason, None);
    context.transition.set_mounted(false);
    set_if_changed(store.anchor_trigger, None);
}

/// A list of navigation menu items, as Base UI's `NavigationMenu.List`.
/// Renders a `<ul>` element; the arrows along it move between its items.
#[component]
pub fn NavigationMenuList(
    /// The list's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes, extends = ul)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_menu();
    let store = context.store;
    let orientation = *store.orientation.read();
    let composite_orientation = composite_orientation_of(orientation);
    let composite = use_composite(CompositeOptions {
        orientation: composite_orientation,
        loops: false,
        ..CompositeOptions::default()
    });
    use_context_provider(|| MenuComposite(composite));
    let open = store.is_open().then_some(PRESENT);
    let on_key_down = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let stops = list_stops_key(orientation, &key);
        composite.key_down(event.clone());
        if stops {
            event.stop_propagation();
        }
    };
    rsx! {
        ul { class, "data-open": open, onkeydown: on_key_down, ..attributes, {children} }
    }
}

/// An item of the menu, as Base UI's `NavigationMenu.Item`. Renders a
/// `<li>` element.
#[component]
pub fn NavigationMenuItem(
    /// The item's value, which `value` and `on_value_change` name. A
    /// generated one by default.
    #[props(into)]
    value: Option<String>,
    /// The item's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes, extends = li)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let fallback = use_id();
    let item_value = value.unwrap_or(fallback);
    use_context_provider(|| ItemContext { value: item_value });
    rsx! {
        li { class, ..attributes, {children} }
    }
}

/// A button that opens its item's content on hover, on a press, or with
/// the arrow that points into it, as Base UI's `NavigationMenu.Trigger`.
#[component]
pub fn NavigationMenuTrigger(
    /// The button's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the trigger ignores the user, while it stays focusable.
    #[props(default)]
    disabled: bool,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_menu();
    let store = context.store;
    let item = use_item();
    let item_value = use_hook(|| CopyValue::new(item.value.clone()));
    set_copy(item_value, item.value.clone());
    let id = use_hook(next_trigger_id);
    let dom_id = use_id();
    let anchor = use_anchor();
    let composite = try_consume_context::<MenuComposite>();
    let composite = composite.map(|MenuComposite(composite)| composite);
    let composite_item = use_composite_item(composite, disabled, false);
    let mut is_mounted = use_signal(|| false);
    // The element mounts before the effect below registers the trigger.
    let element = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let record_value = item.value.clone();
    let record_dom_id = dom_id.clone();
    let mut registered = use_hook(|| CopyValue::new(false));
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let is_registered = *registered.peek();
        if is_registered {
            return;
        }
        registered.set(true);
        let record = TriggerRecord {
            id,
            value: record_value.clone(),
            anchor,
            dom_id: record_dom_id.clone(),
            element: element.cloned(),
        };
        store.register_trigger(record);
    });
    use_drop(move || store.unregister_trigger(id));
    let is_active = store.is_active(&item.value);
    let has_popup = context.is_mounted();
    let shows_popup = is_active && has_popup;
    let controls = shows_popup.then(|| store.popup_id.cloned());
    let popup_open = is_active.then_some(PRESENT);
    let disabled_attribute = disabled.then_some(PRESENT);
    let aria_disabled = bool_text(disabled);
    let expanded = bool_text(is_active);
    let element_id = is_mounted().then(|| dom_id.clone());
    let actions = TriggerActions {
        store,
        context,
        id,
        item_value,
        disabled,
    };
    let mounted = move |event: MountedEvent| {
        is_mounted.set(true);
        anchor.on_mounted(event.clone());
        if let Some(composite_item) = composite_item {
            composite_item.on_mounted(event.clone());
        }
        let mounted_element = event.data();
        set_copy(element, Some(mounted_element.clone()));
        store.trigger_mounted(id, mounted_element);
    };
    let on_focus = move |_event: FocusEvent| {
        if let Some(composite_item) = composite_item {
            composite_item.take_tab_stop();
        }
    };
    let on_pointer_type = move |event: PointerEvent| {
        let pointer_type = event.pointer_type();
        set_copy(store.pointer_type, pointer_type);
    };
    let composite_mark = composite_item.and_then(|composite_item| composite_item.mark());
    let viewport_id = store.viewport_id.cloned();
    rsx! {
        button {
            id: element_id,
            r#type: BUTTON,
            "aria-disabled": aria_disabled,
            tabindex: 0,
            "aria-expanded": expanded,
            "aria-controls": controls,
            "data-base-ui-navigation-menu-trigger": PRESENT,
            "data-popup-open": popup_open,
            "data-pressed": popup_open,
            "data-disabled": disabled_attribute,
            "data-ndekoui-anchor": anchor.mark(),
            "data-ndekoui-composite": composite_mark,
            class,
            onmounted: mounted,
            onclick: move |_event| actions.click(),
            onkeydown: move |event| actions.key_down(event),
            onmouseenter: move |_event| actions.mouse_enter(),
            onpointerenter: on_pointer_type,
            onpointerdown: on_pointer_type,
            onfocus: on_focus,
            ..attributes,
            {children}
        }
        if is_active {
            FocusGuard {}
            span { "aria-owns": viewport_id, style: OWNER_VISUALLY_HIDDEN_STYLE }
            FocusGuard {}
        }
    }
}

/// What a trigger does with the user's events.
#[derive(Clone, Copy)]
struct TriggerActions {
    store: NavigationMenuStore,
    context: MenuContext,
    id: TriggerId,
    item_value: CopyValue<String>,
    disabled: bool,
}

impl TriggerActions {
    fn item(&self) -> String {
        self.item_value.cloned()
    }

    /// A press opens the content, moves the menu here, or closes it, as
    /// Base UI's `useClick` with the trigger's `handleOpenEvent` first. The
    /// direction of the move is measured first, so the contents slide from
    /// it as they swap.
    fn click(&self) {
        let store = self.store;
        let item = self.item();
        let is_open = store.is_open_now();
        let is_active = store.is_active_now(&item);
        let opened_with = store.opened_with.try_peek().ok().and_then(|held| *held);
        let sticks = store.sticks.try_peek().is_ok_and(|held| *held);
        let enabled = store.interactions_enabled();
        let state = PressState {
            is_open,
            is_active,
            opened_with,
            sticks,
        };
        let actions = *self;
        spawn(async move {
            actions.open_event(OpenEvent::Click).await;
            if actions.disabled || !enabled {
                return;
            }
            let opens = press_opens(state);
            if !opens {
                store.set_value(None, OpenChangeReason::TriggerPress);
                return;
            }
            set_copy(store.opened_with, Some(OpenedWith::Press));
            store.set_value(Some(item), OpenChangeReason::TriggerPress);
        });
    }

    /// The arrow into the content opens it, as Base UI's trigger reads it.
    fn key_down(&self, event: KeyboardEvent) {
        if self.disabled {
            return;
        }
        let key = event.key().to_string();
        let orientation = *self.store.orientation.read();
        let opens = opens_on_key(orientation, &key, false);
        if !opens {
            return;
        }
        event.prevent_default();
        event.stop_propagation();
        let actions = *self;
        spawn(async move {
            actions.measure_direction().await;
            let item = actions.item();
            actions
                .store
                .set_value(Some(item), OpenChangeReason::ListNavigation);
            actions.open_event(OpenEvent::KeyDown).await;
        });
    }

    /// The pointer entered the trigger.
    fn mouse_enter(&self) {
        let actions = *self;
        spawn(async move {
            actions.open_event(OpenEvent::MouseEnter).await;
        });
    }

    /// Base UI's `handleActivation`: the direction of the move, and the
    /// move itself once the menu is open.
    async fn open_event(&self, kind: OpenEvent) {
        if self.disabled {
            return;
        }
        let store = self.store;
        self.measure_direction().await;
        let is_open = store.is_open_now();
        let is_click = kind == OpenEvent::Click;
        if !is_click && is_open {
            set_copy(store.opened_with, None);
        }
        let is_touch = *store.pointer_type.read() == TOUCH;
        if is_touch && !is_click {
            return;
        }
        let is_key = kind == OpenEvent::KeyDown;
        if !is_open || is_key {
            return;
        }
        let reason = match kind {
            OpenEvent::MouseEnter => OpenChangeReason::TriggerHover,
            _ => OpenChangeReason::TriggerPress,
        };
        let item = self.item();
        store.set_value(Some(item), reason);
    }

    /// Sets the direction from the trigger that was active to this one.
    async fn measure_direction(&self) {
        let is_mounted = self.context.transition.is_mounted();
        if !is_mounted {
            return;
        }
        self.store.measure_direction(self.id).await;
    }
}

/// The arrow at the end of a trigger, which turns as its content opens, as
/// Base UI's `NavigationMenu.Icon`. Renders a `<span>` element.
#[component]
pub fn NavigationMenuIcon(
    /// The icon's classes.
    #[props(into)]
    class: Option<String>,
    /// What the icon draws, Base UI's `▼` by default.
    children: Option<Element>,
) -> Element {
    let context = use_menu();
    let item = use_item();
    let is_active = context.store.is_active(&item.value);
    let popup_open = is_active.then_some(PRESENT);
    let drawn = children.unwrap_or_else(|| rsx! { "▼" });
    rsx! {
        span { "aria-hidden": TRUE, class, "data-popup-open": popup_open, {drawn} }
    }
}

/// The content of an item, which moves into the popup's viewport while its
/// item is open, as Base UI's `NavigationMenu.Content`. Renders a `<div>`
/// element there.
#[component]
pub fn NavigationMenuContent(
    /// The content's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_menu();
    let store = context.store;
    let item = use_item();
    let popup_mounted = context.is_mounted();
    let is_active = store.is_active(&item.value);
    let open = popup_mounted && is_active;
    let mut latest_open = use_hook(|| CopyValue::new(open));
    latest_open.set(open);
    let transition = use_transition_status_with(open, TransitionOptions::default());
    use_open_change_complete(transition, open, !open, move || {
        let is_open = latest_open.try_peek().is_ok_and(|held| *held);
        if !is_open {
            transition.set_mounted(false);
        }
    });
    // Effects run once the page has the render, and never on the server.
    use_effect(use_reactive((&popup_mounted,), move |(popup_mounted,)| {
        if !popup_mounted {
            transition.set_mounted(false);
        }
    }));
    let composite = use_composite(CompositeOptions {
        orientation: CompositeOrientation::Both,
        loops: true,
        ..CompositeOptions::default()
    });
    use_context_provider(|| MenuComposite(composite));
    let mut focus_inside = use_signal(|| false);
    let is_mounted = transition.is_mounted();
    if !is_mounted {
        return rsx! {};
    }
    let is_inactive = !open;
    let position = is_inactive.then_some(ABSOLUTE);
    let top = is_inactive.then_some(ZERO);
    let left = is_inactive.then_some(ZERO);
    let has_focus = focus_inside();
    let blocks = is_inactive && !has_focus;
    let inert = blocks.then_some(PRESENT);
    let is_menu_open = store.is_open();
    let direction = *store.activation_direction.read();
    let direction = direction.filter(|_| is_menu_open);
    let direction = direction.map(ActivationDirection::as_str);
    let anchor = String::new();
    rsx! {
        {anchor.clone()}
        div {
            "data-ndekoui-navigation-content": store.mark.to_string(),
            "data-ndekoui-transition": transition.mark(),
            onmounted: move |_| transition.on_mounted(),
            class,
            position,
            top,
            left,
            "inert": inert,
            "data-open": open_attribute(open),
            "data-closed": closed_attribute(open),
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            "data-activation-direction": direction,
            onkeydown: move |event| composite.key_down(event),
            onfocusin: move |_| focus_inside.set(true),
            onfocusout: move |_| focus_inside.set(false),
            ..attributes,
            {children}
        }
        {anchor}
    }
}

/// A link in the menu, as Base UI's `NavigationMenu.Link`. Renders an
/// `<a>` element; attributes such as `href` land on it.
#[component]
pub fn NavigationMenuLink(
    /// Whether the link leads to the current page.
    #[props(default)]
    active: bool,
    /// Whether a press on the link closes the menu.
    #[props(default)]
    close_on_click: bool,
    /// The link's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes, extends = a)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_menu();
    let store = context.store;
    let composite = try_consume_context::<MenuComposite>();
    let composite = composite.map(|MenuComposite(composite)| composite);
    let item = use_composite_item(composite, false, false);
    let current = active.then_some(PAGE);
    let active_attribute = active.then_some(PRESENT);
    let mark = item.and_then(|item| item.mark());
    let on_click = move |_event: MouseEvent| {
        if close_on_click {
            store.set_value(None, OpenChangeReason::LinkPress);
        }
    };
    let mounted = move |event: MountedEvent| {
        if let Some(item) = item {
            item.on_mounted(event);
        }
    };
    let on_focus = move |_event: FocusEvent| {
        if let Some(item) = item {
            item.take_tab_stop();
        }
    };
    rsx! {
        a {
            class,
            "aria-current": current,
            "data-active": active_attribute,
            "data-ndekoui-composite": mark,
            onmounted: mounted,
            onclick: on_click,
            onfocus: on_focus,
            ..attributes,
            {children}
        }
    }
}

/// Draws its children in a portal while the popup is in the page, as Base
/// UI's `NavigationMenu.Portal`.
#[component]
pub fn NavigationMenuPortal(children: Element) -> Element {
    let context = use_menu();
    let is_mounted = context.is_mounted();
    rsx! {
        if is_mounted {
            Portal { {children} }
        }
    }
}

/// The placement the popup reads.
#[derive(Clone, Copy, PartialEq)]
struct PositionerContext {
    anchored: AnchorPosition,
}

fn use_positioner() -> PositionerContext {
    let context = try_consume_context::<PositionerContext>();
    context.expect("a navigation menu popup is drawn inside NavigationMenuPositioner")
}

/// Places the popup under the active trigger, as Base UI's
/// `NavigationMenu.Positioner`. Its size follows the content shown.
#[component]
pub fn NavigationMenuPositioner(
    /// The side of the trigger the popup takes.
    #[props(default = Side::Bottom)]
    side: Side,
    /// Pixels between the trigger and the popup.
    #[props(default)]
    side_offset: f64,
    /// How the popup lines up with the trigger along that side.
    #[props(default = Align::Center)]
    align: Align,
    /// Pixels the popup moves along that side.
    #[props(default)]
    align_offset: f64,
    /// Pixels the popup keeps from each edge of the page.
    #[props(default = Sides::all(DEFAULT_COLLISION_PADDING))]
    collision_padding: Sides,
    /// What the popup does when it would leave the page, the dropdown
    /// avoidance by default.
    collision_avoidance: Option<CollisionAvoidance>,
    /// More declarations for the positioner's `style`, such as the
    /// variables its transitions read.
    #[props(into)]
    style: Option<String>,
    /// The positioner's classes.
    #[props(into)]
    class: Option<String>,
    children: Element,
) -> Element {
    let context = use_menu();
    let store = context.store;
    let avoidance = collision_avoidance.unwrap_or(DROPDOWN_COLLISION_AVOIDANCE);
    let options = PositionerOptions {
        side,
        side_offset,
        align,
        align_offset,
        collision_padding,
        collision_avoidance: avoidance,
        arrow_padding: DEFAULT_ARROW_PADDING,
        adaptive_origin: true,
        ..PositionerOptions::default()
    };
    let anchor = store.anchor();
    let anchored = use_anchor_position(options, anchor);
    use_context_provider(|| PositionerContext { anchored });
    let dom_id = positioner_dom_id(store.mark);
    let mounted_id = dom_id.clone();
    let mounted = move |event: MountedEvent| {
        anchored.on_positioner_mounted(event);
        set_if_changed(store.positioner_id, Some(mounted_id.clone()));
        let hover = store.hover.try_peek().ok().and_then(|held| *held);
        if let Some(hover) = hover {
            hover.set_popup(Some(&anchored));
        }
    };
    use_drop(move || {
        set_if_changed(store.positioner_id, None);
        let hover = store.hover.try_peek().ok().and_then(|held| *held);
        if let Some(hover) = hover {
            hover.set_popup(None);
        }
    });
    let is_open = store.is_open();
    let pointer_events = (!is_open).then_some(NONE);
    let is_starting = context.is_starting();
    let no_transition = is_starting.then_some(NONE);
    let anchor_hidden = anchored.anchor_hidden().then_some(PRESENT);
    let instant = store.instant.read().then_some(PRESENT);
    let mut placed_style = anchored.positioner_style();
    if let Some(style) = style {
        placed_style.push(' ');
        placed_style.push_str(&style);
    }
    rsx! {
        div {
            id: dom_id,
            "data-ndekoui-positioner": anchored.positioner_mark(),
            onmounted: mounted,
            role: PRESENTATION,
            class,
            style: placed_style,
            opacity: anchored.positioner_opacity(),
            pointer_events,
            transition: no_transition,
            "data-open": open_attribute(is_open),
            "data-closed": closed_attribute(is_open),
            "data-side": anchored.side().as_str(),
            "data-align": anchored.align().as_str(),
            "data-anchor-hidden": anchor_hidden,
            "data-instant": instant,
            {children}
        }
    }
}

/// The popup that holds the viewport, as Base UI's `NavigationMenu.Popup`.
/// Renders a `<nav>` element.
#[component]
pub fn NavigationMenuPopup(
    /// The popup's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes, extends = nav)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_menu();
    let store = context.store;
    let anchored = use_positioner().anchored;
    let transition = context.transition;
    let is_open = store.is_open();
    let is_starting = context.is_starting();
    let no_transition = is_starting.then_some(NONE);
    let anchor_hidden = anchored.anchor_hidden().then_some(PRESENT);
    let origin = origin_side(anchored.side());
    rsx! {
        nav {
            id: store.popup_id.cloned(),
            tabindex: POPUP_TAB_INDEX,
            "data-ndekoui-transition": transition.mark(),
            onmounted: move |_| transition.on_mounted(),
            class,
            position: origin.position,
            top: origin.top,
            bottom: origin.bottom,
            left: origin.left,
            right: origin.right,
            transition: no_transition,
            "data-open": open_attribute(is_open),
            "data-closed": closed_attribute(is_open),
            "data-side": anchored.side().as_str(),
            "data-align": anchored.align().as_str(),
            "data-anchor-hidden": anchor_hidden,
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            ..attributes,
            {children}
        }
    }
}

/// The inline place of a popup held on the side it grows away from, so its
/// size transitions from the anchor: `side=top` and the left sides.
#[derive(Default)]
struct OriginSide {
    position: Option<&'static str>,
    top: Option<&'static str>,
    bottom: Option<&'static str>,
    left: Option<&'static str>,
    right: Option<&'static str>,
}

fn origin_side(side: Side) -> OriginSide {
    let is_top = side == Side::Top;
    let is_left = side == Side::Left;
    let is_inline_start = side == Side::InlineStart;
    let is_physical_left = is_left || is_inline_start;
    let is_origin_side = is_top || is_physical_left;
    if !is_origin_side {
        return OriginSide::default();
    }
    let (top, bottom) = match is_top {
        true => (None, Some("0")),
        false => (Some("0"), None),
    };
    let (left, right) = match is_physical_left {
        true => (None, Some("0")),
        false => (Some("0"), None),
    };
    OriginSide {
        position: Some(ABSOLUTE),
        top,
        bottom,
        left,
        right,
    }
}

/// The clipping viewport the active content moves into, as Base UI's
/// `NavigationMenu.Viewport`. Renders a `<div>` element between two focus
/// guards.
#[component]
pub fn NavigationMenuViewport(
    /// The viewport's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let context = use_menu();
    let id = context.store.viewport_id.cloned();
    rsx! {
        FocusGuard {}
        div { id, class, ..attributes }
        FocusGuard {}
    }
}

fn composite_orientation_of(orientation: Orientation) -> CompositeOrientation {
    match orientation {
        Orientation::Horizontal => CompositeOrientation::Horizontal,
        Orientation::Vertical => CompositeOrientation::Vertical,
    }
}

fn opened_with_of(reason: OpenChangeReason) -> OpenedWith {
    match reason {
        OpenChangeReason::TriggerHover => OpenedWith::Hover,
        OpenChangeReason::TriggerPress => OpenedWith::Press,
        _ => OpenedWith::Other,
    }
}

fn bool_text(value: bool) -> &'static str {
    match value {
        true => TRUE,
        false => FALSE,
    }
}

/// Writes `value` into `signal` only when it differs, so readers do not
/// draw again for nothing.
fn set_if_changed<T: PartialEq + 'static>(mut signal: Signal<T>, value: T) {
    let is_same = signal.try_peek().is_ok_and(|current| *current == value);
    if is_same {
        return;
    }
    if let Ok(mut held) = signal.try_write() {
        *held = value;
    }
}

/// Writes `value` into a value nothing draws from.
fn set_copy<T: 'static>(mut held: CopyValue<T>, value: T) {
    if let Ok(mut current) = held.try_write() {
        *current = value;
    }
}

/// Starts a new wait and returns its number.
fn next_run(run: CopyValue<u64>) -> u64 {
    let current = run.try_peek().map(|held| *held).unwrap_or(0);
    let number = current + 1;
    set_copy(run, number);
    number
}

/// Whether wait `number` is still the current one.
fn is_run(run: CopyValue<u64>, number: u64) -> bool {
    run.try_peek().is_ok_and(|held| *held == number)
}
