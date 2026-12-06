//! Base UI 1.9.0's Tooltip for Leptos: a provider that lets tooltips follow
//! one another at once, a root that holds the open state, triggers that
//! open it on hover and on keyboard focus, a portal, a positioner, a popup
//! and an arrow, drawn with Base UI's attributes.
//!
//! ```ignore
//! view! {
//!     <TooltipProvider>
//!         <TooltipRoot>
//!             <TooltipTrigger>"Publish"</TooltipTrigger>
//!             <TooltipPortal>
//!                 <TooltipPositioner side=Side::Top side_offset=8.0>
//!                     <TooltipPopup>"Anyone with the link can view it"<TooltipArrow /></TooltipPopup>
//!                 </TooltipPositioner>
//!             </TooltipPortal>
//!         </TooltipRoot>
//!     </TooltipProvider>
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
use std::time::Duration;

use leptos::context::Provider;
use leptos::either::EitherOf3;
use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use ndekoui_core::hover_intent::{DelayGroup, GroupAction, GroupDelay, MemberId};
use ndekoui_core::instant_type::{GroupInstant, GroupMoment, after_open_change};
use ndekoui_core::popup::{closed_attribute, open_attribute};
use ndekoui_core::position::{PositionerOptions, Sides};
use web_sys::{Element, EventTarget};

pub use ndekoui_core::hover_intent::TriggerId;
pub use ndekoui_core::instant_type::InstantType;
pub use ndekoui_core::popup::OpenChangeReason;
pub use ndekoui_core::position::{Align, Side};

use crate::button::Button;
use crate::dismiss::{DismissOptions, use_dismiss};
use crate::focus_open::{FocusOpenOptions, FocusOpening, use_focus_open};
use crate::hover_intent::{Hover, HoverOptions, HoverSettings, OpenedWith, use_hover_intent};
use crate::id::use_id;
use crate::listener::{BUBBLE, Listener};
use crate::motion::{TransitionPresence, TransitionStatus, use_transition_status};
use crate::portal::Portal;
use crate::position::{AnchorPosition, use_anchor_position};

/// Milliseconds a pointer rests on a trigger before its tooltip opens,
/// when neither the trigger nor a provider says otherwise (`OPEN_DELAY`).
pub const OPEN_DELAY: u32 = 600;

/// Milliseconds after a tooltip of a provider closes during which the next
/// one opens at once.
pub const PROVIDER_TIMEOUT: u32 = 400;

const PRESENT: &str = "";
const PRESENTATION: &str = "presentation";
const TRUE: &str = "true";
const POPUP_TAB_INDEX: &str = "-1";
const INERT_STYLE: &str = " pointer-events: none;";
const NO_TRANSITION_STYLE: &str = " transition: none;";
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
struct TriggerRecord {
    id: TriggerId,
    element: Element,
    disabled: bool,
    delay: Option<u32>,
    close_delay: Option<u32>,
    close_on_click: bool,
    payload: Option<TooltipPayload>,
}

/// The hover and the focus of the root a store is attached to.
#[derive(Clone, Copy)]
struct RootLink {
    hover: Hover,
    focus: FocusOpening,
}

/// The state of one tooltip, which its root, its triggers and its popup
/// share, as Base UI's `TooltipStore`. A [`TooltipHandle`] holds one, so
/// that triggers drawn outside the root reach it.
#[derive(Clone, Copy)]
pub struct TooltipStore {
    internal_open: RwSignal<bool>,
    open_prop: RwSignal<Option<bool>>,
    on_open_change: StoredValue<Option<Callback<(bool, OpenChangeReason)>>>,
    disabled: RwSignal<bool>,
    disable_hoverable_popup: RwSignal<bool>,
    active_trigger: RwSignal<Option<TriggerId>>,
    /// The trigger the pointer entered last, whose delays the hover reads.
    hovered_trigger: StoredValue<Option<TriggerId>>,
    payload: RwSignal<Option<TooltipPayload>>,
    close_on_click: StoredValue<bool>,
    close_delay: RwSignal<u32>,
    instant_type: RwSignal<Option<InstantType>>,
    instant_phase: RwSignal<bool>,
    last_reason: RwSignal<Option<OpenChangeReason>>,
    triggers: StoredValue<Vec<TriggerRecord>, LocalStorage>,
    positioner: RwSignal<Option<Element>, LocalStorage>,
    link: StoredValue<Option<RootLink>, LocalStorage>,
}

impl TooltipStore {
    /// A closed tooltip without triggers.
    fn new() -> Self {
        Self {
            internal_open: RwSignal::new(false),
            open_prop: RwSignal::new(None),
            on_open_change: StoredValue::new(None),
            disabled: RwSignal::new(false),
            disable_hoverable_popup: RwSignal::new(false),
            active_trigger: RwSignal::new(None),
            hovered_trigger: StoredValue::new(None),
            payload: RwSignal::new(None),
            close_on_click: StoredValue::new(true),
            close_delay: RwSignal::new(0),
            instant_type: RwSignal::new(None),
            instant_phase: RwSignal::new(false),
            last_reason: RwSignal::new(None),
            triggers: StoredValue::new_local(Vec::new()),
            positioner: RwSignal::new_local(None),
            link: StoredValue::new_local(None),
        }
    }

    /// Whether the tooltip is open, as its parts draw it: never while
    /// disabled.
    pub fn is_open(&self) -> bool {
        let is_disabled = self.disabled.get();
        let state = self.open_state();
        !is_disabled && state
    }

    fn is_open_untracked(&self) -> bool {
        let is_disabled = self.disabled.try_get_untracked().unwrap_or_default();
        let state = self.open_state_untracked();
        !is_disabled && state
    }

    /// The open state, the root's `open` prop first.
    fn open_state(&self) -> bool {
        let prop = self.open_prop.get();
        let internal = self.internal_open.get();
        prop.unwrap_or(internal)
    }

    fn open_state_untracked(&self) -> bool {
        let prop = self.open_prop.try_get_untracked().flatten();
        let internal = self.internal_open.try_get_untracked().unwrap_or_default();
        prop.unwrap_or(internal)
    }

    /// Opens or closes the tooltip for `reason`, from `trigger` when one
    /// opens it, as Base UI's `store.setOpen`: the root's `on_open_change`
    /// hears it first, then the hover and the focus, then the state
    /// changes.
    pub fn set_open(&self, next: bool, reason: OpenChangeReason, trigger: Option<TriggerId>) {
        let on_open_change = self.on_open_change.try_get_value().flatten();
        if let Some(on_open_change) = on_open_change {
            on_open_change.run((next, reason));
        }
        let link = self.link.try_get_value().flatten();
        if let Some(link) = link {
            link.focus.open_changed(reason);
        }
        let current = self.instant_type.try_get_untracked().flatten();
        let instant_type = after_open_change(current, next, reason);
        let has_trigger = trigger.is_some();
        if has_trigger || next {
            self.active_trigger.try_set(trigger);
            self.forward_trigger(trigger);
        }
        self.instant_type.try_set(instant_type);
        self.last_reason.try_set(Some(reason));
        self.internal_open.try_set(next);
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
        let link = self.link.try_get_value().flatten();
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
            self.payload.try_set(None);
            return;
        };
        let forwarded = self.triggers.try_with_value(|triggers| {
            let record = triggers.iter().find(|record| record.id == trigger);
            record.map(|record| {
                let payload = record.payload.clone();
                let close_delay = record.close_delay.unwrap_or_default();
                (payload, close_delay, record.close_on_click)
            })
        });
        let Some(Some((payload, close_delay, close_on_click))) = forwarded else {
            return;
        };
        self.payload.try_set(payload);
        self.close_delay.try_set(close_delay);
        self.close_on_click.try_set_value(close_on_click);
    }

    /// The element of the trigger that opened the tooltip.
    fn active_element(&self) -> Option<Element> {
        let active = self.active_trigger.get()?;
        self.element_of(active)
    }

    /// The trigger whose element has the id `dom_id`.
    fn trigger_with_dom_id(&self, dom_id: &str) -> Option<TriggerId> {
        let found = self.triggers.try_with_value(|triggers| {
            let record = triggers.iter().find(|record| record.element.id() == dom_id);
            record.map(|record| record.id)
        });
        found.flatten()
    }

    fn element_of(&self, id: TriggerId) -> Option<Element> {
        let found = self.triggers.try_with_value(|triggers| {
            let record = triggers.iter().find(|record| record.id == id);
            record.map(|record| record.element.clone())
        });
        found.flatten()
    }

    /// Whether `element` is one of the triggers or inside one.
    fn holds_trigger(&self, element: &Element) -> bool {
        let found = self.triggers.try_with_value(|triggers| {
            triggers
                .iter()
                .any(|record| record.element.contains(Some(element.as_ref())))
        });
        found.unwrap_or_default()
    }

    /// The hover's settings for the trigger the pointer entered last, as
    /// Base UI's tooltip trigger reads its `restMs` and `delay` functions.
    fn hover_settings(&self, provider: Option<ProviderContext>) -> HoverSettings {
        let hovered = self.hovered_trigger.try_get_value().flatten();
        let active = self.active_trigger.try_get_untracked().flatten();
        let trigger = hovered.or(active);
        let delays = self.triggers.try_with_value(|triggers| {
            let record = triggers.iter().find(|record| Some(record.id) == trigger);
            record.map(|record| (record.delay, record.close_delay))
        });
        let (delay, close_delay) = delays.flatten().unwrap_or_default();
        let rest_ms = rest_delay_of(provider, delay);
        let close_delay = close_delay_of(provider, close_delay);
        let disables_hoverable = self
            .disable_hoverable_popup
            .try_get_untracked()
            .unwrap_or_default();
        let popup_close_delay = self.close_delay.try_get_untracked().unwrap_or_default();
        HoverSettings {
            mouse_only: true,
            rest_ms,
            close_delay,
            safe_polygon: !disables_hoverable,
            popup_close_delay,
            ..HoverSettings::default()
        }
    }

    /// A trigger is in the page.
    fn register_trigger(&self, record: TriggerRecord) {
        let id = record.id;
        let element = record.element.clone();
        let is_disabled = record.disabled;
        let _ = self.triggers.try_update_value(|triggers| {
            triggers.retain(|existing| existing.id != id);
            triggers.push(record);
        });
        let link = self.link.try_get_value().flatten();
        let Some(link) = link else {
            return;
        };
        link.focus.add_trigger(id, element.clone());
        if !is_disabled {
            link.hover.add_trigger(id, element);
        }
    }

    /// A trigger's own `disabled` changed.
    fn set_trigger_disabled(&self, id: TriggerId, is_disabled: bool) {
        let element = self.triggers.try_update_value(|triggers| {
            let record = triggers.iter_mut().find(|record| record.id == id)?;
            record.disabled = is_disabled;
            Some(record.element.clone())
        });
        let Some(Some(element)) = element else {
            return;
        };
        let link = self.link.try_get_value().flatten();
        let Some(link) = link else {
            return;
        };
        if is_disabled {
            link.hover.remove_trigger(id);
            return;
        }
        link.hover.add_trigger(id, element);
    }

    /// A trigger left the page.
    fn unregister_trigger(&self, id: TriggerId) {
        let removed = self.triggers.try_update_value(|triggers| {
            let index = triggers.iter().position(|record| record.id == id);
            index.map(|index| triggers.remove(index))
        });
        drop(removed);
        let link = self.link.try_get_value().flatten();
        if let Some(link) = link {
            link.hover.remove_trigger(id);
            link.focus.remove_trigger(id);
        }
        let hovered = self.hovered_trigger.try_get_value().flatten();
        if hovered == Some(id) {
            self.hovered_trigger.try_set_value(None);
        }
    }

    /// A root takes the store: its hover and focus learn the triggers.
    fn attach(&self, link: RootLink) {
        self.link.try_set_value(Some(link));
        let triggers = self.triggers.try_with_value(|triggers| {
            let entries = triggers.iter();
            let entries =
                entries.map(|record| (record.id, record.element.clone(), record.disabled));
            entries.collect::<Vec<_>>()
        });
        for (id, element, is_disabled) in triggers.unwrap_or_default() {
            link.focus.add_trigger(id, element.clone());
            if !is_disabled {
                link.hover.add_trigger(id, element);
            }
        }
    }

    fn detach(&self) {
        self.link.try_set_value(None);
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
/// read the payload of the trigger that opened it.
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

impl<P: Any + Clone> TooltipHandle<P> {
    /// A handle for one tooltip, made where its root and triggers are
    /// drawn.
    pub fn new() -> Self {
        Self {
            store: TooltipStore::new(),
            payload_type: PhantomData,
        }
    }

    /// The payload of the trigger that opened the tooltip, tracked.
    pub fn payload(&self) -> Option<P> {
        let payload = self.store.payload.get()?;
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

impl<P: Any + Clone> Default for TooltipHandle<P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<P> From<TooltipHandle<P>> for TooltipStore {
    fn from(handle: TooltipHandle<P>) -> Self {
        handle.store
    }
}

/// The tooltips a provider groups.
#[derive(Clone, Copy)]
struct ProviderContext {
    delay: Option<u32>,
    group: StoredValue<DelayGroup>,
    members: StoredValue<Vec<(MemberId, TooltipStore)>>,
    next_member: StoredValue<MemberId>,
    reset: StoredValue<Option<TimeoutHandle>, LocalStorage>,
}

impl ProviderContext {
    /// Whether the group follows a tooltip, so the next opens at once.
    fn is_following(&self) -> bool {
        let active = self.group.try_with_value(DelayGroup::active);
        active.flatten().is_some()
    }

    fn close_delay(&self) -> Option<u32> {
        let delay = self.group.try_with_value(DelayGroup::delay);
        delay.and_then(|delay| delay.close)
    }

    fn join(&self, store: TooltipStore) -> MemberId {
        let member = self.next_member.get_value();
        self.next_member.set_value(member + 1);
        self.members.update_value(|members| {
            members.push((member, store));
        });
        member
    }

    fn leave(&self, member: MemberId, was_open: bool) {
        let actions = self
            .group
            .try_update_value(|group| group.removed(member, was_open));
        let _ = self.members.try_update_value(|members| {
            members.retain(|(id, _)| *id != member);
        });
        self.run(actions.unwrap_or_default());
    }

    /// A member opened or closed.
    fn follow(&self, member: MemberId, is_open: bool) {
        let actions = self.group.try_update_value(|group| {
            if is_open {
                return group.opened(member);
            }
            group.closed(member)
        });
        self.run(actions.unwrap_or_default());
    }

    fn store_of(&self, member: MemberId) -> Option<TooltipStore> {
        let found = self.members.try_with_value(|members| {
            let entry = members.iter().find(|(id, _)| *id == member);
            entry.map(|(_, store)| *store)
        });
        found.flatten()
    }

    fn run(&self, actions: Vec<GroupAction>) {
        for action in actions {
            match action {
                GroupAction::SetInstant(member, is_instant) => {
                    let store = self.store_of(member);
                    if let Some(store) = store {
                        store.instant_phase.try_set(is_instant);
                    }
                }
                GroupAction::Close(member) => {
                    let store = self.store_of(member);
                    if let Some(store) = store {
                        store.set_open(false, OpenChangeReason::None, None);
                    }
                }
                GroupAction::StartReset(timeout_ms) => self.start_reset(timeout_ms),
                GroupAction::ClearReset => self.clear_reset(),
            }
        }
    }

    fn start_reset(&self, timeout_ms: u32) {
        self.clear_reset();
        let provider = *self;
        let duration = Duration::from_millis(u64::from(timeout_ms));
        let handle = set_timeout_with_handle(move || provider.reset_ended(), duration).ok();
        self.reset.try_set_value(handle);
    }

    fn clear_reset(&self) {
        let handle = self.reset.try_update_value(Option::take).flatten();
        if let Some(handle) = handle {
            handle.clear();
        }
    }

    /// The reset timer ended: the group forgets its tooltip unless it is
    /// open again.
    fn reset_ended(&self) {
        self.reset.try_set_value(None);
        let closing = self.group.try_with_value(DelayGroup::active).flatten();
        let closing_store = closing.and_then(|member| self.store_of(member));
        let closing_is_open = closing_store.is_some_and(|store| store.is_open_untracked());
        let actions = self
            .group
            .try_update_value(|group| group.reset_ended(closing_is_open));
        self.run(actions.unwrap_or_default());
    }
}

/// Groups the tooltips inside it, as Base UI's `Tooltip.Provider`: once
/// one is open, the next opens at once and the first closes. It draws no
/// element.
#[component]
pub fn TooltipProvider(
    /// Milliseconds before a tooltip opens, unless its trigger says.
    #[prop(optional, into)]
    delay: Option<u32>,
    /// Milliseconds before a tooltip closes, unless its trigger says.
    #[prop(optional, into)]
    close_delay: Option<u32>,
    /// Milliseconds after a tooltip closes during which the next opens at
    /// once.
    #[prop(default = PROVIDER_TIMEOUT)]
    timeout: u32,
    children: Children,
) -> impl IntoView {
    let group_delay = GroupDelay {
        open: delay,
        close: close_delay,
    };
    let group = DelayGroup::new(group_delay, timeout);
    let provider = ProviderContext {
        delay,
        group: StoredValue::new(group),
        members: StoredValue::new(Vec::new()),
        next_member: StoredValue::new(1),
        reset: StoredValue::new_local(None),
    };
    on_cleanup(move || provider.clear_reset());
    view! { <Provider value=provider>{children()}</Provider> }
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
    let context = use_context::<TooltipContext>();
    context.expect("a tooltip part is drawn inside TooltipRoot")
}

/// Groups the parts of a tooltip, as Base UI's `Tooltip.Root`. It draws
/// no element.
#[component]
pub fn TooltipRoot(
    /// Whether the tooltip is open, when the caller holds the state.
    #[prop(optional, into)]
    open: MaybeProp<bool>,
    /// Whether the tooltip starts open, when it holds its own state.
    #[prop(optional)]
    default_open: bool,
    /// Hears each opening and closing, with its reason.
    #[prop(optional, into)]
    on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    /// Whether the tooltip ignores its triggers and stays closed.
    #[prop(optional, into)]
    disabled: Signal<bool>,
    /// Whether the tooltip closes as soon as the pointer leaves its
    /// trigger, even towards the popup.
    #[prop(optional)]
    disable_hoverable_popup: bool,
    /// The handle shared with triggers drawn outside the root.
    #[prop(optional, into)]
    handle: Option<TooltipStore>,
    children: Children,
) -> impl IntoView {
    let provider = use_context::<ProviderContext>();
    let store = handle.unwrap_or_else(TooltipStore::new);
    store.internal_open.set(default_open);
    store.open_prop.set(open.get_untracked());
    store.on_open_change.set_value(on_open_change);
    store.disabled.set(disabled.get_untracked());
    store.disable_hoverable_popup.set(disable_hoverable_popup);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let prop = open.get();
        store.open_prop.set(prop);
    });
    Effect::new(move |_| {
        let is_disabled = disabled.get();
        store.disabled.set(is_disabled);
    });
    let is_open = Signal::derive(move || store.is_open());
    let transition = use_transition_status(is_open);
    let context = TooltipContext { store, transition };
    let enabled = Signal::derive(move || !store.disabled.get());
    let closing = Signal::derive(move || context.is_ending());
    let positioner: Signal<Option<Element>, LocalStorage> = store.positioner.into();
    let active_trigger: Signal<Option<TriggerId>> = store.active_trigger.into();
    let settings = Signal::derive(move || store.hover_settings(provider));
    let hover_open = Callback::new(move |trigger: TriggerId| {
        store.set_open(true, OpenChangeReason::TriggerHover, Some(trigger));
    });
    let hover_close = Callback::new(move |()| {
        store.set_open(false, OpenChangeReason::TriggerHover, None);
    });
    let hover = use_hover_intent(HoverOptions {
        enabled,
        settings,
        open: is_open,
        trigger: active_trigger,
        closing,
        popup: positioner,
        ..HoverOptions::new(hover_open, hover_close)
    });
    let focus_open = Callback::new(move |trigger: TriggerId| {
        store.set_open(true, OpenChangeReason::TriggerFocus, Some(trigger));
    });
    let focus_close = Callback::new(move |()| {
        store.set_open(false, OpenChangeReason::TriggerFocus, None);
    });
    let focus = use_focus_open(FocusOpenOptions {
        enabled,
        open: is_open,
        trigger: active_trigger,
        popup: positioner,
        ..FocusOpenOptions::new(focus_open, focus_close)
    });
    use_dismiss(DismissOptions {
        open: is_open,
        popup: positioner,
        escape_key: enabled,
        outside_press: enabled,
        is_trigger: Some(Callback::new(move |element: Element| {
            store.holds_trigger(&element)
        })),
        on_dismiss: Some(Callback::new(move |(reason, _event)| {
            store.set_open(false, reason, None);
        })),
        ..DismissOptions::new()
    });
    store.attach(RootLink { hover, focus });
    on_cleanup(move || store.detach());
    Effect::new(move |_| {
        let is_disabled = store.disabled.get();
        let state = store.open_state();
        if is_disabled && state {
            store.set_open(false, OpenChangeReason::Disabled, None);
        }
    });
    // Once the popup has left the page, no trigger owns it.
    Effect::new(move |_| {
        let is_mounted = transition.is_mounted();
        if !is_mounted {
            store.active_trigger.set(None);
        }
    });
    follow_group_instant(context);
    if let Some(provider) = provider {
        join_group(provider, store);
    }
    view! { <Provider value=context>{children()}</Provider> }
}

/// Lays `delay` over the instant type while the provider's group moves
/// from one tooltip to the next.
fn follow_group_instant(context: TooltipContext) {
    let store = context.store;
    let layer = StoredValue::new(GroupInstant::new());
    Effect::new(move |_| {
        let moment = GroupMoment {
            current: store.instant_type.get(),
            is_ending: context.is_ending(),
            last_reason: store.last_reason.get(),
            is_instant_phase: store.instant_phase.get(),
        };
        let next = layer.try_update_value(|layer| layer.follow(moment));
        let next = next.unwrap_or(moment.current);
        if next != moment.current {
            store.instant_type.set(next);
        }
    });
}

/// Makes the tooltip a member of its provider's group.
fn join_group(provider: ProviderContext, store: TooltipStore) {
    let member = provider.join(store);
    Effect::new(move |was_open: Option<bool>| {
        let is_open = store.is_open();
        let was_open = was_open.unwrap_or_default();
        if is_open != was_open {
            provider.follow(member, is_open);
        }
        is_open
    });
    on_cleanup(move || {
        let was_open = store.is_open_untracked();
        provider.leave(member, was_open);
    });
}

/// What one trigger of the tooltip needs to settle when it is drawn.
pub(crate) struct TriggerSettings {
    /// The element's id, else a generated one.
    pub(crate) id: Option<String>,
    pub(crate) handle: Option<TooltipStore>,
    pub(crate) payload: Option<TooltipPayload>,
    pub(crate) disabled: MaybeProp<bool>,
    pub(crate) delay: Option<u32>,
    pub(crate) close_delay: Option<u32>,
    pub(crate) close_on_click: bool,
    pub(crate) on_click: Option<Callback<ev::MouseEvent>>,
    pub(crate) on_pointer_down: Option<Callback<ev::PointerEvent>>,
}

/// What the button of a trigger carries: its `id`, its press handlers and
/// its attributes, so a button drawn by another part, such as a menu's
/// trigger, can be the trigger, as Base UI's `render` hands them over.
pub(crate) struct TriggerWiring {
    pub(crate) dom_id: String,
    pub(crate) on_click: Callback<ev::MouseEvent>,
    pub(crate) on_pointer_down: Callback<ev::PointerEvent>,
    pub(crate) trigger_attribute: Signal<Option<&'static str>>,
    pub(crate) disabled_attribute: Signal<Option<&'static str>>,
    /// Whether the tooltip is open from this trigger.
    pub(crate) is_open_here: Signal<bool>,
}

/// Registers a trigger with the tooltip and gives what its button carries.
pub(crate) fn use_trigger_wiring(settings: TriggerSettings) -> TriggerWiring {
    let TriggerSettings {
        id: given_id,
        handle,
        payload,
        disabled,
        delay,
        close_delay,
        close_on_click,
        on_click,
        on_pointer_down: given_pointer_down,
    } = settings;
    let root = use_context::<TooltipContext>();
    let root_store = root.map(|root| root.store);
    let store = handle.or(root_store);
    let store = store.expect("a tooltip trigger is drawn inside TooltipRoot or given its handle");
    let id = next_trigger_id();
    let generated_id = use_id();
    let dom_id = given_id.unwrap_or(generated_id);
    let is_disabled = Signal::derive(move || {
        let own = disabled.get();
        own.unwrap_or_else(|| store.disabled.get())
    });
    let is_open_here = Signal::derive(move || {
        let is_open = store.is_open();
        let active = store.active_trigger.get();
        is_open && active == Some(id)
    });
    let trigger_attribute = Signal::derive(move || {
        let disabled_now = is_disabled.get();
        presence_attribute(!disabled_now)
    });
    let disabled_attribute = Signal::derive(move || {
        let disabled_now = is_disabled.get();
        presence_attribute(disabled_now)
    });
    let on_pointer_down = Callback::new(move |event: ev::PointerEvent| {
        if let Some(given_pointer_down) = given_pointer_down {
            given_pointer_down.run(event);
        }
        store.close_on_click.set_value(close_on_click);
        if !close_on_click {
            return;
        }
        let is_open = store.is_open_untracked();
        if !is_open {
            store.cancel_pending_open();
            return;
        }
        let active = store.active_trigger.get_untracked();
        let is_active = active == Some(id);
        if is_active {
            store.set_open(false, OpenChangeReason::TriggerPress, None);
        }
    });
    let on_trigger_click = Callback::new(move |event: ev::MouseEvent| {
        if let Some(on_click) = on_click {
            on_click.run(event);
        }
        let is_open = store.is_open_untracked();
        let cancels = close_on_click && !is_open;
        if cancels {
            store.cancel_pending_open();
        }
        // Base UI's dismiss closes on the trigger's click too, which is how
        // Enter and Space close a tooltip opened on focus.
        let closes_on_press = store.close_on_click.get_value();
        let active = store.active_trigger.get_untracked();
        let is_active = active == Some(id);
        let closes = closes_on_press && is_open && is_active;
        if closes {
            store.set_open(false, OpenChangeReason::TriggerPress, None);
        }
    });
    let entered: StoredValue<Option<Listener>, LocalStorage> = StoredValue::new_local(None);
    let trigger_dom_id = dom_id.clone();
    // Effects run after mount, and never on the server. The trigger hears
    // the pointer enter before the hover does.
    Effect::new(move |_| {
        let found = document().get_element_by_id(&trigger_dom_id);
        let Some(element) = found else {
            return;
        };
        let target: &EventTarget = element.as_ref();
        let listener = Listener::new(target, "mouseenter", BUBBLE, move |_| {
            store.hovered_trigger.try_set_value(Some(id));
        });
        entered.set_value(Some(listener));
        let record = TriggerRecord {
            id,
            element,
            disabled: is_disabled.get_untracked(),
            delay,
            close_delay,
            close_on_click,
            payload: payload.clone(),
        };
        store.register_trigger(record);
    });
    Effect::new(move |previous: Option<bool>| {
        let disabled_now = is_disabled.get();
        let changed = previous.is_some_and(|previous| previous != disabled_now);
        if changed {
            store.set_trigger_disabled(id, disabled_now);
        }
        disabled_now
    });
    on_cleanup(move || {
        store.unregister_trigger(id);
        let _ = entered.try_update_value(Option::take);
    });
    TriggerWiring {
        dom_id,
        on_click: on_trigger_click,
        on_pointer_down,
        trigger_attribute,
        disabled_attribute,
        is_open_here,
    }
}

/// What a trigger drawn as another part's element carries, as Base UI's
/// `render` hands it over: give each to that element, the children inside.
pub struct TriggerRender {
    /// The element's id, which the tooltip finds it by.
    pub id: String,
    /// Its `click` listener.
    pub on_click: Callback<ev::MouseEvent>,
    /// Its `pointerdown` listener.
    pub on_pointer_down: Callback<ev::PointerEvent>,
    /// Its `data-base-ui-tooltip-trigger` attribute.
    pub trigger_attribute: Signal<Option<&'static str>>,
    /// Its `data-trigger-disabled` attribute.
    pub disabled_attribute: Signal<Option<&'static str>>,
    /// Its `data-popup-open` attribute.
    pub popup_open: Signal<Option<&'static str>>,
    /// The trigger's children.
    pub children: Children,
}

/// A button that opens the tooltip on hover and on keyboard focus, as Base
/// UI's `Tooltip.Trigger`.
#[component]
pub fn TooltipTrigger(
    /// The button's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The element's id, else a generated one.
    #[prop(optional, into)]
    id: Option<String>,
    /// The tooltip's handle, for a trigger drawn outside its root.
    #[prop(optional, into)]
    handle: Option<TooltipStore>,
    /// What the trigger hands the tooltip when it opens it.
    #[prop(optional, into)]
    payload: Option<TooltipPayload>,
    /// Whether the trigger opens nothing; the root's `disabled` by default.
    #[prop(into, optional)]
    disabled: MaybeProp<bool>,
    /// Whether the button itself is disabled, as a render `Button`'s
    /// `disabled`: it blocks presses but leaves the tooltip opening.
    #[prop(into, optional)]
    button_disabled: Signal<bool>,
    /// Whether the disabled button stays in the tab order, as a render
    /// `Button`'s `focusableWhenDisabled`.
    #[prop(into, optional)]
    focusable_when_disabled: Signal<bool>,
    /// Whether the trigger is a plain `<button type="button">`, as a render
    /// `<button>` in React: no `tabindex` and none of Base UI's button
    /// attributes. `button_disabled` and `focusable_when_disabled` do
    /// nothing then.
    #[prop(optional)]
    plain: bool,
    /// Milliseconds the pointer rests on the trigger before the tooltip
    /// opens.
    #[prop(optional, into)]
    delay: Option<u32>,
    /// Milliseconds from leaving the trigger to the tooltip closing.
    #[prop(optional, into)]
    close_delay: Option<u32>,
    /// Whether a press on the trigger closes the tooltip.
    #[prop(default = true)]
    close_on_click: bool,
    /// Runs on `click`, before the tooltip hears it.
    #[prop(optional, into)]
    on_click: Option<Callback<ev::MouseEvent>>,
    /// Runs on `pointerdown`, before the tooltip hears it.
    #[prop(optional, into)]
    on_pointer_down: Option<Callback<ev::PointerEvent>>,
    /// Draws the trigger as another part's element, as Base UI's `render`:
    /// it gets what the element carries. The trigger's classes and
    /// button settings do nothing then.
    #[prop(optional, into)]
    render: Option<Callback<TriggerRender, AnyView>>,
    children: Children,
) -> impl IntoView {
    let settings = TriggerSettings {
        id,
        handle,
        payload,
        disabled,
        delay,
        close_delay,
        close_on_click,
        on_click,
        on_pointer_down,
    };
    let TriggerWiring {
        dom_id,
        on_click: on_trigger_click,
        on_pointer_down,
        trigger_attribute,
        disabled_attribute,
        is_open_here,
    } = use_trigger_wiring(settings);
    let popup_open = move || open_attribute(is_open_here.get());
    if let Some(render) = render {
        let drawn = render.run(TriggerRender {
            id: dom_id,
            on_click: on_trigger_click,
            on_pointer_down,
            trigger_attribute,
            disabled_attribute,
            popup_open: Signal::derive(popup_open),
            children,
        });
        return EitherOf3::C(drawn);
    }
    if plain {
        let class_value = move || class.get();
        let click = move |event: ev::MouseEvent| on_trigger_click.run(event);
        let pointer_down = move |event: ev::PointerEvent| on_pointer_down.run(event);
        return EitherOf3::B(view! {
            <button
                type="button"
                class=class_value
                on:click=click
                on:pointerdown=pointer_down
                id=dom_id
                data-base-ui-tooltip-trigger=trigger_attribute
                data-trigger-disabled=disabled_attribute
                data-popup-open=popup_open
            >
                {children()}
            </button>
        });
    }
    EitherOf3::A(view! {
        <Button
            class=class
            disabled=button_disabled
            focusable_when_disabled=focusable_when_disabled
            on_click=on_trigger_click
            on_pointer_down=on_pointer_down
            attr:id=dom_id
            attr:data-base-ui-tooltip-trigger=trigger_attribute
            attr:data-trigger-disabled=disabled_attribute
            attr:data-popup-open=popup_open
        >
            {children()}
        </Button>
    })
}

/// `""` when `is_set`, else no attribute.
fn presence_attribute(is_set: bool) -> Option<&'static str> {
    is_set.then_some(PRESENT)
}

/// Draws its children in a portal while the tooltip is in the page, as
/// Base UI's `Tooltip.Portal`.
#[component]
pub fn TooltipPortal(children: ChildrenFn) -> impl IntoView {
    let context = use_tooltip();
    let is_mounted = move || context.transition.is_mounted();
    view! {
        <Show when=is_mounted>
            {
                let children = children.clone();
                view! { <Portal>{children()}</Portal> }
            }
        </Show>
    }
}

/// The placement the popup and the arrow read.
#[derive(Clone, Copy)]
struct PositionerContext {
    anchored: AnchorPosition,
}

fn use_positioner() -> PositionerContext {
    let context = use_context::<PositionerContext>();
    context.expect("a tooltip popup or arrow is drawn inside TooltipPositioner")
}

/// Places the popup against the trigger that opened it, as Base UI's
/// `Tooltip.Positioner`.
#[component]
pub fn TooltipPositioner(
    /// The side of the trigger the popup takes.
    #[prop(into, default = Signal::stored(Side::Top))]
    side: Signal<Side>,
    /// Pixels between the trigger and the popup.
    #[prop(into, optional)]
    side_offset: Signal<f64>,
    /// How the popup lines up with the trigger along that side.
    #[prop(into, default = Signal::stored(Align::Center))]
    align: Signal<Align>,
    /// Pixels the popup moves along that side.
    #[prop(into, optional)]
    align_offset: Signal<f64>,
    /// Pixels the popup keeps from the edges of the page.
    #[prop(default = DEFAULT_COLLISION_PADDING)]
    collision_padding: f64,
    /// Pixels the arrow keeps from the popup's corners.
    #[prop(default = DEFAULT_ARROW_PADDING)]
    arrow_padding: f64,
    /// Whether the popup stays in view while its trigger scrolls out.
    #[prop(optional)]
    sticky: bool,
    /// The positioner's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_tooltip();
    let store = context.store;
    let options = Signal::derive(move || PositionerOptions {
        side: side.get(),
        side_offset: side_offset.get(),
        align: align.get(),
        align_offset: align_offset.get(),
        collision_padding: Sides::all(collision_padding),
        sticky,
        arrow_padding,
        ..PositionerOptions::default()
    });
    let anchored = use_anchor_position(options);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let anchor = store.active_element();
        anchored.set_anchor(anchor);
    });
    Effect::new(move |_| {
        let element = anchored.positioner();
        store.positioner.set(element);
    });
    on_cleanup(move || {
        store.positioner.try_set(None);
    });
    provide_context(PositionerContext { anchored });
    let style = move || {
        let mut style = anchored.positioner_style();
        let is_open = store.is_open();
        let disables_hoverable = store.disable_hoverable_popup.get();
        let is_inert = !is_open || disables_hoverable;
        if is_inert {
            style.push_str(INERT_STYLE);
        }
        let is_starting = context.is_starting();
        if is_starting {
            style.push_str(NO_TRANSITION_STYLE);
        }
        style
    };
    let open = move || open_attribute(store.is_open());
    let closed = move || closed_attribute(store.is_open());
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let anchor_hidden = move || presence_attribute(anchored.anchor_hidden());
    let instant = move || instant_name(store);
    view! {
        <div
            node_ref=anchored.positioner_node()
            role=PRESENTATION
            class=move || class.get()
            style=style
            data-open=open
            data-closed=closed
            data-side=side_name
            data-align=align_name
            data-anchor-hidden=anchor_hidden
            data-instant=instant
        >
            {children()}
        </div>
    }
}

fn instant_name(store: TooltipStore) -> Option<&'static str> {
    let instant_type = store.instant_type.get();
    instant_type.map(InstantType::as_str)
}

/// The popup's node, which its exit animation follows.
#[derive(Clone, Copy)]
struct PopupNode {
    transition: TransitionPresence,
}

impl<E: ElementType> NodeRefContainer<E> for PopupNode {
    fn load(self, element: &Element) {
        let node = self.transition.node();
        NodeRefContainer::<E>::load(node, element);
    }
}

/// The container of the tooltip's contents, as Base UI's `Tooltip.Popup`.
#[component]
pub fn TooltipPopup(
    /// The popup's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_tooltip();
    let store = context.store;
    let positioner = use_positioner();
    let anchored = positioner.anchored;
    let node = PopupNode {
        transition: context.transition,
    };
    let open = move || open_attribute(store.is_open());
    let closed = move || closed_attribute(store.is_open());
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let instant = move || instant_name(store);
    let starting = move || context.transition.starting_style();
    let ending = move || context.transition.ending_style();
    let style = move || {
        let is_starting = context.is_starting();
        is_starting.then_some(NO_TRANSITION_STYLE.trim_start())
    };
    view! {
        <div
            node_ref=node
            tabindex=POPUP_TAB_INDEX
            data-base-ui-focusable=PRESENT
            class=move || class.get()
            style=style
            data-open=open
            data-closed=closed
            data-side=side_name
            data-align=align_name
            data-instant=instant
            data-starting-style=starting
            data-ending-style=ending
        >
            {children()}
        </div>
    }
}

/// An arrow that points from the popup to its trigger, as Base UI's
/// `Tooltip.Arrow`.
#[component]
pub fn TooltipArrow(
    /// The arrow's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = use_tooltip();
    let store = context.store;
    let anchored = use_positioner().anchored;
    let open = move || open_attribute(store.is_open());
    let closed = move || closed_attribute(store.is_open());
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let uncentered = move || presence_attribute(anchored.arrow_uncentered());
    let instant = move || instant_name(store);
    let content = children.map(|children| children());
    view! {
        <div
            node_ref=anchored.arrow_node()
            style=move || anchored.arrow_style()
            aria-hidden=TRUE
            class=move || class.get()
            data-open=open
            data-closed=closed
            data-side=side_name
            data-align=align_name
            data-uncentered=uncentered
            data-instant=instant
        >
            {content}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner_probe::{OwnerProbe, start_owner};

    /// Whether the tooltip `probe` sees is open.
    fn is_open_seen(probe: OwnerProbe) -> Option<bool> {
        let seen = probe.read::<TooltipContext>();
        seen.map(|root| root.store.is_open())
    }

    /// The delay of the provider `probe` sees.
    fn delay_seen(probe: OwnerProbe) -> Option<Option<u32>> {
        let seen = probe.read::<ProviderContext>();
        seen.map(|provider| provider.delay)
    }

    #[test]
    fn sibling_roots_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {
            <TooltipRoot default_open=true>{first.keep()}</TooltipRoot>
            <TooltipRoot>{second.keep()}</TooltipRoot>
            {after.keep()}
        };
        assert_eq!(is_open_seen(first), Some(true));
        assert_eq!(is_open_seen(second), Some(false));
        assert_eq!(is_open_seen(after), None);
    }

    #[test]
    fn sibling_providers_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {
            <TooltipProvider delay=100u32>{first.keep()}</TooltipProvider>
            <TooltipProvider delay=200u32>{second.keep()}</TooltipProvider>
            {after.keep()}
        };
        assert_eq!(delay_seen(first), Some(Some(100)));
        assert_eq!(delay_seen(second), Some(Some(200)));
        assert_eq!(delay_seen(after), None);
    }
}
