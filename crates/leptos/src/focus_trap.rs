//! Base UI's focus manager for a popup, for Leptos, as its
//! `FloatingFocusManager` moves the focus: the popup's first tabbable
//! element takes the focus as it opens, and the focus goes back to the
//! trigger once the popup has left the page.
//!
//! A modal popup keeps the focus: two hidden guards around it send the Tab
//! key back to its other end, and the rest of the page is hidden from
//! assistive technology while it is open. A non-modal popup drawn in a
//! portal lets the Tab key out through the portal's guards, to the element
//! after its trigger, and closes when the focus leaves it for an unrelated
//! element.
//!
//! ```ignore
//! let trap = use_focus_trap(FocusTrapOptions {
//!     open,
//!     mounted,
//!     popup,
//!     trigger,
//!     opened_with,
//!     closed_with,
//!     ..FocusTrapOptions::new()
//! });
//! view! {
//!     <Show when=move || trap.draws_guards()>
//!         <FocusGuard on_focus=trap.before_guard()/>
//!     </Show>
//!     <div node_ref=popup_node>...</div>
//!     <Show when=move || trap.draws_guards()>
//!         <FocusGuard on_focus=trap.after_guard()/>
//!     </Show>
//! }
//! ```
//!
//! Closed from the keyboard, the popup gives the focus back with its ring.

use js_sys::{Reflect, WeakMap, WeakSet};
use leptos::ev::FocusEvent;
use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::popup::{InitialFocus, InteractionType, initial_focus};
use ndekoui_core::tabbable::{CANDIDATE_SELECTOR, TabCandidate, tabbable_positions};
use std::cell::RefCell;
use std::time::Duration;
use web_sys::{Element, Event, FocusOptions, HtmlElement, KeyboardEvent};

use crate::listener::{BUBBLE, CAPTURE, Listener};
use crate::portal::{FocusManagerState, PortalLink, portal_link_of};

const ARIA_HIDDEN: &str = "aria-hidden";
const TRUE: &str = "true";
const FALSE: &str = "false";
const MARKER: &str = "data-base-ui-inert";
const GUARD_ATTRIBUTE: &str = "data-base-ui-focus-guard";
const PORTAL_SELECTOR: &str = "[data-base-ui-portal]";
const LIVE_REGION_SELECTOR: &str = "[aria-live]";
const CLICK_TRIGGER_SELECTOR: &str = "[data-base-ui-click-trigger]";
/// The text fields, as Base UI's `TYPEABLE_SELECTOR`.
const TYPEABLE_SELECTOR: &str = "input:not([type='hidden']):not([disabled]),[contenteditable]:not([contenteditable='false']),textarea:not([disabled])";
const PRESENT: &str = "";
const SCRIPT: &str = "SCRIPT";
const BODY: &str = "BODY";
const INPUT: &str = "INPUT";
const RADIO: &str = "radio";
const ROLE: &str = "role";
const COMBOBOX: &str = "combobox";
const HIDDEN_INPUT: &str = "input[type=hidden]";
const INERT_SUBTREE: &str = "[inert], [inert] *";
const CLOSED_DETAILS: &str = "details:not([open]) *";
const DIRECT_SUMMARY: &str = "details>summary:first-of-type";
const DETAILS: &str = "DETAILS";
const SUMMARY_CHILD: &str = ":scope > summary";
const DISABLED_FIELDSET: &str = "fieldset[disabled]";
const FIRST_LEGEND: &str = "legend:first-of-type";
const VISIBILITY: &str = "visibility";
const HIDDEN: &str = "hidden";
/// The visibilities that hide an element, as Base UI's `isHiddenByStyles`.
const HIDDEN_VISIBILITIES: [&str; 2] = ["hidden", "collapse"];
const DISPLAY: &str = "display";
/// The displays that draw no box of their own.
const NO_BOX_DISPLAYS: [&str; 2] = ["none", "contents"];
const CHECK_VISIBILITY: &str = "checkVisibility";
const DISABLED: &str = "disabled";
const FOCUS_VISIBLE: &str = "focusVisible";
const TAB_INDEX_ATTRIBUTE: &str = "tabindex";
const KEYDOWN: &str = "keydown";
const FOCUS_IN: &str = "focusin";
const FOCUS_OUT: &str = "focusout";
const POINTER_DOWN: &str = "pointerdown";
const POINTER_UP: &str = "pointerup";
const POINTER_CANCEL: &str = "pointercancel";
const TAB: &str = "Tab";
const ZERO_TAB_INDEX_TAGS: [&str; 3] = ["AUDIO", "VIDEO", "DETAILS"];
/// The style of a focus guard, Base UI's `visuallyHidden`.
const GUARD_STYLE: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:0;position:fixed;top:0;left:0";
/// The `data-type` of a guard inside the popup's portal.
const INSIDE: &str = "inside";
/// The `data-type` of a guard where a portal sits.
const OUTSIDE: &str = "outside";
const TAB_INDEX_COPY_ATTRIBUTE: &str = "data-tabindex";
const TAB_INDEX_COPY_SELECTOR: &str = "[data-tabindex]";
const OUT_OF_TAB_ORDER: &str = "-1";
const BUTTON: &str = "button";
/// The property only WebKit supports, as Base UI tells the engines apart.
const WEBKIT_PROPERTY: &str = "-webkit-backdrop-filter";
const NONE: &str = "none";
/// How many elements focused before a popup opened the page remembers, as
/// Base UI's `LIST_LIMIT`.
const PREVIOUSLY_FOCUSED_LIMIT: usize = 20;

thread_local! {
    static MARKS: RefCell<Marks> = RefCell::new(Marks::new());
    /// The elements focused before popups opened, oldest first, as Base UI's
    /// `previouslyFocusedElements`.
    static PREVIOUSLY_FOCUSED: RefCell<Vec<Element>> = const { RefCell::new(Vec::new()) };
    /// The focus waiting for the next frame, which a newer one cancels.
    static QUEUED_FOCUS: RefCell<Option<AnimationFrameRequestHandle>> = const { RefCell::new(None) };
}

/// How many open popups hide each element, as Floating UI's `markOthers`
/// counts them, so the last one to close shows it again.
struct Marks {
    hidden: WeakMap,
    marked: WeakMap,
    hidden_by_page: WeakSet,
    locks: u32,
}

impl Marks {
    fn new() -> Self {
        Self {
            hidden: WeakMap::new(),
            marked: WeakMap::new(),
            hidden_by_page: WeakSet::new(),
            locks: 0,
        }
    }
}

/// Where the focus goes as a popup opens, as Base UI's `initialFocus`
/// takes it.
#[derive(Clone, Copy)]
pub enum FocusOnOpen {
    /// The popup's first tabbable element, or the popup itself: Base UI's
    /// `true`.
    FirstTabbable,
    /// Nowhere, Base UI's `false`: the focus stays where it is. A modal
    /// popup whose trigger is a text field with the `combobox` role then
    /// leaves the focus in that field and draws no guards.
    Unchanged,
    /// Chosen as the popup opens, from what opened it, as Base UI's
    /// function form.
    Chosen(Callback<Option<InteractionType>, InitialFocusTarget>),
}

/// The element a popup's focus manager moves the focus to as it opens.
#[derive(Clone, Debug)]
pub enum InitialFocusTarget {
    /// The popup's first tabbable element, or the popup itself.
    FirstTabbable,
    /// The popup's element.
    Popup,
    /// This element, or the popup's first tabbable element when it cannot
    /// take the focus.
    Element(Element),
    /// None: the focus stays where it is.
    Unchanged,
}

/// Where the focus goes when the focused element of a popup leaves the
/// page, as Base UI's `restoreFocus`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RestoreFocus {
    /// Nowhere: the focus falls to the page's body, Base UI's `false`.
    #[default]
    Off,
    /// The popup's element takes it, Base UI's `"popup"`.
    Popup,
    /// The popup's tabbable element focused last takes it, or else its last
    /// tabbable element, or the popup, Base UI's `true`.
    Tabbable,
}

/// What a popup's focus manager follows, as Base UI's
/// `FloatingFocusManager` takes it.
#[derive(Clone, Copy)]
pub struct FocusTrapOptions {
    /// Whether the popup is open: the page is hidden while it is.
    pub open: Signal<bool>,
    /// Whether the popup is in the page: the focus goes back once it is not.
    /// The focus manager does nothing while it is false, as Base UI's
    /// `disabled`.
    pub mounted: Signal<bool>,
    /// The popup's element.
    pub popup: Signal<Option<Element>, LocalStorage>,
    /// The trigger that opened the popup, which takes the focus back.
    pub trigger: Signal<Option<Element>, LocalStorage>,
    /// What the person opened the popup with; `None` for a popup opened
    /// from the code, which gives the focus back to the element focused
    /// before it rather than to the trigger.
    pub opened_with: Signal<Option<InteractionType>>,
    /// What the person closed the popup with: the focus goes back with its
    /// ring after a close from the keyboard.
    pub closed_with: Signal<Option<InteractionType>>,
    /// Whether the focus stays in the popup while the rest of the page is
    /// hidden from assistive technology, as Base UI's `modal`. The Tab key
    /// leaves a non-modal popup through its portal's guards, and the popup
    /// closes when the focus leaves it.
    pub modal: bool,
    /// Where the focus goes as the popup opens.
    pub initial_focus: FocusOnOpen,
    /// Whether the focus goes back once the popup has left the page, as
    /// Base UI's `returnFocus`, read as it leaves.
    pub return_focus: Signal<bool>,
    /// Where the focus goes when the focused element leaves the page.
    pub restore_focus: RestoreFocus,
    /// Whether a non-modal popup closes when the focus leaves it, as Base
    /// UI's `closeOnFocusOut`.
    pub close_on_focus_out: bool,
    /// Runs when the focus leaves a non-modal popup for an unrelated
    /// element, with the event: the owner closes the popup with
    /// `OpenChangeReason::FocusOut`.
    pub on_focus_out: Option<Callback<FocusEvent>>,
    /// The element Shift+Tab reaches from the popup's first element, in
    /// place of the guard before the portal, as Base UI's
    /// `previousFocusableElement`.
    pub previous_focusable: Signal<Option<Element>, LocalStorage>,
    /// The element Tab reaches from the popup's last element, in place of
    /// the guard after the portal, as Base UI's `nextFocusableElement`.
    pub next_focusable: Signal<Option<Element>, LocalStorage>,
    /// Elements outside the popup that count as inside it, as Base UI's
    /// `getInsideElements`.
    pub inside_elements: Option<Callback<(), Vec<Element>>>,
    /// Whether an element belongs to a popup opened from this one, to the
    /// popup this one was opened from, or to one of their triggers, as Base
    /// UI's floating tree tells: the focus moving there leaves the popup
    /// open, and the focus in a popup opened from this one counts as inside
    /// it when it leaves the page.
    pub is_inside_tree: Option<Callback<Element, bool>>,
}

impl FocusTrapOptions {
    /// Base UI's defaults: a modal popup, out of the page, whose first
    /// tabbable element takes the focus and which gives it back.
    pub fn new() -> Self {
        Self {
            open: Signal::stored(false),
            mounted: Signal::stored(false),
            popup: Signal::stored_local(None),
            trigger: Signal::stored_local(None),
            opened_with: Signal::stored(None),
            closed_with: Signal::stored(None),
            modal: true,
            initial_focus: FocusOnOpen::FirstTabbable,
            return_focus: Signal::stored(true),
            restore_focus: RestoreFocus::Off,
            close_on_focus_out: true,
            on_focus_out: None,
            previous_focusable: Signal::stored_local(None),
            next_focusable: Signal::stored_local(None),
            inside_elements: None,
            is_inside_tree: None,
        }
    }
}

impl Default for FocusTrapOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// What a popup's focus manager remembers between events, as Base UI's
/// refs.
#[derive(Default)]
struct TrapState {
    /// The focus stays where it is once the popup leaves the page.
    prevents_return: bool,
    /// A press on the trigger, or on a click trigger, is under way.
    is_pointer_down: bool,
    /// The press under way started outside the popup.
    pointer_down_outside: bool,
    /// The focus left the popup in its portal for an element that leaves
    /// it open.
    inside_tree: bool,
    /// The popup's tabbable element focused last.
    last_tabbable: Option<Element>,
    /// Ends the press under way after a task.
    pointer_timer: Option<TimeoutHandle>,
    /// Ends `inside_tree` after a task.
    blur_timer: Option<TimeoutHandle>,
}

/// The focus manager of one popup, for its guards.
#[derive(Clone, Copy)]
pub struct FocusTrap {
    options: FocusTrapOptions,
    state: StoredValue<TrapState, LocalStorage>,
    /// The portal the trap is created in, as Base UI's
    /// `usePortalContext`: known before the popup's element is in the page.
    portal: Option<PortalLink>,
}

impl FocusTrap {
    /// Whether the popup's guards are drawn, as Base UI draws them while
    /// the popup is in the page: around a modal popup, unless it leaves the
    /// focus in its text field trigger, and around a non-modal popup drawn
    /// in a portal.
    pub fn draws_guards(&self) -> bool {
        let is_mounted = self.options.mounted.get();
        if !is_mounted {
            return false;
        }
        if self.options.modal {
            let trigger = self.options.trigger.get();
            let untrapped = self.is_untrapped_combobox(trigger.as_ref());
            return !untrapped;
        }
        let is_in_portal = self.portal.is_some();
        if is_in_portal {
            return true;
        }
        let popup = self.options.popup.get();
        let link = popup.as_ref().and_then(portal_link_of);
        link.is_some()
    }

    /// Keeps the focus where it is once the popup has left the page, as
    /// Base UI does after a hover leaving the trigger closes it.
    pub fn skip_return_focus(&self) {
        self.change(|state| state.prevents_return = true);
    }

    /// The `on_focus` of the guard before the popup. In a modal popup, the
    /// focus goes to the popup's last tabbable element. In a non-modal one,
    /// the focus goes from the popup to the element before it, and from
    /// outside the portal into the popup.
    pub fn before_guard(&self) -> Callback<FocusEvent> {
        let trap = *self;
        Callback::new(move |event: FocusEvent| {
            trap.before_guard_focused(&event);
        })
    }

    /// The `on_focus` of the guard after the popup. In a modal popup, the
    /// focus goes to the popup's first tabbable element. In a non-modal
    /// one, the focus goes from the popup to the element after it, which
    /// closes the popup, and from outside the portal back into the popup.
    pub fn after_guard(&self) -> Callback<FocusEvent> {
        let trap = *self;
        Callback::new(move |event: FocusEvent| {
            trap.after_guard_focused(&event);
        })
    }

    fn before_guard_focused(&self, event: &FocusEvent) {
        let Some(popup) = self.options.popup.get_untracked() else {
            return;
        };
        if self.options.modal {
            let tabbable = tabbable_elements(&popup);
            let last = tabbable.last().cloned();
            enqueue_focus(last, FocusQueue::plain());
            return;
        }
        let Some(link) = portal_link_of(&popup) else {
            return;
        };
        let Some(node) = link.node.get_untracked() else {
            return;
        };
        self.change(|state| state.prevents_return = false);
        let from_outside = is_outside_event(event, &node);
        if from_outside {
            let trigger = self.options.trigger.get_untracked();
            let next = tabbable_beside_focus(TabDirection::Forward, trigger.as_ref());
            focus_element(next);
            return;
        }
        let previous = self.options.previous_focusable.get_untracked();
        let guard = link.before_outside.get_untracked().map(Element::from);
        let target = previous.or(guard);
        let target = target.and_then(|target| target.dyn_into::<HtmlElement>().ok());
        focus_element(target);
    }

    fn after_guard_focused(&self, event: &FocusEvent) {
        let Some(popup) = self.options.popup.get_untracked() else {
            return;
        };
        if self.options.modal {
            let tabbable = tabbable_elements(&popup);
            let first = tabbable.first().cloned();
            enqueue_focus(first, FocusQueue::plain());
            return;
        }
        let Some(link) = portal_link_of(&popup) else {
            return;
        };
        let Some(node) = link.node.get_untracked() else {
            return;
        };
        if self.options.close_on_focus_out {
            self.change(|state| state.prevents_return = true);
        }
        let from_outside = is_outside_event(event, &node);
        if from_outside {
            let trigger = self.options.trigger.get_untracked();
            let previous = tabbable_beside_focus(TabDirection::Backward, trigger.as_ref());
            focus_element(previous);
            return;
        }
        let next = self.options.next_focusable.get_untracked();
        let guard = link.after_outside.get_untracked().map(Element::from);
        let target = next.or(guard);
        let target = target.and_then(|target| target.dyn_into::<HtmlElement>().ok());
        focus_element(target);
    }

    /// Whether the popup leaves the focus in its trigger, a text field with
    /// the `combobox` role, as Base UI's `isUntrappedTypeableCombobox`.
    fn is_untrapped_combobox(&self, trigger: Option<&Element>) -> bool {
        let leaves_focus = matches!(self.options.initial_focus, FocusOnOpen::Unchanged);
        if !leaves_focus {
            return false;
        }
        is_typeable_combobox(trigger)
    }

    /// The elements outside the popup that count as inside it.
    fn inside_elements(&self) -> Vec<Element> {
        let Some(inside_elements) = self.options.inside_elements else {
            return Vec::new();
        };
        let elements = inside_elements.try_run(());
        elements.unwrap_or_default()
    }

    fn is_inside_tree(&self, element: &Element) -> bool {
        let Some(is_inside_tree) = self.options.is_inside_tree else {
            return false;
        };
        let answer = is_inside_tree.try_run(element.clone());
        answer.unwrap_or_default()
    }

    /// Changes what the focus manager remembers, unless it is gone.
    fn change(&self, change: impl FnOnce(&mut TrapState)) {
        let _ = self.state.try_update_value(change);
    }

    /// Reads what the focus manager remembers, or the default once it is
    /// gone.
    fn read<T: Default>(&self, read: impl FnOnce(&TrapState) -> T) -> T {
        let value = self.state.try_with_value(read);
        value.unwrap_or_default()
    }

    /// Marks a press under way, until the next task, as Base UI's
    /// `pointerDownTimeout`.
    fn press_started(&self) {
        self.change(|state| {
            state.is_pointer_down = true;
            let previous = state.pointer_timer.take();
            if let Some(previous) = previous {
                previous.clear();
            }
        });
        let trap = *self;
        let timer = set_timeout_with_handle(
            move || {
                trap.change(|state| state.is_pointer_down = false);
            },
            Duration::ZERO,
        );
        let timer = timer.ok();
        self.change(|state| state.pointer_timer = timer);
    }
}

/// A hidden element the Tab key reaches at one end of a popup, as Base UI's
/// `FocusGuard`. On Apple's systems in WebKit, where VoiceOver's cursor
/// focuses only buttons, it takes the `button` role once it is in the page,
/// so the cursor meets it too.
#[component]
pub fn FocusGuard(
    /// Moves the focus on, on `focusin` as React runs `onFocus`: after the
    /// portal around the guard has put its elements back in the Tab order.
    on_focus: Callback<FocusEvent>,
    /// Whether the guard stands where a portal sits, outside the popup, as
    /// Base UI's `data-type="outside"` guards do.
    #[prop(optional)]
    outside: bool,
    /// Whether the guard stands beside a popup's trigger, as the guards of
    /// Base UI's `useTriggerFocusGuards`, which carry no `data-type`.
    #[prop(optional)]
    untyped: bool,
    /// Holds the guard's element.
    #[prop(optional)]
    node_ref: NodeRef<Span>,
) -> impl IntoView {
    let data_type = guard_type(outside, untyped);
    let role = RwSignal::new(None::<&'static str>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_voice_over_path = is_apple_webkit();
        if is_voice_over_path {
            role.set(Some(BUTTON));
        }
    });
    let aria_hidden = move || {
        let has_role = role.get().is_some();
        let hides = !has_role;
        hides.then_some(TRUE)
    };
    view! {
        <span
            node_ref=node_ref
            data-type=data_type
            style=GUARD_STYLE
            aria-hidden=aria_hidden
            tabindex=0
            role=move || role.get()
            data-base-ui-focus-guard=PRESENT
            on:focusin=move |event| on_focus.run(event)
        ></span>
    }
}

fn guard_type(outside: bool, untyped: bool) -> Option<&'static str> {
    if untyped {
        return None;
    }
    if outside {
        return Some(OUTSIDE);
    }
    Some(INSIDE)
}

/// Whether the page runs in WebKit on macOS, iOS or iPadOS, where VoiceOver
/// may read it, as Base UI's `platform` flags tell.
fn is_apple_webkit() -> bool {
    let is_webkit = web_sys::css::supports_with_value(WEBKIT_PROPERTY, NONE).unwrap_or_default();
    if !is_webkit {
        return false;
    }
    let navigator = window().navigator();
    let platform = navigator.platform().unwrap_or_default();
    let platform = platform.to_lowercase();
    let touch_points = navigator.max_touch_points();
    is_apple_platform(&platform, touch_points)
}

/// Whether `platform`, lower case, names an Apple system: iOS, an iPad that
/// reports itself as a Mac, or macOS.
fn is_apple_platform(platform: &str, touch_points: i32) -> bool {
    let names_ios = platform == "ios";
    let names_device = platform.starts_with("ip");
    let is_mac_named = platform == "macintel";
    let has_touch = touch_points > 1;
    let is_ipad_as_mac = is_mac_named && has_touch;
    let is_ios = names_ios || names_device || is_ipad_as_mac;
    let is_mac = platform.starts_with("mac");
    is_ios || is_mac
}

/// Manages the focus of the popup that `options` describe while it is in
/// the page.
pub fn use_focus_trap(options: FocusTrapOptions) -> FocusTrap {
    let state = StoredValue::new_local(TrapState::default());
    let portal = use_context::<PortalLink>();
    let trap = FocusTrap {
        options,
        state,
        portal,
    };
    hide_page(trap);
    hold_tab_without_tabbables(trap);
    track_presses(trap);
    follow_focus_out(trap);
    tell_portal(trap);
    focus_on_open(trap);
    follow_return(trap);
    trap
}

/// Hides the rest of the page while the popup is open, as Base UI's two
/// `markOthers` calls do: from assistive technology around a modal popup,
/// and with the `data-base-ui-inert` marker around any popup.
fn hide_page(trap: FocusTrap) {
    let options = trap.options;
    let unmark = StoredValue::new_local(None::<Unmark>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_open = options.open.get();
        let is_mounted = options.mounted.get();
        let element = options.popup.get();
        let trigger = options.trigger.get();
        show_page(unmark);
        let hides = is_open && is_mounted;
        if !hides {
            return;
        }
        let Some(element) = element else {
            return;
        };
        let untrapped = trap.is_untrapped_combobox(trigger.as_ref());
        let kept = kept_elements(trap, &element, trigger.as_ref(), untrapped);
        let hides_from_readers = options.modal || untrapped;
        let marked = hide_others(&element, &kept, hides_from_readers);
        unmark.set_value(Some(marked));
    });
    on_cleanup(move || {
        show_page(unmark);
    });
}

fn show_page(unmark: StoredValue<Option<Unmark>, LocalStorage>) {
    let previous = unmark.try_update_value(Option::take).flatten();
    let Some(previous) = previous else {
        return;
    };
    previous.show();
}

/// The elements Base UI leaves to assistive technology besides the popup
/// and its guards: its portal's guards, the elements that count as inside
/// it, the elements beside it in the Tab order, and the text field that
/// keeps the focus. Read in an effect, which runs again as they change.
fn kept_elements(
    trap: FocusTrap,
    popup: &Element,
    trigger: Option<&Element>,
    untrapped: bool,
) -> Vec<Element> {
    let options = trap.options;
    let mut kept = Vec::new();
    let outside_guards = tracked_outside_guards(popup);
    kept.extend(outside_guards);
    let inside = trap.inside_elements();
    kept.extend(inside);
    let previous = options.previous_focusable.get();
    kept.extend(previous);
    let next = options.next_focusable.get();
    kept.extend(next);
    if untrapped {
        kept.extend(trigger.cloned());
    }
    kept
}

/// The guards the portal of the popup draws where it sits, read so the
/// effect that asks runs again once they are drawn.
fn tracked_outside_guards(popup: &Element) -> Vec<Element> {
    let Some(link) = portal_link_of(popup) else {
        return Vec::new();
    };
    let before = link.before_outside.get();
    let after = link.after_outside.get();
    guard_elements(before, after)
}

/// The guards the portal of the popup draws where it sits.
fn outside_guards_of(popup: &Element) -> Vec<Element> {
    let Some(link) = portal_link_of(popup) else {
        return Vec::new();
    };
    let before = link.before_outside.get_untracked();
    let after = link.after_outside.get_untracked();
    guard_elements(before, after)
}

fn guard_elements(
    before: Option<web_sys::HtmlSpanElement>,
    after: Option<web_sys::HtmlSpanElement>,
) -> Vec<Element> {
    let mut guards = Vec::new();
    for guard in [before, after].into_iter().flatten() {
        let element: Element = guard.into();
        guards.push(element);
    }
    guards
}

/// The node of the portal the popup is drawn in.
fn portal_node_of(popup: &Element) -> Option<Element> {
    let link = portal_link_of(popup)?;
    let node = link.node.get_untracked()?;
    Some(node.into())
}

/// Tells the portal the popup is drawn in about its focus manager while the
/// popup is in the page, as Base UI's `setFocusManagerState` does: the
/// portal draws its guards around a non-modal popup only.
fn tell_portal(trap: FocusTrap) {
    let options = trap.options;
    let told = StoredValue::new_local(None::<PortalLink>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_mounted = options.mounted.get();
        let element = options.popup.get();
        forget_portal(told);
        if !is_mounted {
            return;
        }
        let Some(element) = element else {
            return;
        };
        let Some(link) = portal_link_of(&element) else {
            return;
        };
        let state = FocusManagerState {
            modal: options.modal,
            close_on_focus_out: options.close_on_focus_out,
            open: options.open,
            popup: options.popup,
            trigger: options.trigger,
            on_focus_out: options.on_focus_out,
        };
        link.focus_manager.set(Some(state));
        told.set_value(Some(link));
    });
    on_cleanup(move || {
        forget_portal(told);
    });
}

fn forget_portal(told: StoredValue<Option<PortalLink>, LocalStorage>) {
    let previous = told.try_update_value(Option::take).flatten();
    let Some(previous) = previous else {
        return;
    };
    let _ = previous.focus_manager.try_set(None);
}

/// Holds the Tab key back while the focus is in a modal popup with nothing
/// to tab to, as Base UI's focus manager does, so the focus never lands on
/// a guard.
fn hold_tab_without_tabbables(trap: FocusTrap) {
    let options = trap.options;
    let listener = StoredValue::new_local(None::<Listener>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_mounted = options.mounted.get();
        let element = options.popup.get();
        let trigger = options.trigger.get();
        listener.set_value(None);
        let holds = is_mounted && options.modal;
        if !holds {
            return;
        }
        let untrapped = trap.is_untrapped_combobox(trigger.as_ref());
        if untrapped {
            return;
        }
        let Some(element) = element else {
            return;
        };
        let document = document();
        let held = Listener::new(&document, KEYDOWN, BUBBLE, move |event| {
            hold_tab(&element, &event);
        });
        listener.set_value(Some(held));
    });
    on_cleanup(move || {
        let _ = listener.try_set_value(None);
    });
}

fn hold_tab(popup: &Element, event: &Event) {
    let Some(key_event) = event.dyn_ref::<KeyboardEvent>() else {
        return;
    };
    let is_tab = key_event.key() == TAB;
    if !is_tab {
        return;
    }
    let active = document().active_element();
    let has_focus_inside = contains_element(Some(popup), active.as_ref());
    if !has_focus_inside {
        return;
    }
    let tabbable = tabbable_elements(popup);
    let has_nothing_to_tab_to = tabbable.is_empty();
    if !has_nothing_to_tab_to {
        return;
    }
    event.prevent_default();
    event.stop_propagation();
}

/// Follows the presses on the page while the popup is open, as Base UI's
/// focus manager does to tell a press outside from one inside, and to
/// notice a press on a click trigger.
fn track_presses(trap: FocusTrap) {
    let options = trap.options;
    let listeners = StoredValue::new_local(Vec::<Listener>::new());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_open = options.open.get();
        let is_mounted = options.mounted.get();
        listeners.update_value(Vec::clear);
        trap.clear_press_outside();
        let listens = is_open && is_mounted;
        if !listens {
            return;
        }
        let document = document();
        let pressed = Listener::new(&document, POINTER_DOWN, CAPTURE, move |event| {
            trap.pointer_pressed(&event);
        });
        let released = Listener::new(&document, POINTER_UP, CAPTURE, move |_| {
            trap.clear_press_outside();
        });
        let cancelled = Listener::new(&document, POINTER_CANCEL, CAPTURE, move |_| {
            trap.clear_press_outside();
        });
        listeners.set_value(vec![pressed, released, cancelled]);
    });
    on_cleanup(move || {
        let _ = listeners.try_update_value(Vec::clear);
    });
}

/// Closes a non-modal popup when the focus leaves it for an unrelated
/// element, and puts the focus back in a popup whose focused element left
/// the page, as Base UI's focus manager does with `closeOnFocusOut`.
fn follow_focus_out(trap: FocusTrap) {
    let options = trap.options;
    let listeners = StoredValue::new_local(Vec::<Listener>::new());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_mounted = options.mounted.get();
        let element = options.popup.get();
        let trigger = options.trigger.get();
        listeners.update_value(Vec::clear);
        let follows = is_mounted && options.close_on_focus_out;
        if !follows {
            return;
        }
        let mut attached = Vec::new();
        if let Some(trigger) = trigger {
            let left = Listener::new(&trigger, FOCUS_OUT, BUBBLE, move |event| {
                trap.focus_left(&event, true);
            });
            let pressed = Listener::new(&trigger, POINTER_DOWN, BUBBLE, move |_| {
                trap.press_started();
            });
            attached.push(left);
            attached.push(pressed);
        }
        if let Some(popup) = element {
            let entered = Listener::new(&popup, FOCUS_IN, BUBBLE, move |event| {
                trap.focus_entered(&event);
            });
            let left = Listener::new(&popup, FOCUS_OUT, BUBBLE, move |event| {
                trap.focus_left(&event, false);
            });
            attached.push(entered);
            attached.push(left);
            let is_in_portal = portal_link_of(&popup).is_some();
            if is_in_portal {
                let marked = Listener::new(&popup, FOCUS_OUT, CAPTURE, move |_| {
                    trap.mark_inside_tree();
                });
                attached.push(marked);
            }
        }
        listeners.set_value(attached);
    });
    on_cleanup(move || {
        let _ = listeners.try_update_value(Vec::clear);
    });
}

impl FocusTrap {
    fn pointer_pressed(&self, event: &Event) {
        let target = event.target();
        let target = target.and_then(|target| target.dyn_into::<Element>().ok());
        let is_inside = self.holds_press(target.as_ref());
        let is_outside = !is_inside;
        self.change(|state| state.pointer_down_outside = is_outside);
        let Some(target) = target else {
            return;
        };
        let click_trigger = target.closest(CLICK_TRIGGER_SELECTOR).ok().flatten();
        if click_trigger.is_some() {
            self.press_started();
        }
    }

    fn clear_press_outside(&self) {
        self.change(|state| state.pointer_down_outside = false);
    }

    /// Whether a press lands on the popup, its trigger, its portal or an
    /// element that counts as inside it.
    fn holds_press(&self, target: Option<&Element>) -> bool {
        let Some(target) = target else {
            return false;
        };
        let popup = self.options.popup.get_untracked();
        let in_popup = contains_element(popup.as_ref(), Some(target));
        if in_popup {
            return true;
        }
        let trigger = self.options.trigger.get_untracked();
        let on_trigger = contains_element(trigger.as_ref(), Some(target));
        if on_trigger {
            return true;
        }
        let node = popup.as_ref().and_then(portal_node_of);
        let in_portal = contains_element(node.as_ref(), Some(target));
        if in_portal {
            return true;
        }
        let inside = self.inside_elements();
        inside
            .iter()
            .any(|element| contains_element(Some(element), Some(target)))
    }

    fn focus_entered(&self, event: &Event) {
        let target = event.target();
        let target = target.and_then(|target| target.dyn_into::<HtmlElement>().ok());
        let Some(target) = target else {
            return;
        };
        let is_tabbable = is_tabbable(&target);
        if !is_tabbable {
            return;
        }
        let element: Element = target.into();
        self.change(|state| state.last_tabbable = Some(element));
    }

    /// Marks a focus change out of the popup in its portal, unless a press
    /// outside caused it, as Base UI's `markInsideReactTree`: the portal's
    /// guards close the popup when the Tab key leaves it.
    fn mark_inside_tree(&self) {
        let pressed_outside = self.read(|state| state.pointer_down_outside);
        if pressed_outside {
            return;
        }
        self.change(|state| {
            state.inside_tree = true;
            let previous = state.blur_timer.take();
            if let Some(previous) = previous {
                previous.clear();
            }
        });
        let trap = *self;
        let timer = set_timeout_with_handle(
            move || {
                trap.change(|state| state.inside_tree = false);
            },
            Duration::ZERO,
        );
        let timer = timer.ok();
        self.change(|state| state.blur_timer = timer);
    }

    /// The focus left the trigger or the popup, as Base UI's
    /// `handleFocusOutside` reads it a microtask later.
    fn focus_left(&self, event: &Event, from_trigger: bool) {
        let Some(event) = event.dyn_ref::<FocusEvent>() else {
            return;
        };
        let related = related_element(event);
        let target = event.target();
        let target = target.and_then(|target| target.dyn_into::<Element>().ok());
        let popup = self.options.popup.get_untracked();
        let was_in_popup = contains_element(popup.as_ref(), target.as_ref());
        let went_nowhere = related.is_none();
        let remembers_target = self.options.modal && went_nowhere && was_in_popup;
        if remembers_target {
            remember_focused(target.clone());
        }
        let trap = *self;
        let event = event.clone();
        queue_microtask(move || {
            trap.after_focus_left(&event, related, target, from_trigger);
        });
    }

    fn after_focus_left(
        &self,
        event: &FocusEvent,
        related: Option<Element>,
        target: Option<Element>,
        from_trigger: bool,
    ) {
        let is_related = self.is_related(related.as_ref());
        if !from_trigger {
            let stops = self.restore_focus(target.as_ref());
            if stops {
                return;
            }
        }
        let was_inside_tree = self.read(|state| state.inside_tree);
        if was_inside_tree {
            self.change(|state| state.inside_tree = false);
            return;
        }
        let trigger = self.options.trigger.get_untracked();
        let untrapped = self.is_untrapped_combobox(trigger.as_ref());
        let closes = untrapped || !self.options.modal;
        if !closes {
            return;
        }
        let Some(related) = related else {
            return;
        };
        if is_related {
            return;
        }
        let is_pointer_down = self.read(|state| state.is_pointer_down);
        if is_pointer_down {
            return;
        }
        let is_previous_focus = is_previously_focused(&related);
        let went_back = !untrapped && is_previous_focus;
        if went_back {
            return;
        }
        self.change(|state| state.prevents_return = true);
        let Some(on_focus_out) = self.options.on_focus_out else {
            return;
        };
        let _ = on_focus_out.try_run(event.clone());
    }

    /// Whether the focus moved to an element that leaves the popup open:
    /// the trigger, the popup, an element that holds it, its portal, an
    /// element that counts as inside it, one of its guards or of the
    /// elements beside it, or a popup of its tree.
    fn is_related(&self, related: Option<&Element>) -> bool {
        let Some(related) = related else {
            return false;
        };
        let trigger = self.options.trigger.get_untracked();
        let on_trigger = contains_element(trigger.as_ref(), Some(related));
        if on_trigger {
            return true;
        }
        let popup = self.options.popup.get_untracked();
        let in_popup = contains_element(popup.as_ref(), Some(related));
        if in_popup {
            return true;
        }
        let holds_popup = contains_element(Some(related), popup.as_ref());
        if holds_popup {
            return true;
        }
        let node = popup.as_ref().and_then(portal_node_of);
        let in_portal = contains_element(node.as_ref(), Some(related));
        if in_portal {
            return true;
        }
        let inside = self.inside_elements();
        let is_inside = inside
            .iter()
            .any(|element| contains_element(Some(element), Some(related)));
        if is_inside {
            return true;
        }
        let is_guard = self.is_related_guard(related, popup.as_ref());
        if is_guard {
            return true;
        }
        self.is_inside_tree(related)
    }

    fn is_related_guard(&self, related: &Element, popup: Option<&Element>) -> bool {
        let is_guard = related.has_attribute(GUARD_ATTRIBUTE);
        if !is_guard {
            return false;
        }
        let mut guards = Vec::new();
        if let Some(popup) = popup {
            let inside = guards_of(popup);
            guards.extend(inside);
            let outside = outside_guards_of(popup);
            guards.extend(outside);
        }
        let previous = self.options.previous_focusable.get_untracked();
        guards.extend(previous);
        let next = self.options.next_focusable.get_untracked();
        guards.extend(next);
        contains_same(&guards, related)
    }

    /// Puts the focus back in the popup when the focused element left the
    /// page, as Base UI's `restoreFocus`. Answers whether the focus manager
    /// stops there, as it does once the popup itself has the focus.
    fn restore_focus(&self, target: Option<&Element>) -> bool {
        let restore = self.options.restore_focus;
        if restore == RestoreFocus::Off {
            return false;
        }
        let is_visible = is_element_visible(target);
        if is_visible {
            return false;
        }
        let active = document().active_element();
        let body = document().body();
        let is_on_body = is_body(active.as_ref(), body.as_ref());
        if !is_on_body {
            return false;
        }
        let Some(popup) = self.options.popup.get_untracked() else {
            return false;
        };
        let popup_element = popup.dyn_ref::<HtmlElement>().cloned();
        if let Some(popup_element) = popup_element.clone() {
            let _ = popup_element.focus();
            if restore == RestoreFocus::Popup {
                // A press may remove the focused element as the browser
                // moves the focus to it: focusing again a frame later wins.
                request_animation_frame(move || {
                    let _ = popup_element.focus();
                });
                return true;
            }
        }
        let tabbable = tabbable_elements(&popup);
        let last_focused = self.read(|state| state.last_tabbable.clone());
        let still_tabbable = last_focused.and_then(|element| same_in(&tabbable, &element));
        let last = tabbable.last().cloned();
        let target = still_tabbable.or(last).or(popup_element);
        focus_element(target);
        false
    }

    /// Whether the focus is in the popup, in an element that counts as
    /// inside it, or in a popup of its tree.
    fn holds_focus(&self, popup: Option<&Element>, active: Option<&Element>) -> bool {
        let in_popup = contains_element(popup, active);
        if in_popup {
            return true;
        }
        let Some(active) = active else {
            return false;
        };
        let inside = self.inside_elements();
        let is_inside = inside
            .iter()
            .any(|element| contains_element(Some(element), Some(active)));
        if is_inside {
            return true;
        }
        self.is_inside_tree(active)
    }

    /// Gives the focus back once the popup has left the page, as Base UI's
    /// focus manager does as it unmounts: to the trigger, or to the element
    /// focused before the popup opened, a microtask later. Focus that moved
    /// out of the popup to an unrelated element stays there.
    fn return_focus(&self, session: ReturnSession) {
        let options = self.options;
        let active = document().active_element();
        let body = document().body();
        let in_tree = self.holds_focus(session.popup.as_ref(), active.as_ref());
        let returns = options.return_focus.try_get_untracked().unwrap_or(true);
        let closed_with = options.closed_with.try_get_untracked().flatten();
        let trigger = options.trigger.try_get_untracked().flatten();
        let return_element =
            return_element(trigger, session.focused_before, session.prefers_previous);
        let prevents = self.read(|state| state.prevents_return);
        self.change(|state| state.prevents_return = false);
        if !returns {
            return;
        }
        if prevents {
            return;
        }
        queue_microtask(move || {
            let Some(element) = return_element else {
                return;
            };
            let Some(target) = first_tabbable_of(&element) else {
                return;
            };
            let target_node: &web_sys::Node = target.as_ref();
            let is_on_target = active
                .as_ref()
                .is_some_and(|active| target_node.is_same_node(Some(active.as_ref())));
            let is_on_body = is_body(active.as_ref(), body.as_ref());
            let is_elsewhere = !is_on_target && !is_on_body;
            let moved_elsewhere = is_elsewhere && !in_tree;
            if moved_elsewhere {
                return;
            }
            let focus_options = FocusOptions::new();
            focus_options.set_prevent_scroll(true);
            let is_keyboard = closed_with == Some(InteractionType::Keyboard);
            if is_keyboard {
                let key = JsValue::from_str(FOCUS_VISIBLE);
                let _ = Reflect::set(&focus_options, &key, &JsValue::TRUE);
            }
            let _ = target.focus_with_options(&focus_options);
        });
    }
}

/// Where the focus was as a popup came into the page.
struct ReturnSession {
    focused_before: Option<Element>,
    popup: Option<Element>,
    /// The popup opened from the code: the focus goes back to the element
    /// focused before it rather than to the trigger.
    prefers_previous: bool,
}

/// Moves the focus into the popup each time it opens while in the page, as
/// Base UI's `initialFocus` effect does.
fn focus_on_open(trap: FocusTrap) {
    let options = trap.options;
    let shown = StoredValue::new_local(None::<Element>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_open = options.open.get();
        let is_mounted = options.mounted.get();
        let element = options.popup.get();
        let shows = is_open && is_mounted;
        let showing = element.filter(|_| shows);
        let previous = shown.get_value();
        shown.set_value(showing.clone());
        let Some(element) = showing else {
            return;
        };
        let is_same = is_same_element(previous.as_ref(), Some(&element));
        if is_same {
            return;
        }
        let is_html = element.is_instance_of::<HtmlElement>();
        if !is_html {
            return;
        }
        let active = document().active_element();
        let opened_with = options.opened_with.get_untracked();
        focus_initial(trap, element, active, opened_with);
    });
}

/// Moves the focus into the popup as it opens, a microtask later, to the
/// element the focus manager chooses.
fn focus_initial(
    trap: FocusTrap,
    popup: Element,
    before: Option<Element>,
    opened_with: Option<InteractionType>,
) {
    queue_microtask(move || {
        let choice = initial_target(trap.options.initial_focus, opened_with);
        let Some(choice) = choice else {
            return;
        };
        let had_focus_inside_before = contains_element(Some(&popup), before.as_ref());
        if had_focus_inside_before {
            return;
        }
        let element = initial_element(choice, &popup);
        let Some(element) = element else {
            return;
        };
        let active = document().active_element();
        let had_focus_inside = contains_element(Some(&popup), active.as_ref());
        let is_popup = popup.is_same_node(Some(element.as_ref()));
        let open = trap.options.open;
        let target: Element = element.clone().into();
        let should_focus = move || {
            let is_open = open.try_get_untracked().unwrap_or_default();
            if !is_open {
                return false;
            }
            if had_focus_inside {
                return true;
            }
            let active = document().active_element();
            let is_on_target = is_same_element(active.as_ref(), Some(&target));
            let is_in_popup = contains_element(Some(&popup), active.as_ref());
            let moved_inside = !is_on_target && is_in_popup;
            !moved_inside
        };
        let queue = FocusQueue {
            prevents_scroll: is_popup,
            should_focus: Some(Box::new(should_focus)),
        };
        enqueue_focus(Some(element), queue);
    });
}

/// The element the focus goes to, or `None` when it stays where it is.
fn initial_target(
    initial_focus: FocusOnOpen,
    opened_with: Option<InteractionType>,
) -> Option<InitialFocusTarget> {
    let target = match initial_focus {
        FocusOnOpen::FirstTabbable => InitialFocusTarget::FirstTabbable,
        FocusOnOpen::Unchanged => InitialFocusTarget::Unchanged,
        FocusOnOpen::Chosen(choose) => choose.try_run(opened_with)?,
    };
    let stays = matches!(target, InitialFocusTarget::Unchanged);
    if stays {
        return None;
    }
    Some(target)
}

fn initial_element(target: InitialFocusTarget, popup: &Element) -> Option<HtmlElement> {
    let popup_element = popup.dyn_ref::<HtmlElement>().cloned();
    let first = || {
        let tabbable = tabbable_elements(popup);
        let first = tabbable.into_iter().next();
        first.or_else(|| popup_element.clone())
    };
    match target {
        InitialFocusTarget::FirstTabbable => first(),
        InitialFocusTarget::Popup => popup_element.clone(),
        InitialFocusTarget::Element(element) => {
            let html = element.dyn_into::<HtmlElement>().ok();
            html.or_else(first)
        }
        InitialFocusTarget::Unchanged => None,
    }
}

/// The choice Base UI's dialog and popover make, its
/// `createDefaultInitialFocus`: the popup itself after a touch, so no
/// virtual keyboard opens, and its first tabbable element otherwise.
pub fn default_popup_focus(opened_with: Option<InteractionType>) -> InitialFocusTarget {
    let choice = initial_focus(opened_with);
    match choice {
        InitialFocus::Popup => InitialFocusTarget::Popup,
        InitialFocus::FirstTabbable => InitialFocusTarget::FirstTabbable,
    }
}

/// Remembers where the focus was as the popup comes into the page, and
/// gives it back once the popup has left, or once the focus manager goes
/// away while the popup is in the page.
fn follow_return(trap: FocusTrap) {
    let options = trap.options;
    let session = StoredValue::new_local(None::<ReturnSession>);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_mounted = options.mounted.get();
        let element = options.popup.get();
        let traps = is_mounted && element.is_some();
        let was_trapping = session.with_value(Option::is_some);
        if traps == was_trapping {
            return;
        }
        if !traps {
            end_session(trap, session);
            return;
        }
        let active = document().active_element();
        remember_focused(active.clone());
        let opened_with = options.opened_with.get_untracked();
        let prefers_previous = opened_with.is_none();
        let started = ReturnSession {
            focused_before: active,
            popup: element,
            prefers_previous,
        };
        session.set_value(Some(started));
    });
    on_cleanup(move || {
        end_session(trap, session);
    });
}

fn end_session(trap: FocusTrap, session: StoredValue<Option<ReturnSession>, LocalStorage>) {
    let ended = session.try_update_value(Option::take).flatten();
    let Some(ended) = ended else {
        return;
    };
    trap.return_focus(ended);
}

fn contains_element(container: Option<&Element>, element: Option<&Element>) -> bool {
    let Some(container) = container else {
        return false;
    };
    let Some(element) = element else {
        return false;
    };
    container.contains(Some(element.as_ref()))
}

fn is_same_element(first: Option<&Element>, second: Option<&Element>) -> bool {
    let Some(first) = first else {
        return false;
    };
    let Some(second) = second else {
        return false;
    };
    first.is_same_node(Some(second.as_ref()))
}

/// The element of `elements` that is `element`.
fn same_in(elements: &[HtmlElement], element: &Element) -> Option<HtmlElement> {
    let node: &web_sys::Node = element.as_ref();
    let found = elements
        .iter()
        .find(|candidate| node.is_same_node(Some(candidate.as_ref())));
    found.cloned()
}

fn related_element(event: &FocusEvent) -> Option<Element> {
    let related = event.related_target()?;
    related.dyn_into::<Element>().ok()
}

fn is_body(active: Option<&Element>, body: Option<&HtmlElement>) -> bool {
    let Some(active) = active else {
        return true;
    };
    let Some(body) = body else {
        return false;
    };
    let body_node: &web_sys::Node = body.as_ref();
    body_node.is_same_node(Some(active.as_ref()))
}

/// Whether the element is in the page and shown, as Base UI's
/// `isElementVisible` reads it.
fn is_element_visible(element: Option<&Element>) -> bool {
    let Some(element) = element else {
        return false;
    };
    let is_connected = element.is_connected();
    if !is_connected {
        return false;
    }
    let style = window().get_computed_style(element).ok().flatten();
    let Some(style) = style else {
        return false;
    };
    let visibility = style.get_property_value(VISIBILITY).unwrap_or_default();
    let is_hidden = HIDDEN_VISIBILITIES.contains(&visibility.as_str());
    if is_hidden {
        return false;
    }
    let key = JsValue::from_str(CHECK_VISIBILITY);
    let check = Reflect::get(element, &key).ok();
    let check = check.and_then(|check| check.dyn_into::<js_sys::Function>().ok());
    if let Some(check) = check {
        let answer = check.call0(element).ok();
        return answer.is_some_and(|answer| answer.is_truthy());
    }
    let display = style.get_property_value(DISPLAY).unwrap_or_default();
    !NO_BOX_DISPLAYS.contains(&display.as_str())
}

/// Whether the element is a text field with the `combobox` role, as Base
/// UI's `isTypeableCombobox` reads it.
fn is_typeable_combobox(element: Option<&Element>) -> bool {
    let Some(element) = element else {
        return false;
    };
    let is_html = element.is_instance_of::<HtmlElement>();
    if !is_html {
        return false;
    }
    let role = element.get_attribute(ROLE);
    let is_combobox = role.as_deref() == Some(COMBOBOX);
    if !is_combobox {
        return false;
    }
    element.matches(TYPEABLE_SELECTOR).unwrap_or_default()
}

/// The trigger when it is still in the page, or else the element focused
/// before the popup opened, the other way round for a popup opened from
/// the code, or else the element focused last before a popup opened.
fn return_element(
    trigger: Option<Element>,
    before: Option<Element>,
    prefers_previous: bool,
) -> Option<Element> {
    let connected_trigger = trigger.filter(is_in_page);
    let previous = before.filter(is_in_page);
    let previous = previous.filter(is_not_body);
    let chosen = if prefers_previous {
        previous.or(connected_trigger)
    } else {
        connected_trigger.or(previous)
    };
    chosen.or_else(previously_focused)
}

fn is_in_page(element: &Element) -> bool {
    element.is_connected()
}

fn is_not_body(element: &Element) -> bool {
    element.tag_name() != BODY
}

/// Remembers an element focused before a popup opened, as Base UI's
/// `addPreviouslyFocusedElement`, keeping the last ones still in the page.
fn remember_focused(element: Option<Element>) {
    PREVIOUSLY_FOCUSED.with_borrow_mut(|list| {
        list.retain(is_in_page);
        let Some(element) = element else {
            return;
        };
        let is_body = element.tag_name() == BODY;
        if is_body {
            return;
        }
        list.push(element);
        let overflow = list.len().saturating_sub(PREVIOUSLY_FOCUSED_LIMIT);
        list.drain(..overflow);
    });
}

/// The element focused last before a popup opened, still in the page.
fn previously_focused() -> Option<Element> {
    PREVIOUSLY_FOCUSED.with_borrow_mut(|list| {
        list.retain(is_in_page);
        list.last().cloned()
    })
}

fn is_previously_focused(element: &Element) -> bool {
    let previous = previously_focused();
    is_same_element(previous.as_ref(), Some(element))
}

/// The element itself when the Tab key reaches it, or its first tabbable
/// child, or the element.
fn first_tabbable_of(element: &Element) -> Option<HtmlElement> {
    let html = element.dyn_ref::<HtmlElement>()?.clone();
    let is_tabbable = is_tabbable(&html);
    if is_tabbable {
        return Some(html);
    }
    let inner = tabbable_elements(element);
    let first = inner.into_iter().next();
    first.or(Some(html))
}

fn is_tabbable(element: &HtmlElement) -> bool {
    let matches = element.matches(CANDIDATE_SELECTOR).unwrap_or_default();
    if !matches {
        return false;
    }
    let candidate = candidate_of(element, None);
    let candidates = [candidate];
    let positions = tabbable_positions(&candidates);
    !positions.is_empty()
}

/// How a queued focus behaves.
struct FocusQueue {
    prevents_scroll: bool,
    /// Asked in the frame: the focus moves only if it answers `true`.
    should_focus: Option<Box<dyn Fn() -> bool>>,
}

impl FocusQueue {
    fn plain() -> Self {
        Self {
            prevents_scroll: false,
            should_focus: None,
        }
    }
}

/// Focuses `element` in the next frame, in place of any focus queued
/// before, as Base UI's `enqueueFocus`.
fn enqueue_focus(element: Option<HtmlElement>, queue: FocusQueue) {
    QUEUED_FOCUS.with_borrow_mut(|queued| {
        let previous = queued.take();
        if let Some(previous) = previous {
            previous.cancel();
        }
    });
    let Some(element) = element else {
        return;
    };
    let handle = request_animation_frame_with_handle(move || {
        let allowed = queue.should_focus.as_ref().is_none_or(|should| should());
        if !allowed {
            return;
        }
        let options = FocusOptions::new();
        options.set_prevent_scroll(queue.prevents_scroll);
        let _ = element.focus_with_options(&options);
    });
    let handle = handle.ok();
    QUEUED_FOCUS.with_borrow_mut(|queued| {
        *queued = handle;
    });
}

fn focus_element(element: Option<HtmlElement>) {
    let Some(element) = element else {
        return;
    };
    let _ = element.focus();
}

/// Which way the Tab key goes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TabDirection {
    Forward,
    Backward,
}

/// The element the Tab key reaches from the focused one in the whole page,
/// or `reference` at either end, as Base UI's `getNextTabbable` and
/// `getPreviousTabbable` find it.
pub(crate) fn tabbable_beside_focus(
    direction: TabDirection,
    reference: Option<&Element>,
) -> Option<HtmlElement> {
    let found = tabbable_in_page(direction);
    if found.is_some() {
        return found;
    }
    let reference = reference?;
    reference.dyn_ref::<HtmlElement>().cloned()
}

fn tabbable_in_page(direction: TabDirection) -> Option<HtmlElement> {
    let body = document().body()?;
    let tabbable = tabbable_elements(&body);
    let count = tabbable.len();
    if count == 0 {
        return None;
    }
    let active = document().active_element();
    let position = position_of(&tabbable, active.as_ref());
    let next = step_from(position, direction, count)?;
    tabbable.get(next).cloned()
}

fn position_of(elements: &[HtmlElement], element: Option<&Element>) -> Option<usize> {
    let element = element?;
    let node: &web_sys::Node = element.as_ref();
    elements
        .iter()
        .position(|candidate| node.is_same_node(Some(candidate.as_ref())))
}

/// The position after or before `position` in a list of `count`, or the
/// first or the last when the focus is not in the list.
fn step_from(position: Option<usize>, direction: TabDirection, count: usize) -> Option<usize> {
    let forward = direction == TabDirection::Forward;
    let Some(position) = position else {
        if forward {
            return Some(0);
        }
        return Some(count - 1);
    };
    if forward {
        return Some(position + 1);
    }
    position.checked_sub(1)
}

/// Whether a focus event comes from, or goes to, an element outside
/// `container`, as Base UI's `isOutsideEvent` reads it.
pub(crate) fn is_outside_event(event: &FocusEvent, container: &Element) -> bool {
    let related = event.related_target();
    let related = related.and_then(|target| target.dyn_into::<web_sys::Node>().ok());
    let Some(related) = related else {
        return true;
    };
    !container.contains(Some(&related))
}

/// Takes the elements of `container` out of the Tab order, keeping their
/// tab index in `data-tabindex`, as Base UI's `disableFocusInside`.
pub(crate) fn disable_focus_inside(container: &Element) {
    let tabbable = tabbable_elements(container);
    for element in tabbable {
        let tab_index = element.get_attribute(TAB_INDEX_ATTRIBUTE);
        let kept = tab_index.unwrap_or_default();
        let _ = element.set_attribute(TAB_INDEX_COPY_ATTRIBUTE, &kept);
        let _ = element.set_attribute(TAB_INDEX_ATTRIBUTE, OUT_OF_TAB_ORDER);
    }
}

/// Gives the elements of `container` their tab index back, as Base UI's
/// `enableFocusInside`.
pub(crate) fn enable_focus_inside(container: &Element) {
    let Ok(found) = container.query_selector_all(TAB_INDEX_COPY_SELECTOR) else {
        return;
    };
    for index in 0..found.length() {
        let Some(node) = found.item(index) else {
            continue;
        };
        let Ok(element) = node.dyn_into::<Element>() else {
            continue;
        };
        let kept = element.get_attribute(TAB_INDEX_COPY_ATTRIBUTE);
        let kept = kept.unwrap_or_default();
        let _ = element.remove_attribute(TAB_INDEX_COPY_ATTRIBUTE);
        if kept.is_empty() {
            let _ = element.remove_attribute(TAB_INDEX_ATTRIBUTE);
            continue;
        }
        let _ = element.set_attribute(TAB_INDEX_ATTRIBUTE, &kept);
    }
}

/// The guard drawn just before or just after the popup's element.
pub(crate) fn inside_guard(popup: &Element, direction: TabDirection) -> Option<HtmlElement> {
    let sibling = match direction {
        TabDirection::Backward => popup.previous_element_sibling(),
        TabDirection::Forward => popup.next_element_sibling(),
    };
    let sibling = sibling?;
    let is_guard = sibling.has_attribute(GUARD_ATTRIBUTE);
    if !is_guard {
        return None;
    }
    sibling.dyn_into::<HtmlElement>().ok()
}

/// The elements of `container` the Tab key reaches, in order, as Base UI's
/// `tabbable` finds them.
pub(crate) fn tabbable_elements(container: &Element) -> Vec<HtmlElement> {
    let Ok(found) = container.query_selector_all(CANDIDATE_SELECTOR) else {
        return Vec::new();
    };
    let mut elements = Vec::new();
    for index in 0..found.length() {
        let Some(node) = found.item(index) else {
            continue;
        };
        let Ok(element) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        elements.push(element);
    }
    let mut groups = Vec::new();
    for element in &elements {
        let group = radio_group(element);
        groups.push(group);
    }
    let mut candidates = Vec::new();
    for (element, group) in elements.iter().zip(&groups) {
        let candidate = candidate_of(element, group.as_deref());
        candidates.push(candidate);
    }
    let positions = tabbable_positions(&candidates);
    let mut tabbable = Vec::new();
    for position in positions {
        let element = elements[position].clone();
        tabbable.push(element);
    }
    tabbable
}

fn candidate_of<'a>(element: &HtmlElement, group: Option<&'a str>) -> TabCandidate<'a> {
    let tab_index = tab_index_of(element);
    let is_focusable = is_focusable(element);
    let is_checked = is_checked(element);
    TabCandidate {
        tab_index,
        is_focusable,
        radio_group: group,
        is_checked,
    }
}

/// The tab index the `tabbable` library reads: 0 for a `<details>`, an
/// `<audio>` or a `<video>` without one, and for an editable element.
fn tab_index_of(element: &HtmlElement) -> i32 {
    let tab_index = element.tab_index();
    let is_negative = tab_index < 0;
    if !is_negative {
        return tab_index;
    }
    let has_attribute = element.has_attribute(TAB_INDEX_ATTRIBUTE);
    if has_attribute {
        return tab_index;
    }
    let tag = element.tag_name();
    let reads_zero = ZERO_TAB_INDEX_TAGS.contains(&tag.as_str());
    let is_editable = element.is_content_editable();
    let counts_as_zero = reads_zero || is_editable;
    if counts_as_zero {
        return 0;
    }
    tab_index
}

/// Whether the element can take the focus: enabled, shown, outside an
/// inert subtree and a closed `<details>`.
fn is_focusable(element: &HtmlElement) -> bool {
    let is_disabled = property_is_true(element, DISABLED);
    if is_disabled {
        return false;
    }
    let is_inert = element.matches(INERT_SUBTREE).unwrap_or_default();
    if is_inert {
        return false;
    }
    let is_hidden_input = element.matches(HIDDEN_INPUT).unwrap_or_default();
    if is_hidden_input {
        return false;
    }
    let is_hidden = is_hidden(element);
    if is_hidden {
        return false;
    }
    let is_details_with_summary = is_details_with_summary(element);
    if is_details_with_summary {
        return false;
    }
    !is_disabled_by_fieldset(element)
}

fn is_hidden(element: &HtmlElement) -> bool {
    let style = window().get_computed_style(element).ok().flatten();
    let visibility = style.and_then(|style| style.get_property_value(VISIBILITY).ok());
    let is_invisible = visibility.as_deref() == Some(HIDDEN);
    if is_invisible {
        return true;
    }
    let is_direct_summary = element.matches(DIRECT_SUMMARY).unwrap_or_default();
    let in_closed_details = closed_details_hides(element, is_direct_summary);
    if in_closed_details {
        return true;
    }
    let rectangles = element.get_client_rects();
    rectangles.length() == 0
}

fn closed_details_hides(element: &HtmlElement, is_direct_summary: bool) -> bool {
    if !is_direct_summary {
        return element.matches(CLOSED_DETAILS).unwrap_or_default();
    }
    let Some(details) = element.parent_element() else {
        return false;
    };
    details.matches(CLOSED_DETAILS).unwrap_or_default()
}

fn is_details_with_summary(element: &HtmlElement) -> bool {
    let is_details = element.tag_name() == DETAILS;
    if !is_details {
        return false;
    }
    let summary = element.query_selector(SUMMARY_CHILD).ok().flatten();
    summary.is_some()
}

fn is_disabled_by_fieldset(element: &HtmlElement) -> bool {
    let fieldset = element.closest(DISABLED_FIELDSET).ok().flatten();
    let Some(fieldset) = fieldset else {
        return false;
    };
    let legend = fieldset.query_selector(FIRST_LEGEND).ok().flatten();
    let Some(legend) = legend else {
        return true;
    };
    !legend.contains(Some(element.as_ref()))
}

fn property_is_true(element: &HtmlElement, name: &str) -> bool {
    let key = JsValue::from_str(name);
    let value = Reflect::get(element, &key);
    value.is_ok_and(|value| value.is_truthy())
}

/// The radio group of a named radio button, with its form.
fn radio_group(element: &HtmlElement) -> Option<String> {
    let is_input = element.tag_name() == INPUT;
    if !is_input {
        return None;
    }
    let input = element.dyn_ref::<web_sys::HtmlInputElement>()?;
    let is_radio = input.type_() == RADIO;
    if !is_radio {
        return None;
    }
    let name = input.name();
    if name.is_empty() {
        return None;
    }
    let form = input.form().map(|form| form.id()).unwrap_or_default();
    let group = format!("{form}\u{0}{name}");
    Some(group)
}

fn is_checked(element: &HtmlElement) -> bool {
    let Some(input) = element.dyn_ref::<web_sys::HtmlInputElement>() else {
        return false;
    };
    input.checked()
}

/// The marks one open popup put on the rest of the page.
struct Unmark {
    hidden: Vec<Element>,
    marked: Vec<Element>,
}

impl Unmark {
    /// Takes the marks off, showing what no other popup hides.
    fn show(self) {
        MARKS.with_borrow_mut(|marks| {
            for element in &self.hidden {
                let count = decrement(&marks.hidden, element);
                if count > 0 {
                    continue;
                }
                let was_hidden_by_page = marks.hidden_by_page.has(element);
                if !was_hidden_by_page {
                    let _ = element.remove_attribute(ARIA_HIDDEN);
                }
                marks.hidden_by_page.delete(element);
            }
            for element in &self.marked {
                let count = decrement(&marks.marked, element);
                if count == 0 {
                    let _ = element.remove_attribute(MARKER);
                }
            }
            marks.locks = marks.locks.saturating_sub(1);
            let is_last = marks.locks == 0;
            if is_last {
                *marks = Marks::new();
            }
        });
    }
}

/// Marks everything outside the popup and the portals inside its own, as
/// Base UI's two `markOthers` calls: the `data-base-ui-inert` marker on all
/// but the popup and, when `hides_from_readers`, `aria-hidden` on all but
/// the popup, its guards, the `kept` elements and the page's live regions.
fn hide_others(popup: &Element, kept: &[Element], hides_from_readers: bool) -> Unmark {
    let nested_portals = nested_portals(popup);
    let mut kept_for_marking = vec![popup.clone()];
    kept_for_marking.extend(nested_portals);
    let marked = others(&kept_for_marking);
    let hidden = hidden_others(popup, &kept_for_marking, kept, hides_from_readers);
    MARKS.with_borrow_mut(|marks| {
        for element in &hidden {
            let count = increment(&marks.hidden, element);
            let attribute = element.get_attribute(ARIA_HIDDEN);
            let is_hidden_already = attribute.is_some_and(|value| value != FALSE);
            let was_hidden_by_page = count == 1 && is_hidden_already;
            if was_hidden_by_page {
                marks.hidden_by_page.add(element);
            }
            if !is_hidden_already {
                let _ = element.set_attribute(ARIA_HIDDEN, TRUE);
            }
        }
        for element in &marked {
            let count = increment(&marks.marked, element);
            if count == 1 {
                let _ = element.set_attribute(MARKER, PRESENT);
            }
        }
        marks.locks += 1;
    });
    Unmark { hidden, marked }
}

/// The elements hidden from assistive technology around the popup: none,
/// unless it `hides`.
fn hidden_others(
    popup: &Element,
    marked_kept: &[Element],
    kept: &[Element],
    hides: bool,
) -> Vec<Element> {
    if !hides {
        return Vec::new();
    }
    let mut kept_for_hiding = marked_kept.to_vec();
    let guards = guards_of(popup);
    kept_for_hiding.extend(guards);
    kept_for_hiding.extend(kept.iter().cloned());
    let live_regions = live_regions();
    kept_for_hiding.extend(live_regions);
    others(&kept_for_hiding)
}

/// The portals drawn inside the popup's own portal, such as a nested
/// dialog's.
fn nested_portals(popup: &Element) -> Vec<Element> {
    let mut portals = Vec::new();
    let own_portal = popup.closest(PORTAL_SELECTOR).ok().flatten();
    let Some(own_portal) = own_portal else {
        return portals;
    };
    let Ok(found) = own_portal.query_selector_all(PORTAL_SELECTOR) else {
        return portals;
    };
    for index in 0..found.length() {
        let Some(node) = found.item(index) else {
            continue;
        };
        let Ok(element) = node.dyn_into::<Element>() else {
            continue;
        };
        portals.push(element);
    }
    portals
}

/// The page's live regions, which keep their announcements behind a modal
/// popup.
fn live_regions() -> Vec<Element> {
    let mut regions = Vec::new();
    let Some(body) = document().body() else {
        return regions;
    };
    let Ok(found) = body.query_selector_all(LIVE_REGION_SELECTOR) else {
        return regions;
    };
    for index in 0..found.length() {
        let Some(node) = found.item(index) else {
            continue;
        };
        let Ok(element) = node.dyn_into::<Element>() else {
            continue;
        };
        regions.push(element);
    }
    regions
}

fn guards_of(popup: &Element) -> Vec<Element> {
    let mut guards = Vec::new();
    let before = popup.previous_element_sibling();
    let after = popup.next_element_sibling();
    for sibling in [before, after].into_iter().flatten() {
        let is_guard = sibling.has_attribute(GUARD_ATTRIBUTE);
        if is_guard {
            guards.push(sibling);
        }
    }
    guards
}

/// The elements of `<body>` beside the branches that lead to `kept`, as
/// Floating UI's `markOthers` walks them.
fn others(kept: &[Element]) -> Vec<Element> {
    let mut found = Vec::new();
    let Some(body) = document().body() else {
        return found;
    };
    let mut on_path = Vec::new();
    for element in kept {
        let mut current = Some(element.clone());
        while let Some(node) = current {
            on_path.push(node.clone());
            current = node.parent_element();
        }
    }
    walk(body.as_ref(), kept, &on_path, &mut found);
    found
}

fn walk(parent: &Element, kept: &[Element], on_path: &[Element], found: &mut Vec<Element>) {
    let is_kept = contains_same(kept, parent);
    if is_kept {
        return;
    }
    let children = parent.children();
    for index in 0..children.length() {
        let Some(child) = children.item(index) else {
            continue;
        };
        let is_script = child.tag_name() == SCRIPT;
        if is_script {
            continue;
        }
        let leads_to_kept = contains_same(on_path, &child);
        if leads_to_kept {
            walk(&child, kept, on_path, found);
            continue;
        }
        found.push(child);
    }
}

fn contains_same(elements: &[Element], element: &Element) -> bool {
    let node: &web_sys::Node = element.as_ref();
    elements
        .iter()
        .any(|candidate| node.is_same_node(Some(candidate.as_ref())))
}

fn increment(map: &WeakMap, element: &Element) -> u32 {
    let current = count_in(map, element);
    let next = current + 1;
    let value = JsValue::from(next);
    map.set(element, &value);
    next
}

fn decrement(map: &WeakMap, element: &Element) -> u32 {
    let current = count_in(map, element);
    let next = current.saturating_sub(1);
    let value = JsValue::from(next);
    map.set(element, &value);
    next
}

fn count_in(map: &WeakMap, element: &Element) -> u32 {
    let value = map.get(element);
    let number = value.as_f64().unwrap_or_default();
    number as u32
}
