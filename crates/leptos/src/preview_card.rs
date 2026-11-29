//! Base UI 1.9.0's Preview Card for Leptos: a root that holds the open
//! state, links that open it on hover and on keyboard focus, a portal, a
//! positioner, a popup and an arrow, drawn with Base UI's attributes.
//!
//! ```ignore
//! view! {
//!     <PreviewCardRoot>
//!         <PreviewCardTrigger attr:href="#lena">"Lena Fischer"</PreviewCardTrigger>
//!         <PreviewCardPortal>
//!             <PreviewCardPositioner side_offset=6.0>
//!                 <PreviewCardPopup>"Product designer"</PreviewCardPopup>
//!             </PreviewCardPositioner>
//!         </PreviewCardPortal>
//!     </PreviewCardRoot>
//! }
//! ```
//!
//! The pointer may travel from the link to the card without closing it.
//! Several links share one card through a [`PreviewCardHandle`], each
//! handing it its payload. The popup enters with `data-starting-style`,
//! leaves with `data-ending-style`, and says in `data-instant` when it shows
//! or hides at once.

use std::any::Any;
use std::marker::PhantomData;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use leptos::context::Provider;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use ndekoui_core::instant_type::after_open_change;
use ndekoui_core::popup::{closed_attribute, open_attribute};
use ndekoui_core::position::{PositionerOptions, Sides};
use web_sys::{Element, EventTarget};

pub use ndekoui_core::hover_intent::TriggerId;
pub use ndekoui_core::instant_type::InstantType;
pub use ndekoui_core::popup::OpenChangeReason;
pub use ndekoui_core::position::{Align, Side};

use crate::dismiss::{DismissOptions, use_dismiss};
use crate::focus_open::{FocusOpenOptions, FocusOpening, use_focus_open};
use crate::hover_intent::{Hover, HoverOptions, HoverSettings, OpenedWith, use_hover_intent};
use crate::id::use_id;
use crate::listener::{BUBBLE, Listener};
use crate::motion::{TransitionPresence, TransitionStatus, use_transition_status};
use crate::portal::Portal;
use crate::position::{AnchorPosition, use_anchor_position};

/// Milliseconds from entering or focusing a link to its card opening, when
/// the link does not say otherwise (`OPEN_DELAY`).
pub const OPEN_DELAY: u32 = 600;

/// Milliseconds from leaving a link to its card closing, when the link does
/// not say otherwise (`CLOSE_DELAY`).
pub const CLOSE_DELAY: u32 = 300;

const PRESENT: &str = "";
const PRESENTATION: &str = "presentation";
const TRUE: &str = "true";
const POPUP_TAB_INDEX: &str = "-1";
const INERT_STYLE: &str = " pointer-events: none;";
const NO_TRANSITION_STYLE: &str = " transition: none;";
const DEFAULT_COLLISION_PADDING: f64 = 5.0;
const DEFAULT_ARROW_PADDING: f64 = 5.0;

/// The number of the next link, unique in the page.
static NEXT_TRIGGER: AtomicU32 = AtomicU32::new(1);

fn next_trigger_id() -> TriggerId {
    NEXT_TRIGGER.fetch_add(1, Ordering::Relaxed)
}

/// What a link hands its card when it opens it, read back with
/// [`PreviewCardHandle::payload`].
#[derive(Clone)]
pub struct PreviewCardPayload(Arc<dyn Any + Send + Sync>);

impl PreviewCardPayload {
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

/// A link as its card knows it.
struct TriggerRecord {
    id: TriggerId,
    element: Element,
    delay: Option<u32>,
    close_delay: Option<u32>,
    payload: Option<PreviewCardPayload>,
}

/// The hover and the focus of the root a store is attached to.
#[derive(Clone, Copy)]
struct RootLink {
    hover: Hover,
    focus: FocusOpening,
}

/// The state of one preview card, which its root, its links and its popup
/// share, as Base UI's `PreviewCardStore`. A [`PreviewCardHandle`] holds
/// one, so that links drawn outside the root reach it.
#[derive(Clone, Copy)]
pub struct PreviewCardStore {
    internal_open: RwSignal<bool>,
    open_prop: RwSignal<Option<bool>>,
    on_open_change: StoredValue<Option<Callback<(bool, OpenChangeReason)>>>,
    active_trigger: RwSignal<Option<TriggerId>>,
    /// The link the pointer entered last, whose delays the hover reads.
    hovered_trigger: StoredValue<Option<TriggerId>>,
    payload: RwSignal<Option<PreviewCardPayload>>,
    close_delay: RwSignal<u32>,
    instant_type: RwSignal<Option<InstantType>>,
    triggers: StoredValue<Vec<TriggerRecord>, LocalStorage>,
    positioner: RwSignal<Option<Element>, LocalStorage>,
    link: StoredValue<Option<RootLink>, LocalStorage>,
}

impl PreviewCardStore {
    /// A closed card without links.
    fn new() -> Self {
        Self {
            internal_open: RwSignal::new(false),
            open_prop: RwSignal::new(None),
            on_open_change: StoredValue::new(None),
            active_trigger: RwSignal::new(None),
            hovered_trigger: StoredValue::new(None),
            payload: RwSignal::new(None),
            close_delay: RwSignal::new(CLOSE_DELAY),
            instant_type: RwSignal::new(None),
            triggers: StoredValue::new_local(Vec::new()),
            positioner: RwSignal::new_local(None),
            link: StoredValue::new_local(None),
        }
    }

    /// Whether the card is open, the root's `open` prop first.
    pub fn is_open(&self) -> bool {
        let prop = self.open_prop.get();
        let internal = self.internal_open.get();
        prop.unwrap_or(internal)
    }

    fn is_open_untracked(&self) -> bool {
        let prop = self.open_prop.try_get_untracked().flatten();
        let internal = self.internal_open.try_get_untracked().unwrap_or_default();
        prop.unwrap_or(internal)
    }

    /// Opens or closes the card for `reason`, from `trigger` when one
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

    /// Takes the payload and the close delay of the link that opens the
    /// card, as Base UI's `useTriggerDataForwarding`.
    fn forward_trigger(&self, trigger: Option<TriggerId>) {
        let Some(trigger) = trigger else {
            self.payload.try_set(None);
            return;
        };
        let forwarded = self.triggers.try_with_value(|triggers| {
            let record = triggers.iter().find(|record| record.id == trigger);
            record.map(|record| {
                let payload = record.payload.clone();
                let close_delay = record.close_delay.unwrap_or(CLOSE_DELAY);
                (payload, close_delay)
            })
        });
        let Some(Some((payload, close_delay))) = forwarded else {
            return;
        };
        self.payload.try_set(payload);
        self.close_delay.try_set(close_delay);
    }

    /// The element of the link that opened the card.
    fn active_element(&self) -> Option<Element> {
        let active = self.active_trigger.get()?;
        let found = self.triggers.try_with_value(|triggers| {
            let record = triggers.iter().find(|record| record.id == active);
            record.map(|record| record.element.clone())
        });
        found.flatten()
    }

    /// Whether `element` is one of the links or inside one.
    fn holds_trigger(&self, element: &Element) -> bool {
        let found = self.triggers.try_with_value(|triggers| {
            triggers
                .iter()
                .any(|record| record.element.contains(Some(element.as_ref())))
        });
        found.unwrap_or_default()
    }

    /// The delays of the link the pointer entered last, else of the link
    /// that opened the card.
    fn delays(&self) -> (u32, u32) {
        let hovered = self.hovered_trigger.try_get_value().flatten();
        let active = self.active_trigger.try_get_untracked().flatten();
        let trigger = hovered.or(active);
        let delays = self.triggers.try_with_value(|triggers| {
            let record = triggers.iter().find(|record| Some(record.id) == trigger);
            record.map(|record| (record.delay, record.close_delay))
        });
        let (delay, close_delay) = delays.flatten().unwrap_or_default();
        let open_delay = delay.unwrap_or(OPEN_DELAY);
        let close_delay = close_delay.unwrap_or(CLOSE_DELAY);
        (open_delay, close_delay)
    }

    /// The hover's settings, as Base UI's preview card trigger reads its
    /// `delay` function.
    fn hover_settings(&self) -> HoverSettings {
        let (open_delay, close_delay) = self.delays();
        let popup_close_delay = self.close_delay.try_get_untracked().unwrap_or(CLOSE_DELAY);
        HoverSettings {
            mouse_only: true,
            open_delay,
            close_delay,
            safe_polygon: true,
            popup_close_delay,
            ..HoverSettings::default()
        }
    }

    /// A link is in the page.
    fn register_trigger(&self, record: TriggerRecord) {
        let id = record.id;
        let element = record.element.clone();
        let _ = self.triggers.try_update_value(|triggers| {
            triggers.retain(|existing| existing.id != id);
            triggers.push(record);
        });
        let link = self.link.try_get_value().flatten();
        let Some(link) = link else {
            return;
        };
        link.focus.add_trigger(id, element.clone());
        link.hover.add_trigger(id, element);
    }

    /// A link left the page: the card it opened closes, as Base UI's
    /// `closeOnActiveTriggerUnmount`.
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
        let active = self.active_trigger.try_get_untracked().flatten();
        let was_active = active == Some(id);
        let is_open = self.is_open_untracked();
        if was_active && is_open {
            self.set_open(false, OpenChangeReason::None, None);
        }
    }

    /// A root takes the store: its hover and focus learn the links.
    fn attach(&self, link: RootLink) {
        self.link.try_set_value(Some(link));
        let triggers = self.triggers.try_with_value(|triggers| {
            let entries = triggers.iter();
            let entries = entries.map(|record| (record.id, record.element.clone()));
            entries.collect::<Vec<_>>()
        });
        for (id, element) in triggers.unwrap_or_default() {
            link.focus.add_trigger(id, element.clone());
            link.hover.add_trigger(id, element);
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

/// A preview card whose links may sit outside its root, as Base UI's
/// `PreviewCard.createHandle()`: give it to the root and to each link, and
/// read the payload of the link that opened it.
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

impl<P: Any + Clone> PreviewCardHandle<P> {
    /// A handle for one card, made where its root and links are drawn.
    pub fn new() -> Self {
        Self {
            store: PreviewCardStore::new(),
            payload_type: PhantomData,
        }
    }

    /// The payload of the link that opened the card, tracked.
    pub fn payload(&self) -> Option<P> {
        let payload = self.store.payload.get()?;
        payload.get::<P>()
    }

    /// Whether the card is open, tracked.
    pub fn is_open(&self) -> bool {
        self.store.is_open()
    }

    /// Closes the card.
    pub fn close(&self) {
        self.store
            .set_open(false, OpenChangeReason::ImperativeAction, None);
    }
}

impl<P: Any + Clone> Default for PreviewCardHandle<P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<P> From<PreviewCardHandle<P>> for PreviewCardStore {
    fn from(handle: PreviewCardHandle<P>) -> Self {
        handle.store
    }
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

/// The root of the part, which must be drawn inside one.
fn use_preview_card() -> PreviewCardContext {
    let context = use_context::<PreviewCardContext>();
    context.expect("a preview card part is drawn inside PreviewCardRoot")
}

/// Groups the parts of a preview card, as Base UI's `PreviewCard.Root`. It
/// draws no element.
#[component]
pub fn PreviewCardRoot(
    /// Whether the card is open, when the caller holds the state.
    #[prop(optional, into)]
    open: MaybeProp<bool>,
    /// Whether the card starts open, when it holds its own state.
    #[prop(optional)]
    default_open: bool,
    /// Hears each opening and closing, with its reason.
    #[prop(optional, into)]
    on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    /// The handle shared with links drawn outside the root.
    #[prop(optional, into)]
    handle: Option<PreviewCardStore>,
    children: Children,
) -> impl IntoView {
    let store = handle.unwrap_or_else(PreviewCardStore::new);
    store.internal_open.set(default_open);
    store.open_prop.set(open.get_untracked());
    store.on_open_change.set_value(on_open_change);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let prop = open.get();
        store.open_prop.set(prop);
    });
    let is_open = Signal::derive(move || store.is_open());
    let transition = use_transition_status(is_open);
    let context = PreviewCardContext { store, transition };
    let closing = Signal::derive(move || context.is_ending());
    let positioner: Signal<Option<Element>, LocalStorage> = store.positioner.into();
    let active_trigger: Signal<Option<TriggerId>> = store.active_trigger.into();
    let settings = Signal::derive(move || store.hover_settings());
    let hover_open = Callback::new(move |trigger: TriggerId| {
        store.set_open(true, OpenChangeReason::TriggerHover, Some(trigger));
    });
    let hover_close = Callback::new(move |()| {
        store.set_open(false, OpenChangeReason::TriggerHover, None);
    });
    let hover = use_hover_intent(HoverOptions {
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
    // One delay for every link: Base UI gives each link's focus its own.
    let focus_delay = Signal::derive(move || {
        let (open_delay, _) = store.delays();
        open_delay
    });
    let focus = use_focus_open(FocusOpenOptions {
        delay: focus_delay,
        open: is_open,
        trigger: active_trigger,
        popup: positioner,
        ..FocusOpenOptions::new(focus_open, focus_close)
    });
    use_dismiss(DismissOptions {
        open: is_open,
        popup: positioner,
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
    // Once the popup has left the page, no link owns it.
    Effect::new(move |_| {
        let is_mounted = transition.is_mounted();
        if !is_mounted {
            store.active_trigger.set(None);
        }
    });
    view! { <Provider value=context>{children()}</Provider> }
}

/// A link that opens the card on hover and on keyboard focus, as Base UI's
/// `PreviewCard.Trigger`. Attributes added with `attr:`, such as its
/// `href`, land on the link.
#[component]
pub fn PreviewCardTrigger(
    /// The link's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The card's handle, for a link drawn outside its root.
    #[prop(optional, into)]
    handle: Option<PreviewCardStore>,
    /// What the link hands the card when it opens it.
    #[prop(optional, into)]
    payload: Option<PreviewCardPayload>,
    /// Milliseconds from entering or focusing the link to the card opening.
    #[prop(optional, into)]
    delay: Option<u32>,
    /// Milliseconds from leaving the link to the card closing.
    #[prop(optional, into)]
    close_delay: Option<u32>,
    children: Children,
) -> impl IntoView {
    let root = use_context::<PreviewCardContext>();
    let root_store = root.map(|root| root.store);
    let store = handle.or(root_store);
    let store =
        store.expect("a preview card trigger is drawn inside PreviewCardRoot or given its handle");
    let id = next_trigger_id();
    let dom_id = use_id();
    let opened_here = move || {
        let is_open = store.is_open();
        let active = store.active_trigger.get();
        is_open && active == Some(id)
    };
    let popup_open = move || open_attribute(opened_here());
    let entered: StoredValue<Option<Listener>, LocalStorage> = StoredValue::new_local(None);
    let trigger_dom_id = dom_id.clone();
    // Effects run after mount, and never on the server. The link hears the
    // pointer enter before the hover does.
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
            delay,
            close_delay,
            payload: payload.clone(),
        };
        store.register_trigger(record);
    });
    on_cleanup(move || {
        store.unregister_trigger(id);
        let _ = entered.try_update_value(Option::take);
    });
    view! {
        <a id=dom_id class=move || class.get() data-popup-open=popup_open>
            {children()}
        </a>
    }
}

/// `""` when `is_set`, else no attribute.
fn presence_attribute(is_set: bool) -> Option<&'static str> {
    is_set.then_some(PRESENT)
}

/// Draws its children in a portal while the card is in the page, as Base
/// UI's `PreviewCard.Portal`.
#[component]
pub fn PreviewCardPortal(children: ChildrenFn) -> impl IntoView {
    let context = use_preview_card();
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
    context.expect("a preview card popup or arrow is drawn inside PreviewCardPositioner")
}

/// Places the popup against the link that opened it, as Base UI's
/// `PreviewCard.Positioner`.
#[component]
pub fn PreviewCardPositioner(
    /// The side of the link the popup takes.
    #[prop(into, default = Signal::stored(Side::Bottom))]
    side: Signal<Side>,
    /// Pixels between the link and the popup.
    #[prop(into, optional)]
    side_offset: Signal<f64>,
    /// How the popup lines up with the link along that side.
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
    /// Whether the popup stays in view while its link scrolls out.
    #[prop(optional)]
    sticky: bool,
    /// The positioner's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_preview_card();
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
        if !is_open {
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

fn instant_name(store: PreviewCardStore) -> Option<&'static str> {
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

/// The container of the card's contents, as Base UI's `PreviewCard.Popup`.
#[component]
pub fn PreviewCardPopup(
    /// The popup's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = use_preview_card();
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

/// An arrow that points from the popup to its link, as Base UI's
/// `PreviewCard.Arrow`.
#[component]
pub fn PreviewCardArrow(
    /// The arrow's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = use_preview_card();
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

    /// Whether the card `probe` sees is open.
    fn is_open_seen(probe: OwnerProbe) -> Option<bool> {
        let seen = probe.read::<PreviewCardContext>();
        seen.map(|root| root.store.is_open())
    }

    #[test]
    fn sibling_roots_keep_their_own_context() {
        let _owner = start_owner();
        let first = OwnerProbe::new();
        let second = OwnerProbe::new();
        let after = OwnerProbe::new();
        let _view = view! {
            <PreviewCardRoot default_open=true>{first.keep()}</PreviewCardRoot>
            <PreviewCardRoot>{second.keep()}</PreviewCardRoot>
            {after.keep()}
        };
        assert_eq!(is_open_seen(first), Some(true));
        assert_eq!(is_open_seen(second), Some(false));
        assert_eq!(is_open_seen(after), None);
    }
}
