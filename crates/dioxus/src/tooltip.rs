//! Base UI 1.9.0's Tooltip for Dioxus: a provider that lets tooltips follow
//! one another at once, a root that holds the open state, triggers that
//! open it on hover and on keyboard focus, a portal, a positioner, a popup
//! and an arrow, drawn with Base UI's attributes.
//!
//! ```ignore
//! rsx! {
//!     TooltipProvider {
//!         TooltipRoot {
//!             TooltipTrigger { "Publish" }
//!             TooltipPortal {
//!                 TooltipPositioner { side: Side::Top, side_offset: 8.0,
//!                     TooltipPopup { "Anyone with the link can view it" TooltipArrow {} }
//!                 }
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! Several triggers share one tooltip through a [`TooltipHandle`]: the
//! triggers may sit outside the root, each hands the tooltip its payload,
//! and the popup glides from one to the next. The popup enters with
//! `data-starting-style`, leaves with `data-ending-style`, and says in
//! `data-instant` when it shows or hides at once.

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

/// Milliseconds a pointer rests on a trigger before its tooltip opens,
/// as Base UI's `OPEN_DELAY`.
pub const OPEN_DELAY: u32 = 600;

/// Milliseconds after a tooltip of a provider closes during which the next
/// one opens at once, as Base UI's provider `timeout`.
pub const PROVIDER_TIMEOUT: u32 = 400;

const PRESENT: &str = "";
const PRESENTATION: &str = "presentation";
const TRUE: &str = "true";
const POPUP_TAB_INDEX: &str = "-1";
/// The value that turns off the pointer or the transitions.
const NONE: &str = "none";
const DEFAULT_COLLISION_PADDING: f64 = 5.0;
const DEFAULT_ARROW_PADDING: f64 = 5.0;

/// The number of the next trigger, unique in the page.
static NEXT_TRIGGER: AtomicU32 = AtomicU32::new(1);

fn next_trigger_id() -> TriggerId {
    NEXT_TRIGGER.fetch_add(1, Ordering::Relaxed)
}

/// What a trigger hands its tooltip when it opens it, read back with
/// [`TooltipHandle::payload`].
#[derive(Clone)]
pub struct TooltipPayload(Arc<dyn Any + Send + Sync>);

impl TooltipPayload {
    /// A payload holding `value`.
    pub fn new<T: Any + Send + Sync>(value: T) -> Self {
        Self(Arc::new(value))
    }

    /// The value, when it is a `T`.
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

/// A trigger as its tooltip knows it.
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

/// The hover and the focus of the root a store is attached to.
#[derive(Clone, Copy, PartialEq)]
struct RootLink {
    hover: Hover,
    focus: FocusOpening,
}

/// The state of one tooltip, which its root, its triggers and its popup
/// share, as Base UI's `TooltipStore`. A [`TooltipHandle`] holds one, so
/// that triggers drawn outside the root reach it. It is made in a hook.
#[derive(Clone, Copy, PartialEq)]
pub struct TooltipStore {
    /// Whether the tooltip is open as its parts draw it.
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
    /// The id of the positioner, while it is in the page.
    positioner_id: Signal<Option<String>>,
    link: CopyValue<Option<RootLink>>,
}

impl TooltipStore {
    /// A closed tooltip without triggers. Call it in a hook.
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

    /// Whether the tooltip is open, as its parts draw it: never while
    /// disabled.
    pub fn is_open(&self) -> bool {
        *self.open.read()
    }

    fn is_open_now(&self) -> bool {
        let open = self.open.try_peek();
        open.is_ok_and(|open| *open)
    }

    /// Draws the open state again from the root's `open` prop, the state
    /// and `disabled`.
    fn sync_open(&self) {
        let prop = self.open_prop.try_peek().ok().and_then(|prop| *prop);
        let internal = self.internal_open.try_peek().is_ok_and(|open| *open);
        let state = prop.unwrap_or(internal);
        let is_disabled = self.disabled.try_peek().is_ok_and(|disabled| *disabled);
        let next = state && !is_disabled;
        set_if_changed(self.open, next);
    }

    /// Opens or closes the tooltip for `reason`, from `trigger` when one
    /// opens it, as Base UI's `store.setOpen`: the root's `on_open_change`
    /// hears it first, then the focus, then the state changes, then the
    /// hover.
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

    /// Clears a hover's pending open without changing the state, as Base
    /// UI's `cancelPendingOpen` after a press on a trigger.
    fn cancel_pending_open(&self) {
        let link = self.link.try_peek().ok().and_then(|held| *held);
        let Some(link) = link else {
            return;
        };
        link.focus.open_changed(OpenChangeReason::TriggerPress);
        link.hover.closed(false);
    }

    /// Takes the payload and the close settings of the trigger that opens
    /// the tooltip, as Base UI's `useTriggerDataForwarding`.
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

    /// The anchor of the trigger that opened the tooltip, tracked.
    fn active_anchor(&self) -> Option<Anchor> {
        let active = (*self.active_trigger.read())?;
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

    /// The hover's settings for `trigger`, the one the pointer entered
    /// last, as Base UI's tooltip trigger reads its `restMs` and `delay`
    /// functions.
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

    /// The trigger whose element has the id `dom_id`.
    fn trigger_with_dom_id(&self, dom_id: &str) -> Option<TriggerId> {
        let triggers = self.triggers.peek();
        let record = triggers.iter().find(|record| record.dom_id == dom_id);
        record.map(|record| record.id)
    }

    /// A trigger is in the page.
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

    /// A trigger's own `disabled` changed.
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

    /// A trigger left the page.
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

    /// A root takes the store: its hover and focus learn the triggers.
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

/// What opened the popup, as the hover reads Base UI's `openEvent`.
fn opened_with_of(reason: OpenChangeReason) -> OpenedWith {
    match reason {
        OpenChangeReason::TriggerHover => OpenedWith::Hover,
        OpenChangeReason::TriggerPress => OpenedWith::Press,
        _ => OpenedWith::Other,
    }
}

/// A tooltip trigger's rest delay: none while the provider's group follows
/// a tooltip, else the trigger's, the provider's or [`OPEN_DELAY`].
fn rest_delay_of(provider: Option<ProviderContext>, delay: Option<u32>) -> u32 {
    let group_follows = provider.is_some_and(|provider| provider.is_following());
    if group_follows {
        return 0;
    }
    let provider_delay = provider.and_then(|provider| provider.delay);
    let chosen = delay.or(provider_delay);
    chosen.unwrap_or(OPEN_DELAY)
}

/// A tooltip trigger's close delay: its own, else the provider's group's.
fn close_delay_of(provider: Option<ProviderContext>, close_delay: Option<u32>) -> u32 {
    if let Some(close_delay) = close_delay {
        return close_delay;
    }
    let group_delay = provider.and_then(|provider| provider.close_delay());
    group_delay.unwrap_or_default()
}

/// A tooltip whose triggers may sit outside its root, as Base UI's
/// `Tooltip.createHandle()`: give it to the root and to each trigger, and
/// read the payload of the trigger that opened it. Make it with
/// [`use_tooltip_handle`].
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
    /// The payload of the trigger that opened the tooltip, tracked.
    pub fn payload(&self) -> Option<P> {
        let payload = self.store.payload.read();
        let payload = payload.as_ref()?;
        payload.get::<P>()
    }

    /// Whether the tooltip is open, tracked.
    pub fn is_open(&self) -> bool {
        self.store.is_open()
    }

    /// Closes the tooltip.
    pub fn close(&self) {
        self.store
            .set_open(false, OpenChangeReason::ImperativeAction, None);
    }

    /// Opens the tooltip from the trigger whose element has the id
    /// `trigger_id`, as Base UI's `handle.open(triggerId)`. Nothing opens
    /// while no such trigger is in the page.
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

/// A handle for one tooltip, kept for the life of the component that calls
/// it.
pub fn use_tooltip_handle<P: Any + Clone>() -> TooltipHandle<P> {
    use_hook(|| TooltipHandle {
        store: TooltipStore::new(),
        payload_type: PhantomData,
    })
}

/// The tooltips a provider groups.
#[derive(Clone, Copy, PartialEq)]
struct ProviderContext {
    delay: Option<u32>,
    group: CopyValue<DelayGroup>,
    members: CopyValue<Vec<(MemberId, TooltipStore)>>,
    next_member: CopyValue<MemberId>,
    /// Counts each start and stop of the reset timer, so a stopped one
    /// ends without effect.
    reset: CopyValue<u64>,
}

impl ProviderContext {
    /// Whether the group follows a tooltip, so the next opens at once.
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

    /// A member opened or closed.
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

    /// Stops a running reset timer, and gives the generation the next one
    /// carries.
    fn clear_reset(&self) -> u64 {
        let mut reset = self.reset;
        let next = reset.try_peek().map(|held| *held + 1).unwrap_or_default();
        let _ = reset.try_write().map(|mut held| *held = next);
        next
    }

    /// The reset timer ended: the group forgets its tooltip unless it is
    /// open again.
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

/// Groups the tooltips inside it, as Base UI's `Tooltip.Provider`: once
/// one is open, the next opens at once.
#[component]
pub fn TooltipProvider(
    /// Milliseconds a pointer rests on a trigger before its tooltip opens.
    delay: Option<u32>,
    /// Milliseconds before a tooltip closes once the pointer leaves.
    close_delay: Option<u32>,
    /// Milliseconds after a tooltip closes during which the next opens at
    /// once.
    #[props(default = PROVIDER_TIMEOUT)]
    timeout: u32,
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

/// The state every part inside one root reads.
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

/// The root of the part, which must be drawn inside one.
fn use_tooltip() -> TooltipContext {
    let context = try_consume_context::<TooltipContext>();
    context.expect("a tooltip part is drawn inside TooltipRoot")
}

/// Groups the parts of a tooltip, as Base UI's `Tooltip.Root`. It draws
/// no element.
#[component]
pub fn TooltipRoot(
    /// Whether the tooltip is open, for a tooltip the caller controls.
    open: Option<bool>,
    /// Whether the tooltip starts open, for a tooltip it controls itself.
    #[props(default)]
    default_open: bool,
    /// Runs when the tooltip opens or closes, with the reason.
    on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    /// Whether nothing opens the tooltip.
    #[props(default)]
    disabled: bool,
    /// Whether the tooltip closes as the pointer leaves its trigger, even
    /// toward the popup.
    #[props(default)]
    disable_hoverable_popup: bool,
    /// The handle the triggers outside the root share.
    #[props(into)]
    handle: Option<TooltipStore>,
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
    // Once the popup has left the page, no trigger owns it.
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

/// Lays `delay` over the instant type while the provider's group moves
/// from one tooltip to the next, as Base UI's tooltip root does.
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

/// Makes the tooltip a member of its provider's group.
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

/// What one trigger of the tooltip needs to settle when it is drawn.
pub(crate) struct TriggerSettings {
    /// The element's id, else a generated one.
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

/// What the button of a trigger carries: its `id`, its presses and its
/// attributes, so a button drawn by another part, such as a menu's
/// trigger, can be the trigger, as Base UI's `render` hands them over.
pub(crate) struct TriggerWiring {
    pub(crate) dom_id: String,
    pub(crate) press: TriggerPress,
    pub(crate) trigger_attribute: Option<&'static str>,
    pub(crate) disabled_attribute: Option<&'static str>,
    /// Whether the tooltip is open from this trigger.
    pub(crate) is_open_here: bool,
}

/// The presses of one trigger, as its button hears them.
#[derive(Clone, Copy)]
pub(crate) struct TriggerPress {
    store: TooltipStore,
    id: TriggerId,
    close_on_click: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    onpointerdown: Option<EventHandler<PointerEvent>>,
}

impl TriggerPress {
    /// A `pointerdown` on the trigger, after its own `onpointerdown`: a
    /// press closes the tooltip it opened, or stops the one about to open.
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

    /// A `click` on the trigger, after its own `onclick`.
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
        // Base UI's dismiss closes on the trigger's click too, which is how
        // Enter and Space close a tooltip opened on focus.
        let closes_on_press = *store.close_on_click.peek();
        let active = store.active_trigger.try_peek().ok().and_then(|held| *held);
        let is_active = active == Some(id);
        let closes = closes_on_press && is_open && is_active;
        if closes {
            store.set_open(false, OpenChangeReason::TriggerPress, None);
        }
    }
}

/// Registers a trigger, whose button carries `anchor`'s mark, with the
/// tooltip, and gives what its button carries.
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
    // Effects run once the page has the render, and never on the server.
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

/// What a trigger drawn as another part's element carries, as Base UI's
/// `render` hands it over: the element takes the id and the attributes,
/// its listeners among them, the children inside.
#[derive(Clone)]
pub struct TriggerRender {
    /// The element's id, which the tooltip finds it by.
    pub id: String,
    /// The trigger's attributes and listeners, the caller's included.
    pub attributes: Vec<Attribute>,
    /// The trigger's children.
    pub children: Element,
}

/// A button that opens the tooltip on hover and on keyboard focus, as Base
/// UI's `Tooltip.Trigger`.
#[component]
pub fn TooltipTrigger(
    /// The button's classes.
    #[props(into)]
    class: Option<String>,
    /// The element's id, else a generated one.
    #[props(into)]
    id: Option<String>,
    /// The handle of a tooltip whose root is elsewhere.
    #[props(into)]
    handle: Option<TooltipStore>,
    /// What the trigger hands the tooltip when it opens it.
    #[props(into)]
    payload: Option<TooltipPayload>,
    /// Whether this trigger opens nothing; the root's `disabled` otherwise.
    disabled: Option<bool>,
    /// Whether the button itself is disabled, as a render `Button`'s
    /// `disabled`: it blocks presses but leaves the tooltip opening.
    #[props(default)]
    button_disabled: bool,
    /// Whether the disabled button stays in the tab order, as a render
    /// `Button`'s `focusableWhenDisabled`.
    #[props(default)]
    focusable_when_disabled: bool,
    /// Whether the trigger is a plain `<button type="button">`, as a render
    /// `<button>` in React: no `tabindex` and none of Base UI's button
    /// attributes. `button_disabled` and `focusable_when_disabled` do
    /// nothing then.
    #[props(default)]
    plain: bool,
    /// Milliseconds the pointer rests on this trigger before it opens.
    delay: Option<u32>,
    /// Milliseconds before the tooltip closes once the pointer leaves.
    close_delay: Option<u32>,
    /// Whether a press on the trigger closes the tooltip.
    #[props(default = true)]
    close_on_click: bool,
    /// Runs on `click`, before the tooltip hears it.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Runs on `pointerdown`, before the tooltip hears it.
    onpointerdown: Option<EventHandler<PointerEvent>>,
    /// Draws the trigger as another part's element, as Base UI's `render`:
    /// it gets what the element carries. The trigger's classes and
    /// button settings do nothing then.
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

/// Draws its children in a portal while the tooltip is in the page, as
/// Base UI's `Tooltip.Portal`.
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

/// The placement the popup and the arrow read.
#[derive(Clone, Copy, PartialEq)]
struct PositionerContext {
    anchored: AnchorPosition,
}

fn use_positioner() -> PositionerContext {
    let context = try_consume_context::<PositionerContext>();
    context.expect("a tooltip popup or arrow is drawn inside TooltipPositioner")
}

/// Places the popup against the trigger that opened it, as Base UI's
/// `Tooltip.Positioner`.
#[component]
pub fn TooltipPositioner(
    /// The side of the trigger the popup takes.
    #[props(default = Side::Top)]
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
    /// Pixels the popup keeps from the edges of the page.
    #[props(default = DEFAULT_COLLISION_PADDING)]
    collision_padding: f64,
    /// Pixels the arrow keeps from the popup's corners.
    #[props(default = DEFAULT_ARROW_PADDING)]
    arrow_padding: f64,
    /// Whether the popup stays in view while its trigger scrolls out.
    #[props(default)]
    sticky: bool,
    /// The positioner's classes.
    #[props(into)]
    class: Option<String>,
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

/// The container of the tooltip's contents, as Base UI's `Tooltip.Popup`.
#[component]
pub fn TooltipPopup(
    /// The popup's classes.
    #[props(into)]
    class: Option<String>,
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

/// An arrow that points from the popup to its trigger, as Base UI's
/// `Tooltip.Arrow`.
#[component]
pub fn TooltipArrow(
    /// The arrow's classes.
    #[props(into)]
    class: Option<String>,
    children: Element,
) -> Element {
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
