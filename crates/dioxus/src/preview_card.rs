use std::any::Any;
use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::prelude::*;
use ndekoui_core::instant_type::after_open_change;
use ndekoui_core::popup::{closed_attribute, open_attribute};
use ndekoui_core::position::{PositionerOptions, Sides};

pub use ndekoui_core::hover_intent::TriggerId;
pub use ndekoui_core::instant_type::InstantType;
pub use ndekoui_core::popup::OpenChangeReason;
pub use ndekoui_core::position::{Align, Side};

use crate::dismiss::{DismissOptions, Dismissal, use_dismiss};
use crate::focus_open::{FocusOpenOptions, FocusOpening, use_focus_open};
use crate::hover_intent::{Hover, HoverOptions, HoverSettings, OpenedWith, use_hover_intent};
use crate::id::use_id;
use crate::motion::{TransitionPresence, TransitionStatus, use_transition_status};
use crate::portal::Portal;
use crate::position::{Anchor, AnchorPosition, use_anchor, use_anchor_position};

pub const OPEN_DELAY: u32 = 600;

pub const CLOSE_DELAY: u32 = 300;

const PRESENT: &str = "";
const PRESENTATION: &str = "presentation";
const TRUE: &str = "true";
const POPUP_TAB_INDEX: &str = "-1";
const NONE: &str = "none";
const DEFAULT_COLLISION_PADDING: f64 = 5.0;
const DEFAULT_ARROW_PADDING: f64 = 5.0;

static NEXT_TRIGGER: AtomicU32 = AtomicU32::new(1);

fn next_trigger_id() -> TriggerId {
    NEXT_TRIGGER.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone)]
pub struct PreviewCardPayload(Arc<dyn Any + Send + Sync>);

impl PreviewCardPayload {
    pub fn new<T: Any + Send + Sync>(value: T) -> Self {
        Self(Arc::new(value))
    }

    pub fn get<T: Any + Clone>(&self) -> Option<T> {
        let value = self.0.downcast_ref::<T>();
        value.cloned()
    }
}

impl PartialEq for PreviewCardPayload {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl From<&'static str> for PreviewCardPayload {
    fn from(value: &'static str) -> Self {
        Self::new(value)
    }
}

impl From<String> for PreviewCardPayload {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

#[derive(Clone, PartialEq)]
struct TriggerRecord {
    id: TriggerId,
    anchor: Anchor,
    dom_id: String,
    delay: Option<u32>,
    close_delay: Option<u32>,
    payload: Option<PreviewCardPayload>,
}

#[derive(Clone, Copy, PartialEq)]
struct RootLink {
    hover: Hover,
    focus: FocusOpening,
}

#[derive(Clone, Copy, PartialEq)]
pub struct PreviewCardStore {
    open: Signal<bool>,
    internal_open: CopyValue<bool>,
    open_prop: CopyValue<Option<bool>>,
    on_open_change: CopyValue<Option<Callback<(bool, OpenChangeReason)>>>,
    active_trigger: Signal<Option<TriggerId>>,
    payload: Signal<Option<PreviewCardPayload>>,
    close_delay: CopyValue<u32>,
    instant_type: Signal<Option<InstantType>>,
    triggers: Signal<Vec<TriggerRecord>>,
    positioner_id: Signal<Option<String>>,
    link: CopyValue<Option<RootLink>>,
}

impl PreviewCardStore {
    fn new() -> Self {
        Self {
            open: Signal::new(false),
            internal_open: CopyValue::new(false),
            open_prop: CopyValue::new(None),
            on_open_change: CopyValue::new(None),
            active_trigger: Signal::new(None),
            payload: Signal::new(None),
            close_delay: CopyValue::new(CLOSE_DELAY),
            instant_type: Signal::new(None),
            triggers: Signal::new(Vec::new()),
            positioner_id: Signal::new(None),
            link: CopyValue::new(None),
        }
    }

    pub fn is_open(&self) -> bool {
        *self.open.read()
    }

    fn is_open_now(&self) -> bool {
        let open = self.open.try_peek();
        open.is_ok_and(|open| *open)
    }

    fn sync_open(&self) {
        let prop = self.open_prop.try_peek().ok().and_then(|prop| *prop);
        let internal = self.internal_open.try_peek().is_ok_and(|open| *open);
        let next = prop.unwrap_or(internal);
        set_if_changed(self.open, next);
    }

    pub fn set_open(&self, next: bool, reason: OpenChangeReason, trigger: Option<TriggerId>) {
        let on_open_change = self.on_open_change.try_peek().ok().and_then(|held| *held);
        if let Some(on_open_change) = on_open_change {
            on_open_change.call((next, reason));
        }
        let link = self.link.try_peek().ok().and_then(|held| *held);
        if let Some(link) = link {
            link.focus.open_changed(reason);
        }
        let current = self.instant_type.try_peek().ok().and_then(|held| *held);
        let instant_type = after_open_change(current, next, reason);
        let has_trigger = trigger.is_some();
        if has_trigger || next {
            set_if_changed(self.active_trigger, trigger);
            self.forward_trigger(trigger);
        }
        set_if_changed(self.instant_type, instant_type);
        let mut internal_open = self.internal_open;
        internal_open.set(next);
        self.sync_open();
        let Some(link) = link else {
            return;
        };
        if next {
            let with = opened_with_of(reason);
            link.hover.opened(with);
            return;
        }
        let by_hover = reason == OpenChangeReason::TriggerHover;
        link.hover.closed(by_hover);
    }

    fn forward_trigger(&self, trigger: Option<TriggerId>) {
        let Some(trigger) = trigger else {
            set_if_changed(self.payload, None);
            return;
        };
        let record = self.record_of(trigger);
        let Some(record) = record else {
            return;
        };
        let close_delay = record.close_delay.unwrap_or(CLOSE_DELAY);
        set_if_changed(self.payload, record.payload);
        let mut held_delay = self.close_delay;
        held_delay.set(close_delay);
    }

    fn record_of(&self, id: TriggerId) -> Option<TriggerRecord> {
        let triggers = self.triggers.try_peek().ok()?;
        let record = triggers.iter().find(|record| record.id == id);
        record.cloned()
    }

    fn active_anchor(&self) -> Option<Anchor> {
        let active = (*self.active_trigger.read())?;
        let triggers = self.triggers.read();
        let record = triggers.iter().find(|record| record.id == active);
        record.map(|record| record.anchor)
    }

    fn trigger_dom_ids(&self) -> Vec<String> {
        let triggers = self.triggers.read();
        let ids = triggers.iter().map(|record| record.dom_id.clone());
        ids.collect()
    }

    fn delays_of(&self, trigger: Option<TriggerId>) -> (u32, u32) {
        let active = self.active_trigger.try_peek().ok().and_then(|held| *held);
        let trigger = trigger.or(active);
        let record = trigger.and_then(|id| self.record_of(id));
        let delay = record.as_ref().and_then(|record| record.delay);
        let close_delay = record.as_ref().and_then(|record| record.close_delay);
        let open_delay = delay.unwrap_or(OPEN_DELAY);
        let close_delay = close_delay.unwrap_or(CLOSE_DELAY);
        (open_delay, close_delay)
    }

    fn hover_settings(&self, trigger: Option<TriggerId>) -> HoverSettings {
        let (open_delay, close_delay) = self.delays_of(trigger);
        let popup_close_delay = self.close_delay.try_peek().map(|held| *held);
        let popup_close_delay = popup_close_delay.unwrap_or(CLOSE_DELAY);
        HoverSettings {
            mouse_only: true,
            open_delay,
            close_delay,
            safe_polygon: true,
            popup_close_delay,
            ..HoverSettings::default()
        }
    }

    fn register_trigger(&self, record: TriggerRecord) {
        let id = record.id;
        let anchor = record.anchor;
        let mut triggers = self.triggers;
        if let Ok(mut triggers) = triggers.try_write() {
            triggers.retain(|existing| existing.id != id);
            triggers.push(record);
        }
        let link = self.link.try_peek().ok().and_then(|held| *held);
        let Some(link) = link else {
            return;
        };
        link.focus.add_trigger(id, anchor);
        link.hover.add_trigger(id, anchor);
    }

    fn unregister_trigger(&self, id: TriggerId) {
        let mut triggers = self.triggers;
        if let Ok(mut triggers) = triggers.try_write() {
            triggers.retain(|record| record.id != id);
        }
        let link = self.link.try_peek().ok().and_then(|held| *held);
        if let Some(link) = link {
            link.hover.remove_trigger(id);
            link.focus.remove_trigger(id);
        }
        let active = self.active_trigger.try_peek().ok().and_then(|held| *held);
        let was_active = active == Some(id);
        let is_open = self.is_open_now();
        if was_active && is_open {
            self.set_open(false, OpenChangeReason::None, None);
        }
    }

    fn attach(&self, link: RootLink) {
        let mut held = self.link;
        held.set(Some(link));
        let triggers = self.triggers.try_peek().map(|triggers| triggers.clone());
        for record in triggers.unwrap_or_default() {
            link.focus.add_trigger(record.id, record.anchor);
            link.hover.add_trigger(record.id, record.anchor);
        }
    }

    fn detach(&self) {
        let mut held = self.link;
        let _ = held.try_write().map(|mut link| *link = None);
    }
}

fn set_if_changed<T: PartialEq + 'static>(mut signal: Signal<T>, value: T) {
    let is_same = signal.try_peek().is_ok_and(|current| *current == value);
    if is_same {
        return;
    }
    if let Ok(mut held) = signal.try_write() {
        *held = value;
    }
}

fn opened_with_of(reason: OpenChangeReason) -> OpenedWith {
    match reason {
        OpenChangeReason::TriggerHover => OpenedWith::Hover,
        OpenChangeReason::TriggerPress => OpenedWith::Press,
        _ => OpenedWith::Other,
    }
}

pub struct PreviewCardHandle<P> {
    store: PreviewCardStore,
    payload_type: PhantomData<fn() -> P>,
}

impl<P> Clone for PreviewCardHandle<P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P> Copy for PreviewCardHandle<P> {}

impl<P> PartialEq for PreviewCardHandle<P> {
    fn eq(&self, other: &Self) -> bool {
        self.store == other.store
    }
}

impl<P: Any + Clone> PreviewCardHandle<P> {
    pub fn payload(&self) -> Option<P> {
        let payload = self.store.payload.read();
        let payload = payload.as_ref()?;
        payload.get::<P>()
    }

    pub fn is_open(&self) -> bool {
        self.store.is_open()
    }

    pub fn close(&self) {
        self.store
            .set_open(false, OpenChangeReason::ImperativeAction, None);
    }
}

impl<P> From<PreviewCardHandle<P>> for PreviewCardStore {
    fn from(handle: PreviewCardHandle<P>) -> Self {
        handle.store
    }
}

pub fn use_preview_card_handle<P: Any + Clone>() -> PreviewCardHandle<P> {
    use_hook(|| PreviewCardHandle {
        store: PreviewCardStore::new(),
        payload_type: PhantomData,
    })
}

#[derive(Clone, Copy)]
struct PreviewCardContext {
    store: PreviewCardStore,
    transition: TransitionPresence,
}

impl PreviewCardContext {
    fn is_starting(&self) -> bool {
        let status = self.transition.status();
        status == Some(TransitionStatus::Starting)
    }

    fn is_ending(&self) -> bool {
        let status = self.transition.status();
        status == Some(TransitionStatus::Ending)
    }
}

fn use_preview_card() -> PreviewCardContext {
    let context = try_consume_context::<PreviewCardContext>();
    context.expect("a preview card part is drawn inside PreviewCardRoot")
}

#[component]
pub fn PreviewCardRoot(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    #[props(into)] handle: Option<PreviewCardStore>,
    children: Element,
) -> Element {
    let own_store = use_hook(PreviewCardStore::new);
    let store = handle.unwrap_or(own_store);
    use_hook(move || {
        let mut internal_open = store.internal_open;
        internal_open.set(default_open);
    });
    let mut open_prop = store.open_prop;
    open_prop.set(open);
    let mut held_change = store.on_open_change;
    held_change.set(on_open_change);
    store.sync_open();
    let is_open = store.is_open();
    let transition = use_transition_status(is_open);
    let context = PreviewCardContext { store, transition };
    let is_closing = use_callback(move |()| context.is_ending());
    let settings_of = use_callback(move |trigger: Option<TriggerId>| store.hover_settings(trigger));
    let hover_open = use_callback(move |trigger: TriggerId| {
        store.set_open(true, OpenChangeReason::TriggerHover, Some(trigger));
    });
    let hover_close = use_callback(move |()| {
        store.set_open(false, OpenChangeReason::TriggerHover, None);
    });
    let hover = use_hover_intent(HoverOptions {
        settings: store.hover_settings(None),
        is_closing: Some(is_closing),
        settings_of: Some(settings_of),
        ..HoverOptions::new(store.open, store.active_trigger, hover_open, hover_close)
    });
    let focus_open = use_callback(move |trigger: TriggerId| {
        store.set_open(true, OpenChangeReason::TriggerFocus, Some(trigger));
    });
    let focus_close = use_callback(move |()| {
        store.set_open(false, OpenChangeReason::TriggerFocus, None);
    });
    let (focus_delay, _) = store.delays_of(None);
    let focus = use_focus_open(FocusOpenOptions {
        delay: focus_delay,
        ..FocusOpenOptions::new(store.open, store.active_trigger, focus_open, focus_close)
    });
    let on_dismiss = use_callback(move |dismissal: Dismissal| {
        store.set_open(false, dismissal.reason, None);
    });
    let popup_id = store.positioner_id.read().clone();
    let trigger_ids = store.trigger_dom_ids();
    use_dismiss(DismissOptions {
        open: is_open,
        popup_id,
        trigger_ids,
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    use_hook(move || store.attach(RootLink { hover, focus }));
    use_drop(move || store.detach());
    let is_mounted = transition.is_mounted();
    use_effect(use_reactive((&is_mounted,), move |(is_mounted,)| {
        if !is_mounted {
            set_if_changed(store.active_trigger, None);
        }
    }));
    use_context_provider(|| context);
    rsx! {
        {children}
    }
}

#[component]
pub fn PreviewCardTrigger(
    #[props(into)] class: Option<String>,
    #[props(into)] handle: Option<PreviewCardStore>,
    #[props(into)] payload: Option<PreviewCardPayload>,
    delay: Option<u32>,
    close_delay: Option<u32>,
    #[props(extends = GlobalAttributes, extends = a)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let root = try_consume_context::<PreviewCardContext>();
    let root_store = root.map(|root| root.store);
    let store = handle.or(root_store);
    let store =
        store.expect("a preview card trigger is drawn inside PreviewCardRoot or given its handle");
    let id = use_hook(next_trigger_id);
    let dom_id = use_id();
    let anchor = use_anchor();
    let is_open = store.is_open();
    let active = *store.active_trigger.read();
    let opened_here = is_open && active == Some(id);
    let record = TriggerRecord {
        id,
        anchor,
        dom_id: dom_id.clone(),
        delay,
        close_delay,
        payload,
    };
    let mut registered = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let is_registered = *registered.peek();
        if is_registered {
            return;
        }
        registered.set(true);
        store.register_trigger(record.clone());
    });
    use_drop(move || store.unregister_trigger(id));
    let popup_open = open_attribute(opened_here);
    rsx! {
        a {
            id: dom_id,
            class,
            "data-ndekoui-anchor": anchor.mark(),
            "data-popup-open": popup_open,
            onmounted: move |event| anchor.on_mounted(event),
            ..attributes,
            {children}
        }
    }
}

fn presence_attribute(is_set: bool) -> Option<&'static str> {
    is_set.then_some(PRESENT)
}

#[component]
pub fn PreviewCardPortal(children: Element) -> Element {
    let context = use_preview_card();
    let is_mounted = context.transition.is_mounted();
    rsx! {
        if is_mounted {
            Portal { {children} }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct PositionerContext {
    anchored: AnchorPosition,
}

fn use_positioner() -> PositionerContext {
    let context = try_consume_context::<PositionerContext>();
    context.expect("a preview card popup or arrow is drawn inside PreviewCardPositioner")
}

#[component]
pub fn PreviewCardPositioner(
    #[props(default = Side::Bottom)] side: Side,
    #[props(default)] side_offset: f64,
    #[props(default = Align::Center)] align: Align,
    #[props(default)] align_offset: f64,
    #[props(default = DEFAULT_COLLISION_PADDING)] collision_padding: f64,
    #[props(default = DEFAULT_ARROW_PADDING)] arrow_padding: f64,
    #[props(default)] sticky: bool,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let context = use_preview_card();
    let store = context.store;
    let options = PositionerOptions {
        side,
        side_offset,
        align,
        align_offset,
        collision_padding: Sides::all(collision_padding),
        sticky,
        arrow_padding,
        ..PositionerOptions::default()
    };
    let anchor = store.active_anchor();
    let anchored = use_anchor_position(options, anchor);
    let dom_id = use_id();
    use_context_provider(|| PositionerContext { anchored });
    let mounted_id = dom_id.clone();
    let mounted = move |event: MountedEvent| {
        anchored.on_positioner_mounted(event);
        set_if_changed(store.positioner_id, Some(mounted_id.clone()));
        let link = store.link.try_peek().ok().and_then(|held| *held);
        if let Some(link) = link {
            link.hover.set_popup(Some(&anchored));
            link.focus.set_popup(Some(&anchored));
        }
    };
    use_drop(move || {
        set_if_changed(store.positioner_id, None);
        let link = store.link.try_peek().ok().and_then(|held| *held);
        if let Some(link) = link {
            link.hover.set_popup(None);
            link.focus.set_popup(None);
        }
    });
    let is_open = store.is_open();
    let is_inert = !is_open;
    let pointer_events = is_inert.then_some(NONE);
    let is_starting = context.is_starting();
    let no_transition = is_starting.then_some(NONE);
    let anchor_hidden = presence_attribute(anchored.anchor_hidden());
    let instant = instant_name(store);
    rsx! {
        div {
            id: dom_id,
            "data-ndekoui-positioner": anchored.positioner_mark(),
            onmounted: mounted,
            role: PRESENTATION,
            class,
            style: anchored.positioner_style(),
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

fn instant_name(store: PreviewCardStore) -> Option<&'static str> {
    let instant_type = *store.instant_type.read();
    instant_type.map(InstantType::as_str)
}

#[component]
pub fn PreviewCardPopup(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_preview_card();
    let store = context.store;
    let anchored = use_positioner().anchored;
    let transition = context.transition;
    let is_open = store.is_open();
    let is_starting = context.is_starting();
    let no_transition = is_starting.then_some(NONE);
    let instant = instant_name(store);
    rsx! {
        div {
            "data-ndekoui-transition": transition.mark(),
            onmounted: move |_| transition.on_mounted(),
            tabindex: POPUP_TAB_INDEX,
            "data-base-ui-focusable": PRESENT,
            class,
            transition: no_transition,
            "data-open": open_attribute(is_open),
            "data-closed": closed_attribute(is_open),
            "data-side": anchored.side().as_str(),
            "data-align": anchored.align().as_str(),
            "data-instant": instant,
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            ..attributes,
            {children}
        }
    }
}

#[component]
pub fn PreviewCardArrow(#[props(into)] class: Option<String>, children: Element) -> Element {
    let context = use_preview_card();
    let store = context.store;
    let anchored = use_positioner().anchored;
    let is_open = store.is_open();
    let uncentered = presence_attribute(anchored.arrow_uncentered());
    rsx! {
        div {
            "data-ndekoui-arrow": anchored.arrow_mark(),
            onmounted: move |event| anchored.on_arrow_mounted(event),
            style: anchored.arrow_style(),
            top: anchored.arrow_top(),
            left: anchored.arrow_left(),
            "aria-hidden": TRUE,
            class,
            "data-open": open_attribute(is_open),
            "data-closed": closed_attribute(is_open),
            "data-side": anchored.side().as_str(),
            "data-align": anchored.align().as_str(),
            "data-uncentered": uncentered,
            {children}
        }
    }
}
