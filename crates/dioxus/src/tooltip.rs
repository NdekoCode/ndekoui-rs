use std::any::Any;
use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use ndekoui_core::hover_intent::{DelayGroup, GroupAction, GroupDelay, MemberId};
use ndekoui_core::instant_type::{GroupInstant, GroupMoment, after_open_change};
use ndekoui_core::popup::{closed_attribute, open_attribute};
use ndekoui_core::position::{PositionerOptions, Sides};

pub use ndekoui_core::hover_intent::TriggerId;
pub use ndekoui_core::instant_type::InstantType;
pub use ndekoui_core::popup::OpenChangeReason;
pub use ndekoui_core::position::{Align, Side};

use crate::button::Button;
use crate::dismiss::{DismissOptions, Dismissal, use_dismiss};
use crate::focus_open::{FocusOpenOptions, FocusOpening, use_focus_open};
use crate::hover_intent::{Hover, HoverOptions, HoverSettings, OpenedWith, use_hover_intent};
use crate::id::use_id;
use crate::motion::{TransitionPresence, TransitionStatus, use_transition_status};
use crate::portal::Portal;
use crate::position::{Anchor, AnchorPosition, use_anchor, use_anchor_position};
use crate::time::wait_ms;

pub const OPEN_DELAY: u32 = 600;

pub const PROVIDER_TIMEOUT: u32 = 400;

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
pub struct TooltipPayload(Arc<dyn Any + Send + Sync>);

impl TooltipPayload {
    pub fn new<T: Any + Send + Sync>(value: T) -> Self {
        Self(Arc::new(value))
    }

    pub fn get<T: Any + Clone>(&self) -> Option<T> {
        let value = self.0.downcast_ref::<T>();
        value.cloned()
    }
}

impl PartialEq for TooltipPayload {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl From<&'static str> for TooltipPayload {
    fn from(value: &'static str) -> Self {
        Self::new(value)
    }
}

impl From<String> for TooltipPayload {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

#[derive(Clone, PartialEq)]
struct TriggerRecord {
    id: TriggerId,
    anchor: Anchor,
    dom_id: String,
    disabled: bool,
    delay: Option<u32>,
    close_delay: Option<u32>,
    close_on_click: bool,
    payload: Option<TooltipPayload>,
}

#[derive(Clone, Copy, PartialEq)]
struct RootLink {
    hover: Hover,
    focus: FocusOpening,
}

#[derive(Clone, Copy, PartialEq)]
pub struct TooltipStore {
    open: Signal<bool>,
    internal_open: CopyValue<bool>,
    open_prop: CopyValue<Option<bool>>,
    on_open_change: CopyValue<Option<Callback<(bool, OpenChangeReason)>>>,
    disabled: Signal<bool>,
    disable_hoverable_popup: CopyValue<bool>,
    active_trigger: Signal<Option<TriggerId>>,
    payload: Signal<Option<TooltipPayload>>,
    close_on_click: CopyValue<bool>,
    close_delay: CopyValue<u32>,
    instant_type: Signal<Option<InstantType>>,
    instant_phase: Signal<bool>,
    last_reason: Signal<Option<OpenChangeReason>>,
    triggers: Signal<Vec<TriggerRecord>>,
    positioner_id: Signal<Option<String>>,
    link: CopyValue<Option<RootLink>>,
}

impl TooltipStore {
    fn new() -> Self {
        Self {
            open: Signal::new(false),
            internal_open: CopyValue::new(false),
            open_prop: CopyValue::new(None),
            on_open_change: CopyValue::new(None),
            disabled: Signal::new(false),
            disable_hoverable_popup: CopyValue::new(false),
            active_trigger: Signal::new(None),
            payload: Signal::new(None),
            close_on_click: CopyValue::new(true),
            close_delay: CopyValue::new(0),
            instant_type: Signal::new(None),
            instant_phase: Signal::new(false),
            last_reason: Signal::new(None),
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
        let state = prop.unwrap_or(internal);
        let is_disabled = self.disabled.try_peek().is_ok_and(|disabled| *disabled);
        let next = state && !is_disabled;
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
        set_if_changed(self.last_reason, Some(reason));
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

    fn cancel_pending_open(&self) {
        let link = self.link.try_peek().ok().and_then(|held| *held);
        let Some(link) = link else {
            return;
        };
        link.focus.open_changed(OpenChangeReason::TriggerPress);
        link.hover.closed(false);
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
        let close_delay = record.close_delay.unwrap_or_default();
        set_if_changed(self.payload, record.payload);
        let mut held_delay = self.close_delay;
        held_delay.set(close_delay);
        let mut held_close = self.close_on_click;
        held_close.set(record.close_on_click);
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

    fn hover_settings(
        &self,
        provider: Option<ProviderContext>,
        trigger: Option<TriggerId>,
    ) -> HoverSettings {
        let active = self.active_trigger.try_peek().ok().and_then(|held| *held);
        let trigger = trigger.or(active);
        let record = trigger.and_then(|id| self.record_of(id));
        let delay = record.as_ref().and_then(|record| record.delay);
        let close_delay = record.as_ref().and_then(|record| record.close_delay);
        let rest_ms = rest_delay_of(provider, delay);
        let close_delay = close_delay_of(provider, close_delay);
        let disables_hoverable = self
            .disable_hoverable_popup
            .try_peek()
            .is_ok_and(|held| *held);
        let popup_close_delay = self.close_delay.try_peek().map(|held| *held);
        let popup_close_delay = popup_close_delay.unwrap_or_default();
        HoverSettings {
            mouse_only: true,
            rest_ms,
            close_delay,
            safe_polygon: !disables_hoverable,
            popup_close_delay,
            ..HoverSettings::default()
        }
    }

    fn trigger_with_dom_id(&self, dom_id: &str) -> Option<TriggerId> {
        let triggers = self.triggers.peek();
        let record = triggers.iter().find(|record| record.dom_id == dom_id);
        record.map(|record| record.id)
    }

    fn register_trigger(&self, record: TriggerRecord) {
        let id = record.id;
        let anchor = record.anchor;
        let is_disabled = record.disabled;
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
        if !is_disabled {
            link.hover.add_trigger(id, anchor);
        }
    }

    fn set_trigger_disabled(&self, id: TriggerId, is_disabled: bool) {
        let mut triggers = self.triggers;
        let anchor = triggers.try_write().ok().and_then(|mut triggers| {
            let record = triggers.iter_mut().find(|record| record.id == id)?;
            record.disabled = is_disabled;
            Some(record.anchor)
        });
        let Some(anchor) = anchor else {
            return;
        };
        let link = self.link.try_peek().ok().and_then(|held| *held);
        let Some(link) = link else {
            return;
        };
        if is_disabled {
            link.hover.remove_trigger(id);
            return;
        }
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
    }

    fn attach(&self, link: RootLink) {
        let mut held = self.link;
        held.set(Some(link));
        let triggers = self.triggers.try_peek().map(|triggers| triggers.clone());
        for record in triggers.unwrap_or_default() {
            link.focus.add_trigger(record.id, record.anchor);
            if !record.disabled {
                link.hover.add_trigger(record.id, record.anchor);
            }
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

fn rest_delay_of(provider: Option<ProviderContext>, delay: Option<u32>) -> u32 {
    let group_follows = provider.is_some_and(|provider| provider.is_following());
    if group_follows {
        return 0;
    }
    let provider_delay = provider.and_then(|provider| provider.delay);
    let chosen = delay.or(provider_delay);
    chosen.unwrap_or(OPEN_DELAY)
}

fn close_delay_of(provider: Option<ProviderContext>, close_delay: Option<u32>) -> u32 {
    if let Some(close_delay) = close_delay {
        return close_delay;
    }
    let group_delay = provider.and_then(|provider| provider.close_delay());
    group_delay.unwrap_or_default()
}

pub struct TooltipHandle<P> {
    store: TooltipStore,
    payload_type: PhantomData<fn() -> P>,
}

impl<P> Clone for TooltipHandle<P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<P> Copy for TooltipHandle<P> {}

impl<P> PartialEq for TooltipHandle<P> {
    fn eq(&self, other: &Self) -> bool {
        self.store == other.store
    }
}

impl<P: Any + Clone> TooltipHandle<P> {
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

    pub fn open(&self, trigger_id: &str) {
        let found = self.store.trigger_with_dom_id(trigger_id);
        let Some(trigger) = found else {
            return;
        };
        self.store
            .set_open(true, OpenChangeReason::ImperativeAction, Some(trigger));
    }
}

impl<P> From<TooltipHandle<P>> for TooltipStore {
    fn from(handle: TooltipHandle<P>) -> Self {
        handle.store
    }
}

pub fn use_tooltip_handle<P: Any + Clone>() -> TooltipHandle<P> {
    use_hook(|| TooltipHandle {
        store: TooltipStore::new(),
        payload_type: PhantomData,
    })
}

#[derive(Clone, Copy, PartialEq)]
struct ProviderContext {
    delay: Option<u32>,
    group: CopyValue<DelayGroup>,
    members: CopyValue<Vec<(MemberId, TooltipStore)>>,
    next_member: CopyValue<MemberId>,
    reset: CopyValue<u64>,
}

impl ProviderContext {
    fn is_following(&self) -> bool {
        let group = self.group.try_peek();
        group.is_ok_and(|group| group.active().is_some())
    }

    fn close_delay(&self) -> Option<u32> {
        let group = self.group.try_peek().ok()?;
        group.delay().close
    }

    fn join(&self, store: TooltipStore) -> MemberId {
        let mut next_member = self.next_member;
        let member = *next_member.peek();
        next_member.set(member + 1);
        let mut members = self.members;
        members.write().push((member, store));
        member
    }

    fn leave(&self, member: MemberId, was_open: bool) {
        let mut group = self.group;
        let actions = group
            .try_write()
            .map(|mut group| group.removed(member, was_open));
        let mut members = self.members;
        if let Ok(mut members) = members.try_write() {
            members.retain(|(id, _)| *id != member);
        }
        self.run(actions.unwrap_or_default());
    }

    fn follow(&self, member: MemberId, is_open: bool) {
        let mut group = self.group;
        let actions = group.try_write().map(|mut group| {
            if is_open {
                return group.opened(member);
            }
            group.closed(member)
        });
        self.run(actions.unwrap_or_default());
    }

    fn store_of(&self, member: MemberId) -> Option<TooltipStore> {
        let members = self.members.try_peek().ok()?;
        let entry = members.iter().find(|(id, _)| *id == member);
        entry.map(|(_, store)| *store)
    }

    fn run(&self, actions: Vec<GroupAction>) {
        for action in actions {
            match action {
                GroupAction::SetInstant(member, is_instant) => {
                    let store = self.store_of(member);
                    if let Some(store) = store {
                        set_if_changed(store.instant_phase, is_instant);
                    }
                }
                GroupAction::Close(member) => {
                    let store = self.store_of(member);
                    if let Some(store) = store {
                        store.set_open(false, OpenChangeReason::None, None);
                    }
                }
                GroupAction::StartReset(timeout_ms) => self.start_reset(timeout_ms),
                GroupAction::ClearReset => {
                    self.clear_reset();
                }
            }
        }
    }

    fn start_reset(&self, timeout_ms: u32) {
        let generation = self.clear_reset();
        let provider = *self;
        spawn_forever(async move {
            wait_ms(u64::from(timeout_ms)).await;
            let current = provider.reset.try_peek().map(|held| *held);
            let is_current = current.is_ok_and(|current| current == generation);
            if is_current {
                provider.reset_ended();
            }
        });
    }

    fn clear_reset(&self) -> u64 {
        let mut reset = self.reset;
        let next = reset.try_peek().map(|held| *held + 1).unwrap_or_default();
        let _ = reset.try_write().map(|mut held| *held = next);
        next
    }

    fn reset_ended(&self) {
        let closing = self.group.try_peek().ok().and_then(|group| group.active());
        let closing_store = closing.and_then(|member| self.store_of(member));
        let closing_is_open = closing_store.is_some_and(|store| store.is_open_now());
        let mut group = self.group;
        let actions = group
            .try_write()
            .map(|mut group| group.reset_ended(closing_is_open));
        self.run(actions.unwrap_or_default());
    }
}

#[component]
pub fn TooltipProvider(
    delay: Option<u32>,
    close_delay: Option<u32>,
    #[props(default = PROVIDER_TIMEOUT)] timeout: u32,
    children: Element,
) -> Element {
    let provider = use_hook(|| {
        let group_delay = GroupDelay {
            open: delay,
            close: close_delay,
        };
        let group = DelayGroup::new(group_delay, timeout);
        ProviderContext {
            delay,
            group: CopyValue::new(group),
            members: CopyValue::new(Vec::new()),
            next_member: CopyValue::new(1),
            reset: CopyValue::new(0),
        }
    });
    use_context_provider(|| provider);
    use_drop(move || {
        provider.clear_reset();
    });
    rsx! {
        {children}
    }
}

#[derive(Clone, Copy)]
struct TooltipContext {
    store: TooltipStore,
    transition: TransitionPresence,
}

impl TooltipContext {
    fn is_starting(&self) -> bool {
        let status = self.transition.status();
        status == Some(TransitionStatus::Starting)
    }

    fn is_ending(&self) -> bool {
        let status = self.transition.status();
        status == Some(TransitionStatus::Ending)
    }
}

fn use_tooltip() -> TooltipContext {
    let context = try_consume_context::<TooltipContext>();
    context.expect("a tooltip part is drawn inside TooltipRoot")
}

#[component]
pub fn TooltipRoot(
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    #[props(default)] disabled: bool,
    #[props(default)] disable_hoverable_popup: bool,
    #[props(into)] handle: Option<TooltipStore>,
    children: Element,
) -> Element {
    let provider = try_consume_context::<ProviderContext>();
    let own_store = use_hook(TooltipStore::new);
    let store = handle.unwrap_or(own_store);
    use_hook(move || {
        let mut internal_open = store.internal_open;
        internal_open.set(default_open);
    });
    let mut open_prop = store.open_prop;
    open_prop.set(open);
    let mut held_change = store.on_open_change;
    held_change.set(on_open_change);
    let mut held_hoverable = store.disable_hoverable_popup;
    held_hoverable.set(disable_hoverable_popup);
    set_if_changed(store.disabled, disabled);
    store.sync_open();
    let is_open = store.is_open();
    let transition = use_transition_status(is_open);
    let context = TooltipContext { store, transition };
    let is_closing = use_callback(move |()| context.is_ending());
    let settings_of =
        use_callback(move |trigger: Option<TriggerId>| store.hover_settings(provider, trigger));
    let hover_open = use_callback(move |trigger: TriggerId| {
        store.set_open(true, OpenChangeReason::TriggerHover, Some(trigger));
    });
    let hover_close = use_callback(move |()| {
        store.set_open(false, OpenChangeReason::TriggerHover, None);
    });
    let hover = use_hover_intent(HoverOptions {
        enabled: !disabled,
        settings: store.hover_settings(provider, None),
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
    let focus = use_focus_open(FocusOpenOptions {
        enabled: !disabled,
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
        escape_key: !disabled,
        outside_press: !disabled,
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    use_hook(move || store.attach(RootLink { hover, focus }));
    use_drop(move || store.detach());
    use_effect(use_reactive((&disabled,), move |(disabled,)| {
        let internal = store.internal_open.try_peek().is_ok_and(|open| *open);
        let prop = store.open_prop.try_peek().ok().and_then(|prop| *prop);
        let state = prop.unwrap_or(internal);
        if disabled && state {
            store.set_open(false, OpenChangeReason::Disabled, None);
        }
    }));
    let is_mounted = transition.is_mounted();
    use_effect(use_reactive((&is_mounted,), move |(is_mounted,)| {
        if !is_mounted {
            set_if_changed(store.active_trigger, None);
        }
    }));
    follow_group_instant(context);
    if let Some(provider) = provider {
        join_group(provider, store);
    }
    use_context_provider(|| context);
    rsx! {
        {children}
    }
}

fn follow_group_instant(context: TooltipContext) {
    let store = context.store;
    let layer = use_hook(|| CopyValue::new(GroupInstant::new()));
    use_effect(move || {
        let moment = GroupMoment {
            current: *store.instant_type.read(),
            is_ending: context.is_ending(),
            last_reason: *store.last_reason.read(),
            is_instant_phase: *store.instant_phase.read(),
        };
        let mut layer = layer;
        let next = layer.try_write().map(|mut layer| layer.follow(moment));
        let next = next.unwrap_or(moment.current);
        set_if_changed(store.instant_type, next);
    });
}

fn join_group(provider: ProviderContext, store: TooltipStore) {
    let member = use_hook(|| provider.join(store));
    let was_open = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let is_open = store.is_open();
        let mut was_open = was_open;
        let previous = *was_open.peek();
        if is_open == previous {
            return;
        }
        was_open.set(is_open);
        provider.follow(member, is_open);
    });
    use_drop(move || {
        let was_open = store.is_open_now();
        provider.leave(member, was_open);
    });
}

pub(crate) struct TriggerSettings {
    pub(crate) id: Option<String>,
    pub(crate) handle: Option<TooltipStore>,
    pub(crate) payload: Option<TooltipPayload>,
    pub(crate) disabled: Option<bool>,
    pub(crate) delay: Option<u32>,
    pub(crate) close_delay: Option<u32>,
    pub(crate) close_on_click: bool,
    pub(crate) onclick: Option<EventHandler<MouseEvent>>,
    pub(crate) onpointerdown: Option<EventHandler<PointerEvent>>,
}

pub(crate) struct TriggerWiring {
    pub(crate) dom_id: String,
    pub(crate) press: TriggerPress,
    pub(crate) trigger_attribute: Option<&'static str>,
    pub(crate) disabled_attribute: Option<&'static str>,
    pub(crate) is_open_here: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct TriggerPress {
    store: TooltipStore,
    id: TriggerId,
    close_on_click: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    onpointerdown: Option<EventHandler<PointerEvent>>,
}

impl TriggerPress {
    pub(crate) fn pointer_down(self, event: PointerEvent) {
        if let Some(onpointerdown) = self.onpointerdown {
            onpointerdown.call(event);
        }
        let store = self.store;
        let id = self.id;
        let close_on_click = self.close_on_click;
        let mut held_close = store.close_on_click;
        held_close.set(close_on_click);
        if !close_on_click {
            return;
        }
        let is_open = store.is_open_now();
        if !is_open {
            store.cancel_pending_open();
            return;
        }
        let active = store.active_trigger.try_peek().ok().and_then(|held| *held);
        let is_active = active == Some(id);
        if is_active {
            store.set_open(false, OpenChangeReason::TriggerPress, None);
        }
    }

    pub(crate) fn click(self, event: MouseEvent) {
        let store = self.store;
        let id = self.id;
        let close_on_click = self.close_on_click;
        if let Some(onclick) = self.onclick {
            onclick.call(event);
        }
        let is_open = store.is_open_now();
        let cancels = close_on_click && !is_open;
        if cancels {
            store.cancel_pending_open();
        }
        let closes_on_press = *store.close_on_click.peek();
        let active = store.active_trigger.try_peek().ok().and_then(|held| *held);
        let is_active = active == Some(id);
        let closes = closes_on_press && is_open && is_active;
        if closes {
            store.set_open(false, OpenChangeReason::TriggerPress, None);
        }
    }
}

pub(crate) fn use_trigger_wiring(settings: TriggerSettings, anchor: Anchor) -> TriggerWiring {
    let TriggerSettings {
        id: given_id,
        handle,
        payload,
        disabled,
        delay,
        close_delay,
        close_on_click,
        onclick,
        onpointerdown,
    } = settings;
    let root = try_consume_context::<TooltipContext>();
    let root_store = root.map(|root| root.store);
    let store = handle.or(root_store);
    let store = store.expect("a tooltip trigger is drawn inside TooltipRoot or given its handle");
    let id = use_hook(next_trigger_id);
    let generated_id = use_id();
    let dom_id = given_id.unwrap_or(generated_id);
    let root_disabled = *store.disabled.read();
    let is_disabled = disabled.unwrap_or(root_disabled);
    let is_open = store.is_open();
    let active = *store.active_trigger.read();
    let is_open_here = is_open && active == Some(id);
    let record = TriggerRecord {
        id,
        anchor,
        dom_id: dom_id.clone(),
        disabled: is_disabled,
        delay,
        close_delay,
        close_on_click,
        payload,
    };
    let mut registered = use_hook(|| CopyValue::new(false));
    let previous_disabled = use_hook(|| CopyValue::new(is_disabled));
    use_effect(move || {
        let is_registered = *registered.peek();
        if is_registered {
            return;
        }
        registered.set(true);
        store.register_trigger(record.clone());
    });
    let mut previous = previous_disabled;
    let was_disabled = *previous.peek();
    if was_disabled != is_disabled {
        previous.set(is_disabled);
        store.set_trigger_disabled(id, is_disabled);
    }
    use_drop(move || store.unregister_trigger(id));
    let press = TriggerPress {
        store,
        id,
        close_on_click,
        onclick,
        onpointerdown,
    };
    let trigger_attribute = presence_attribute(!is_disabled);
    let disabled_attribute = presence_attribute(is_disabled);
    TriggerWiring {
        dom_id,
        press,
        trigger_attribute,
        disabled_attribute,
        is_open_here,
    }
}

#[derive(Clone)]
pub struct TriggerRender {
    pub id: String,
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn TooltipTrigger(
    #[props(into)] class: Option<String>,
    #[props(into)] id: Option<String>,
    #[props(into)] handle: Option<TooltipStore>,
    #[props(into)] payload: Option<TooltipPayload>,
    disabled: Option<bool>,
    #[props(default)] button_disabled: bool,
    #[props(default)] focusable_when_disabled: bool,
    #[props(default)] plain: bool,
    delay: Option<u32>,
    close_delay: Option<u32>,
    #[props(default = true)] close_on_click: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    onpointerdown: Option<EventHandler<PointerEvent>>,
    render: Option<Callback<TriggerRender, Element>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let anchor = use_anchor();
    let settings = TriggerSettings {
        id,
        handle,
        payload,
        disabled,
        delay,
        close_delay,
        close_on_click,
        onclick,
        onpointerdown,
    };
    let TriggerWiring {
        dom_id,
        press,
        trigger_attribute,
        disabled_attribute,
        is_open_here,
    } = use_trigger_wiring(settings, anchor);
    let pointer_down = move |event: PointerEvent| press.pointer_down(event);
    let click = move |event: MouseEvent| press.click(event);
    let popup_open = open_attribute(is_open_here);
    let mut attributes = attributes;
    attributes.push(Attribute::new(
        "data-ndekoui-anchor",
        anchor.mark(),
        None,
        false,
    ));
    attributes.push(Attribute::new(
        "data-base-ui-tooltip-trigger",
        trigger_attribute,
        None,
        false,
    ));
    attributes.push(Attribute::new(
        "data-trigger-disabled",
        disabled_attribute,
        None,
        false,
    ));
    attributes.push(Attribute::new("data-popup-open", popup_open, None, false));
    if let Some(render) = render {
        attributes.push(dioxus_elements::events::onclick(click));
        attributes.push(dioxus_elements::events::onpointerdown(pointer_down));
        attributes.push(dioxus_elements::events::onmounted(
            move |event: MountedEvent| anchor.on_mounted(event),
        ));
        return render.call(TriggerRender {
            id: dom_id,
            attributes,
            children,
        });
    }
    attributes.push(Attribute::new("id", dom_id, None, false));
    if plain {
        return rsx! {
            button {
                r#type: "button",
                class,
                onclick: click,
                onpointerdown: pointer_down,
                onmounted: move |event| anchor.on_mounted(event),
                ..attributes,
                {children}
            }
        };
    }
    rsx! {
        Button {
            class,
            disabled: button_disabled,
            focusable_when_disabled,
            onclick: click,
            onpointerdown: pointer_down,
            onmounted: move |event| anchor.on_mounted(event),
            attributes,
            {children}
        }
    }
}

fn presence_attribute(is_set: bool) -> Option<&'static str> {
    is_set.then_some(PRESENT)
}

#[component]
pub fn TooltipPortal(children: Element) -> Element {
    let context = use_tooltip();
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
    context.expect("a tooltip popup or arrow is drawn inside TooltipPositioner")
}

#[component]
pub fn TooltipPositioner(
    #[props(default = Side::Top)] side: Side,
    #[props(default)] side_offset: f64,
    #[props(default = Align::Center)] align: Align,
    #[props(default)] align_offset: f64,
    #[props(default = DEFAULT_COLLISION_PADDING)] collision_padding: f64,
    #[props(default = DEFAULT_ARROW_PADDING)] arrow_padding: f64,
    #[props(default)] sticky: bool,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let context = use_tooltip();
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
    let disables_hoverable = *store.disable_hoverable_popup.read();
    let is_inert = !is_open || disables_hoverable;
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

fn instant_name(store: TooltipStore) -> Option<&'static str> {
    let instant_type = *store.instant_type.read();
    instant_type.map(InstantType::as_str)
}

#[component]
pub fn TooltipPopup(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_tooltip();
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
pub fn TooltipArrow(#[props(into)] class: Option<String>, children: Element) -> Element {
    let context = use_tooltip();
    let store = context.store;
    let anchored = use_positioner().anchored;
    let is_open = store.is_open();
    let uncentered = presence_attribute(anchored.arrow_uncentered());
    let instant = instant_name(store);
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
            "data-instant": instant,
            {children}
        }
    }
}
