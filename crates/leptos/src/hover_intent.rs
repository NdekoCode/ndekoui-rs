use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use js_sys::Reflect;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::dismiss::PointerKind;
use ndekoui_core::hover_intent::{
    BlockScope, HAS_POPUP_SELECTOR, HoverAction, HoverIntent, HoverTimer, INTERACTIVE_SELECTOR,
    PolygonMove, PopupState, ROOT_OWNER_SELECTOR, TRIGGER_DISABLED_ATTRIBUTE, TriggerLeave,
};
pub use ndekoui_core::hover_intent::{HoverSettings, OpenedWith, TriggerId};
use ndekoui_core::position::{PhysicalSide, Rect, Side};
use web_sys::{Element, Event, EventTarget, HtmlElement, MouseEvent, Node};

use crate::listener::{BUBBLE, CAPTURE, Listener};

const POINTER_EVENTS: &str = "pointer-events";
const NONE: &str = "none";
const AUTO: &str = "auto";
const POINTER_TYPE: &str = "pointerType";
const CLIENT_X: &str = "clientX";
const CLIENT_Y: &str = "clientY";
const MOVEMENT_X: &str = "movementX";
const MOVEMENT_Y: &str = "movementY";
const DATA_SIDE: &str = "data-side";
const DIRECTION: &str = "direction";
const RTL: &str = "rtl";

#[derive(Clone, Copy)]
pub struct HoverOptions {
    pub enabled: Signal<bool>,
    pub settings: Signal<HoverSettings>,
    pub open: Signal<bool>,
    pub trigger: Signal<Option<TriggerId>>,
    pub closing: Signal<bool>,
    pub popup: Signal<Option<Element>, LocalStorage>,
    pub has_open_child: Signal<bool>,
    pub on_open: Callback<TriggerId>,
    pub on_close: Callback<()>,
    pub should_open: Option<Callback<(), bool>>,
    pub scope: Option<Callback<(), Option<Element>>>,
    pub parent_popup: Option<Callback<(), Option<Element>>>,
    pub keeps_on_leave: Option<Callback<MouseEvent, bool>>,
    pub move_opens: bool,
    pub guard_stale_open: bool,
}

impl HoverOptions {
    pub fn new(on_open: Callback<TriggerId>, on_close: Callback<()>) -> Self {
        Self {
            enabled: Signal::from(true),
            settings: Signal::from(HoverSettings::default()),
            open: Signal::from(false),
            trigger: Signal::from(None),
            closing: Signal::from(false),
            popup: Signal::derive_local(|| None),
            has_open_child: Signal::from(false),
            on_open,
            on_close,
            should_open: None,
            scope: None,
            parent_popup: None,
            keeps_on_leave: None,
            move_opens: false,
            guard_stale_open: false,
        }
    }
}

struct TriggerEntry {
    id: TriggerId,
    element: Element,
    armed: Rc<Cell<bool>>,
    _listeners: Vec<Listener>,
}

struct Blocked {
    owner: usize,
    scope: HtmlElement,
    trigger: Option<HtmlElement>,
    popup: Option<HtmlElement>,
}

struct HoverPage {
    intent: HoverIntent,
    triggers: Vec<TriggerEntry>,
    popup_listeners: Vec<Listener>,
    change_timer: Option<TimeoutHandle>,
    rest_timer: Option<TimeoutHandle>,
    polygon_timer: Option<TimeoutHandle>,
    follow: Option<Listener>,
    blocked: Option<Blocked>,
}

impl HoverPage {
    fn new() -> Self {
        Self {
            intent: HoverIntent::new(),
            triggers: Vec::new(),
            popup_listeners: Vec::new(),
            change_timer: None,
            rest_timer: None,
            polygon_timer: None,
            follow: None,
            blocked: None,
        }
    }

    fn timer_mut(&mut self, timer: HoverTimer) -> &mut Option<TimeoutHandle> {
        match timer {
            HoverTimer::Change => &mut self.change_timer,
            HoverTimer::Rest => &mut self.rest_timer,
            HoverTimer::Polygon => &mut self.polygon_timer,
        }
    }

    fn trigger_element(&self, id: TriggerId) -> Option<Element> {
        let entry = self.triggers.iter().find(|entry| entry.id == id)?;
        Some(entry.element.clone())
    }
}

#[derive(Clone, Copy)]
pub struct Hover {
    options: HoverOptions,
    page: StoredValue<HoverPage, LocalStorage>,
    owner: usize,
}

pub fn use_hover_intent(options: HoverOptions) -> Hover {
    let hover = Hover {
        options,
        page: StoredValue::new_local(HoverPage::new()),
        owner: next_owner(),
    };
    Effect::new(move |_| {
        let popup = options.popup.get();
        hover.watch_popup(popup);
    });
    Effect::new(move |_| {
        options.open.track();
        options.trigger.track();
        options.popup.track();
        let is_enabled = options.enabled.get();
        hover.decide(|intent, settings, popup| {
            let blocks = settings.block_pointer_events && is_enabled;
            let settings = HoverSettings {
                block_pointer_events: blocks,
                ..settings
            };
            intent.popup_shown(settings, popup)
        });
    });
    Effect::new(move |was_enabled: Option<bool>| {
        let is_enabled = options.enabled.get();
        let is_enabled_again = was_enabled == Some(false) && is_enabled;
        if is_enabled_again {
            hover.arm_triggers();
        }
        is_enabled
    });
    on_cleanup(move || hover.stop());
    hover
}

impl Hover {
    pub fn add_trigger(&self, id: TriggerId, element: Element) {
        let armed = Rc::new(Cell::new(true));
        let listeners = self.listen_to_trigger(id, &element, armed.clone());
        let entry = TriggerEntry {
            id,
            element,
            armed,
            _listeners: listeners,
        };
        let replaced = self.page.try_update_value(|page| {
            let index = page.triggers.iter().position(|entry| entry.id == id);
            let removed = index.map(|index| page.triggers.remove(index));
            page.triggers.push(entry);
            removed
        });
        drop(replaced);
    }

    pub fn remove_trigger(&self, id: TriggerId) {
        let removed = self.page.try_update_value(|page| {
            let index = page.triggers.iter().position(|entry| entry.id == id);
            index.map(|index| page.triggers.remove(index))
        });
        drop(removed);
    }

    pub fn opened(&self, with: OpenedWith) {
        let _ = self.page.try_update_value(|page| page.intent.opened(with));
    }

    pub fn forget_press(&self) {
        let _ = self
            .page
            .try_update_value(|page| page.intent.forget_press());
    }

    pub fn closed(&self, by_hover: bool) {
        let actions = self
            .page
            .try_update_value(|page| page.intent.closed(by_hover));
        self.run(actions.unwrap_or_default());
    }

    fn popup_state(&self) -> Option<PopupState> {
        let options = self.options;
        let popup = options.popup.try_with_untracked(Option::is_some)?;
        Some(PopupState {
            is_open: options.open.try_get_untracked()?,
            trigger: options.trigger.try_get_untracked()?,
            is_closing: options.closing.try_get_untracked()?,
            is_mounted: popup,
            has_open_child: options.has_open_child.try_get_untracked()?,
        })
    }

    fn decide(
        &self,
        decide: impl FnOnce(&mut HoverIntent, HoverSettings, PopupState) -> Vec<HoverAction>,
    ) {
        let Some(settings) = self.options.settings.try_get_untracked() else {
            return;
        };
        let Some(popup) = self.popup_state() else {
            return;
        };
        let actions = self
            .page
            .try_update_value(|page| decide(&mut page.intent, settings, popup));
        self.run(actions.unwrap_or_default());
    }

    fn is_enabled(&self) -> bool {
        let enabled = self.options.enabled.try_get_untracked();
        enabled.unwrap_or(false)
    }

    fn run(&self, actions: Vec<HoverAction>) {
        for action in actions {
            match action {
                HoverAction::Open(trigger) => self.open(trigger),
                HoverAction::Close => self.options.on_close.run(()),
                HoverAction::StartTimer(timer, delay) => self.start_timer(timer, delay),
                HoverAction::ClearTimer(timer) => self.clear_timer(timer),
                HoverAction::FollowPointer => self.follow_pointer(),
                HoverAction::StopFollowingPointer => self.stop_following_pointer(),
                HoverAction::BlockPointerEvents(trigger, scope) => {
                    self.block_pointer(trigger, scope);
                }
                HoverAction::UnblockPointerEvents => self.unblock_pointer(),
            }
        }
    }

    fn open(&self, trigger: TriggerId) {
        let should_open = self.options.should_open;
        let may_open = should_open.is_none_or(|should_open| should_open.run(()));
        if may_open {
            self.options.on_open.run(trigger);
        }
    }

    fn start_timer(&self, timer: HoverTimer, delay: u32) {
        let hover = *self;
        let duration = Duration::from_millis(u64::from(delay));
        let started = set_timeout_with_handle(move || hover.timer_ended(timer), duration);
        let previous = self.page.try_update_value(|page| {
            let slot = page.timer_mut(timer);
            std::mem::replace(slot, started.ok())
        });
        if let Some(Some(previous)) = previous {
            previous.clear();
        }
    }

    fn clear_timer(&self, timer: HoverTimer) {
        let running = self
            .page
            .try_update_value(|page| page.timer_mut(timer).take());
        if let Some(Some(running)) = running {
            running.clear();
        }
    }

    fn timer_ended(&self, timer: HoverTimer) {
        let _ = self
            .page
            .try_update_value(|page| page.timer_mut(timer).take());
        self.decide(|intent, settings, popup| intent.timer_ended(timer, settings, popup));
    }

    fn follow_pointer(&self) {
        let hover = *self;
        let document: EventTarget = document().into();
        let listener = Listener::new(&document, "mousemove", BUBBLE, move |event| {
            hover.pointer_moved(&event);
        });
        let previous = self
            .page
            .try_update_value(|page| page.follow.replace(listener));
        drop(previous);
    }

    fn stop_following_pointer(&self) {
        let following = self.page.try_update_value(|page| page.follow.take());
        drop(following);
    }

    fn pointer_moved(&self, event: &Event) {
        let Some(event) = event.dyn_ref::<MouseEvent>() else {
            return;
        };
        let measured = self
            .page
            .try_with_value(|page| page.intent.polygon_trigger())
            .flatten();
        let Some(moved) = self.polygon_move(event, measured, false) else {
            return;
        };
        self.decide(|intent, settings, popup| intent.pointer_moved(moved, settings, popup));
    }

    fn polygon_move(
        &self,
        event: &MouseEvent,
        measured: Option<TriggerId>,
        is_leave: bool,
    ) -> Option<PolygonMove> {
        let popup = self.options.popup.try_get_untracked().flatten()?;
        let measured = measured?;
        let trigger = self
            .page
            .try_with_value(|page| page.trigger_element(measured))
            .flatten()?;
        let event_ref: &Event = event.as_ref();
        let target = target_of(event_ref);
        let related = event.related_target();
        Some(PolygonMove {
            x: number_of(event_ref, CLIENT_X),
            y: number_of(event_ref, CLIENT_Y),
            is_leave,
            over_popup: contains(&popup, target.as_ref()),
            over_trigger: contains(&trigger, target.as_ref()),
            onto_popup: contains(&popup, related.as_ref()),
            trigger: rect_of(&trigger),
            popup: rect_of(&popup),
            now: now(),
        })
    }

    fn listen_to_trigger(
        &self,
        id: TriggerId,
        element: &Element,
        armed: Rc<Cell<bool>>,
    ) -> Vec<Listener> {
        let hover = *self;
        let target: &EventTarget = element.as_ref();
        let mut listeners = vec![
            Listener::new(target, "pointerenter", BUBBLE, move |event| {
                hover.pointer_seen(&event);
            }),
            Listener::new(target, "pointerdown", BUBBLE, move |event| {
                hover.pointer_seen(&event);
            }),
            Listener::new(target, "mouseenter", BUBBLE, move |_| {
                hover.trigger_entered(id);
            }),
            Listener::new(target, "mousemove", BUBBLE, move |event| {
                let is_first_move = armed.replace(false);
                let moves_in = hover.options.move_opens && is_first_move;
                if moves_in {
                    hover.trigger_entered(id);
                }
                hover.trigger_moved(id, &event);
            }),
            Listener::new(target, "mouseleave", BUBBLE, move |event| {
                hover.trigger_left(id, &event);
            }),
        ];
        if self.options.guard_stale_open {
            let trigger = element.clone();
            let guard = Listener::new(target, "mouseout", BUBBLE, move |event| {
                hover.trigger_mouse_out(&trigger, &event);
            });
            listeners.push(guard);
        }
        listeners
    }

    fn arm_triggers(&self) {
        let _ = self.page.try_with_value(|page| {
            for entry in &page.triggers {
                entry.armed.set(true);
            }
        });
    }

    fn pointer_seen(&self, event: &Event) {
        if !self.is_enabled() {
            return;
        }
        let pointer_type = text_of(event, POINTER_TYPE);
        let pointer = PointerKind::of_pointer_type(&pointer_type);
        let _ = self
            .page
            .try_update_value(|page| page.intent.pointer_seen(pointer));
    }

    fn trigger_entered(&self, id: TriggerId) {
        if !self.is_enabled() {
            return;
        }
        self.decide(|intent, settings, popup| intent.trigger_entered(id, settings, popup));
    }

    fn trigger_moved(&self, id: TriggerId, event: &Event) {
        if !self.is_enabled() {
            return;
        }
        let movement_x = number_of(event, MOVEMENT_X);
        let movement_y = number_of(event, MOVEMENT_Y);
        self.decide(|intent, settings, popup| {
            intent.trigger_moved(id, movement_x, movement_y, settings, popup)
        });
    }

    fn trigger_left(&self, id: TriggerId, event: &Event) {
        if !self.is_enabled() {
            return;
        }
        let Some(event) = event.dyn_ref::<MouseEvent>() else {
            return;
        };
        let related = event.related_target();
        let onto_trigger = self.is_inside_enabled_trigger(related.as_ref());
        let popup = self.options.popup.try_get_untracked().flatten();
        let onto_popup = popup
            .as_ref()
            .is_some_and(|popup| contains(popup, related.as_ref()));
        let measured = self.options.trigger.try_get_untracked().flatten();
        let side = popup.as_ref().and_then(drawn_side);
        let leave = TriggerLeave {
            onto_trigger,
            onto_popup,
            side,
            moved: self.polygon_move(event, measured, true),
        };
        self.decide(|intent, settings, popup| intent.trigger_left(id, leave, settings, popup));
    }

    fn trigger_mouse_out(&self, trigger: &Element, event: &Event) {
        if !self.is_enabled() {
            return;
        }
        let Some(event) = event.dyn_ref::<MouseEvent>() else {
            return;
        };
        let related = event.related_target();
        let stays_inside = contains(trigger, related.as_ref());
        if stays_inside {
            return;
        }
        let actions = self
            .page
            .try_update_value(|page| page.intent.trigger_mouse_out());
        self.run(actions.unwrap_or_default());
    }

    fn is_inside_enabled_trigger(&self, target: Option<&EventTarget>) -> bool {
        let Some(target) = target.and_then(|target| target.dyn_ref::<Element>()) else {
            return false;
        };
        let found = self.page.try_with_value(|page| {
            let exact = page.triggers.iter().find(|entry| &entry.element == target);
            let holding = || {
                page.triggers
                    .iter()
                    .find(|entry| contains(&entry.element, Some(target.as_ref())))
            };
            let entry = exact.or_else(holding)?;
            Some(entry.element.clone())
        });
        let Some(Some(trigger)) = found else {
            return false;
        };
        !trigger.has_attribute(TRIGGER_DISABLED_ATTRIBUTE)
    }

    fn watch_popup(&self, popup: Option<Element>) {
        let listeners = match &popup {
            Some(popup) => self.listen_to_popup(popup),
            None => Vec::new(),
        };
        let previous = self
            .page
            .try_update_value(|page| std::mem::replace(&mut page.popup_listeners, listeners));
        drop(previous);
        if popup.is_none() {
            let actions = self
                .page
                .try_update_value(|page| page.intent.popup_removed());
            self.run(actions.unwrap_or_default());
        }
    }

    fn listen_to_popup(&self, popup: &Element) -> Vec<Listener> {
        let hover = *self;
        let target: &EventTarget = popup.as_ref();
        vec![
            Listener::new(target, "mouseenter", BUBBLE, move |_| hover.popup_entered()),
            Listener::new(target, "mouseleave", BUBBLE, move |event| {
                hover.popup_left(&event);
            }),
            Listener::new(target, "pointerdown", CAPTURE, move |event| {
                hover.popup_pressed(&event);
            }),
        ]
    }

    fn popup_entered(&self) {
        if !self.is_enabled() {
            return;
        }
        let actions = self
            .page
            .try_update_value(|page| page.intent.popup_entered());
        self.run(actions.unwrap_or_default());
    }

    fn popup_left(&self, event: &Event) {
        if !self.is_enabled() {
            return;
        }
        let Some(event) = event.dyn_ref::<MouseEvent>() else {
            return;
        };
        let keeps_on_leave = self.options.keeps_on_leave;
        let is_kept = keeps_on_leave.is_some_and(|keeps| keeps.run(event.clone()));
        if is_kept {
            return;
        }
        let related = event.related_target();
        let onto_trigger = self.is_inside_enabled_trigger(related.as_ref());
        let measured = self
            .page
            .try_with_value(|page| page.intent.polygon_trigger())
            .flatten();
        let moved = self.polygon_move(event, measured, true);
        self.decide(|intent, settings, popup| {
            intent.popup_left(onto_trigger, moved, settings, popup)
        });
    }

    fn popup_pressed(&self, event: &Event) {
        if !self.is_enabled() {
            return;
        }
        let target = target_of(event);
        let element = target
            .as_ref()
            .and_then(|target| target.dyn_ref::<Element>());
        let opens_another_popup = element.is_some_and(opens_another_popup);
        let _ = self
            .page
            .try_update_value(|page| page.intent.popup_pressed(opens_another_popup));
    }

    fn block_pointer(&self, trigger: TriggerId, scope: BlockScope) {
        let trigger = self
            .page
            .try_with_value(|page| page.trigger_element(trigger))
            .flatten();
        let popup = self.options.popup.try_get_untracked().flatten();
        let found = self.scope_of(scope, trigger.as_ref(), popup.as_ref());
        let Some(scope) = found.and_then(|scope| scope.dyn_into::<HtmlElement>().ok()) else {
            return;
        };
        let owner = self.owner;
        take_scope_from_others(&scope, owner);
        self.unblock_pointer();
        let blocked = Blocked {
            owner,
            scope: scope.clone(),
            trigger: trigger.and_then(|element| element.dyn_into::<HtmlElement>().ok()),
            popup: popup.and_then(|element| element.dyn_into::<HtmlElement>().ok()),
        };
        set_pointer_events(Some(&blocked.scope), NONE);
        set_pointer_events(blocked.trigger.as_ref(), AUTO);
        set_pointer_events(blocked.popup.as_ref(), AUTO);
        claim_scope(&scope, owner, *self);
        let _ = self
            .page
            .try_update_value(|page| page.blocked = Some(blocked));
    }

    fn scope_of(
        &self,
        scope: BlockScope,
        trigger: Option<&Element>,
        popup: Option<&Element>,
    ) -> Option<Element> {
        let is_tree = scope == BlockScope::Tree;
        let parent = self.parent_for(scope);
        let parent_element = parent
            .as_ref()
            .and_then(|parent| parent.dyn_ref::<HtmlElement>());
        remove_pointer_events(parent_element);
        let given = self.options.scope.and_then(|scope| scope.run(()));
        if given.is_some() {
            return given;
        }
        if is_tree {
            let in_place = self.blocked_scope();
            let kept = in_place.filter(|element| !is_same(Some(element), popup));
            if kept.is_some() {
                return kept;
            }
            let parent = parent.filter(|element| !is_same(Some(element), popup));
            if parent.is_some() {
                return parent;
            }
            let root_owner = trigger.and_then(|trigger| trigger.closest(ROOT_OWNER_SELECTOR).ok());
            let root_owner = root_owner.flatten();
            if root_owner.is_some() {
                return root_owner;
            }
        }
        let body = document().body()?;
        Some(body.into())
    }

    fn parent_for(&self, scope: BlockScope) -> Option<Element> {
        if scope == BlockScope::Page {
            return None;
        }
        let parent = self.options.parent_popup?;
        parent.run(())
    }

    fn blocked_scope(&self) -> Option<Element> {
        let scope = self.page.try_with_value(|page| {
            let blocked = page.blocked.as_ref()?;
            let element: &Element = blocked.scope.as_ref();
            Some(element.clone())
        });
        scope.flatten()
    }

    fn unblock_pointer(&self) {
        let blocked = self.page.try_update_value(|page| page.blocked.take());
        let Some(Some(blocked)) = blocked else {
            return;
        };
        let still_owns = owns_scope(&blocked.scope, blocked.owner);
        if !still_owns {
            return;
        }
        remove_pointer_events(Some(&blocked.scope));
        remove_pointer_events(blocked.trigger.as_ref());
        remove_pointer_events(blocked.popup.as_ref());
        release_scope(&blocked.scope);
    }

    fn stop(&self) {
        let timers = self.page.try_update_value(|page| {
            let follow = page.follow.take();
            drop(follow);
            [
                page.change_timer.take(),
                page.rest_timer.take(),
                page.polygon_timer.take(),
            ]
        });
        let Some(timers) = timers else {
            return;
        };
        for timer in timers.into_iter().flatten() {
            timer.clear();
        }
        self.unblock_pointer();
    }
}

fn opens_another_popup(element: &Element) -> bool {
    let interactive = element.closest(INTERACTIVE_SELECTOR).ok().flatten();
    if interactive.is_none() {
        return false;
    }
    let has_popup = element.closest(HAS_POPUP_SELECTOR).ok().flatten();
    has_popup.is_some()
}

fn drawn_side(popup: &Element) -> Option<PhysicalSide> {
    let name = popup.get_attribute(DATA_SIDE)?;
    let side = Side::of_name(&name)?;
    let rtl = is_rtl(popup);
    Some(side.physical(rtl))
}

fn is_rtl(element: &Element) -> bool {
    let style = window().get_computed_style(element).ok().flatten();
    let direction = style.and_then(|style| style.get_property_value(DIRECTION).ok());
    direction.as_deref() == Some(RTL)
}

fn contains(parent: &Element, child: Option<&EventTarget>) -> bool {
    let Some(node) = child.and_then(|child| child.dyn_ref::<Node>()) else {
        return false;
    };
    parent.contains(Some(node))
}

fn target_of(event: &Event) -> Option<EventTarget> {
    let path = event.composed_path();
    let first = path.get(0);
    let found = first.dyn_into::<EventTarget>().ok();
    found.or_else(|| event.target())
}

fn rect_of(element: &Element) -> Rect {
    let rect = element.get_bounding_client_rect();
    Rect {
        x: rect.x(),
        y: rect.y(),
        width: rect.width(),
        height: rect.height(),
    }
}

fn now() -> f64 {
    let performance = window().performance();
    performance.map_or(0.0, |performance| performance.now())
}

fn number_of(event: &Event, name: &str) -> f64 {
    let key = JsValue::from_str(name);
    let value = Reflect::get(event, &key).ok();
    value.and_then(|value| value.as_f64()).unwrap_or(0.0)
}

fn text_of(event: &Event, name: &str) -> String {
    let key = JsValue::from_str(name);
    let value = Reflect::get(event, &key).ok();
    value
        .and_then(|value| value.as_string())
        .unwrap_or_default()
}

fn set_pointer_events(element: Option<&HtmlElement>, value: &str) {
    let Some(element) = element else {
        return;
    };
    let _ = element.style().set_property(POINTER_EVENTS, value);
}

fn remove_pointer_events(element: Option<&HtmlElement>) {
    let Some(element) = element else {
        return;
    };
    let _ = element.style().remove_property(POINTER_EVENTS);
}

thread_local! {
    static SCOPE_OWNERS: std::cell::RefCell<Vec<(HtmlElement, usize, Hover)>> =
        const { std::cell::RefCell::new(Vec::new()) };
    static OWNER_COUNT: Cell<usize> = const { Cell::new(0) };
}

fn next_owner() -> usize {
    OWNER_COUNT.with(|count| {
        let next = count.get() + 1;
        count.set(next);
        next
    })
}

fn owns_scope(scope: &HtmlElement, owner: usize) -> bool {
    SCOPE_OWNERS.with(|owners| {
        let owners = owners.borrow();
        owners
            .iter()
            .any(|(element, holder, _)| element == scope && *holder == owner)
    })
}

fn claim_scope(scope: &HtmlElement, owner: usize, hover: Hover) {
    SCOPE_OWNERS.with(|owners| {
        let mut owners = owners.borrow_mut();
        owners.retain(|(element, _, _)| element != scope);
        owners.push((scope.clone(), owner, hover));
    });
}

fn release_scope(scope: &HtmlElement) {
    SCOPE_OWNERS.with(|owners| {
        let mut owners = owners.borrow_mut();
        owners.retain(|(element, _, _)| element != scope);
    });
}

fn take_scope_from_others(scope: &HtmlElement, owner: usize) {
    let other = SCOPE_OWNERS.with(|owners| {
        let owners = owners.borrow();
        let found = owners.iter().find(|(element, _, _)| element == scope)?;
        let (_, holder, hover) = found;
        let is_other = *holder != owner;
        is_other.then_some(*hover)
    });
    let Some(other) = other else {
        return;
    };
    release_scope(scope);
    other.unblock_other();
}

fn is_same(element: Option<&Element>, other: Option<&Element>) -> bool {
    match (element, other) {
        (Some(element), Some(other)) => element == other,
        _ => false,
    }
}

impl Hover {
    fn unblock_other(&self) {
        let blocked = self.page.try_update_value(|page| page.blocked.take());
        let Some(Some(blocked)) = blocked else {
            return;
        };
        remove_pointer_events(Some(&blocked.scope));
        remove_pointer_events(blocked.trigger.as_ref());
        remove_pointer_events(blocked.popup.as_ref());
    }
}
