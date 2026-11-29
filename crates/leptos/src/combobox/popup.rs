//! The combobox's portal, positioner, popup, list and empty state.

use leptos::attribute_interceptor::AttributeInterceptor;
use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::popup::{InteractionType, OpenChangeReason, closed_attribute, open_attribute};
use web_sys::{Element, Event};

use super::input::DismissButton;
use super::{Combobox, ElementSignal, ItemLabel, TRUE, use_combobox};
use crate::button::presence;
use crate::focus_trap::{
    FocusGuard, FocusOnOpen, FocusTrapOptions, InitialFocusTarget, use_focus_trap,
};
use crate::internal_backdrop::InternalBackdrop;
use crate::menu::{NO_TRANSITION_STYLE, fills_viewport, holds, positioner_style};
use crate::motion::TransitionPresence;
use crate::portal::Portal;
use crate::position::{
    Align, AnchorPosition, DROPDOWN_COLLISION_AVOIDANCE, PositionerOptions, Side,
    use_anchor_position,
};
use crate::scroll_lock::use_scroll_lock;

const PRESENTATION: &str = "presentation";
const DIALOG: &str = "dialog";
const LISTBOX: &str = "listbox";
const STATUS: &str = "status";
const POLITE: &str = "polite";
const PRESENT: &str = "";

/// Draws its children in a portal while the list is in the page, as Base
/// UI's `Combobox.Portal`.
#[component]
pub fn ComboboxPortal(children: ChildrenFn) -> impl IntoView {
    let combobox = use_combobox().combobox;
    let is_mounted = move || combobox.is_mounted();
    view! {
        <Show when=is_mounted>
            {
                let children = children.clone();
                view! { <Portal>{children()}</Portal> }
            }
        </Show>
    }
}

/// Where the positioner placed the popup. An input drawn inside the
/// positioner learns from it that it stands inside the popup.
#[derive(Clone, Copy)]
pub(super) struct Placement {
    anchored: AnchorPosition,
}

/// The positioner's node: the combobox's state and its placement both
/// follow it.
#[derive(Clone, Copy)]
struct PositionerNode {
    element: ElementSignal,
    anchored: AnchorPosition,
}

impl<E: ElementType> NodeRefContainer<E> for PositionerNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
        let node = self.anchored.positioner_node();
        NodeRefContainer::<E>::load(node, element);
    }
}

/// The element the popup lines up with, as Base UI's `ComboboxPositioner`
/// picks it: the trigger when the input is inside the popup, else the
/// input's group, or the input.
fn anchor_of(combobox: Combobox) -> Option<Element> {
    let inside_popup = combobox.input_inside_popup.get();
    if inside_popup {
        return combobox.trigger.get();
    }
    let group = combobox.input_group.get();
    group.or_else(|| combobox.input.get())
}

/// The element a modal combobox's backdrop leaves uncovered: the input's
/// group, the input, or the trigger.
fn cutout_of(combobox: Combobox) -> Option<Element> {
    let group = combobox.input_group.get();
    let input = group.or_else(|| combobox.input.get());
    input.or_else(|| combobox.trigger.get())
}

/// Places the popup below the input or the trigger, as Base UI's
/// `Combobox.Positioner`, over the transparent layer that catches the
/// presses outside a modal combobox. It locks the page's scroll while a
/// modal combobox is open.
#[component]
pub fn ComboboxPositioner(
    /// The side of the anchor the popup goes on.
    #[prop(optional)]
    side: Option<Side>,
    /// The gap between the anchor and the popup, in pixels.
    #[prop(optional)]
    side_offset: f64,
    /// How the popup lines up with the anchor along the side.
    #[prop(optional)]
    align: Option<Align>,
    /// How far the popup moves along the side, in pixels.
    #[prop(optional)]
    align_offset: f64,
    /// The positioner's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let combobox = use_combobox().combobox;
    let options = PositionerOptions {
        side: side.unwrap_or(Side::Bottom),
        side_offset,
        align: align.unwrap_or(Align::Center),
        align_offset,
        collision_avoidance: DROPDOWN_COLLISION_AVOIDANCE,
        ..PositionerOptions::default()
    };
    let anchored = use_anchor_position(options);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let anchor = anchor_of(combobox);
        anchored.set_anchor(anchor);
    });
    Effect::new(move |_| {
        let placed = anchored.side().as_str();
        combobox.side.set(Some(placed));
    });
    lock_scroll(combobox);
    let open = move || {
        let is_open = combobox.open.get();
        open_attribute(is_open)
    };
    let closed = move || {
        let is_open = combobox.open.get();
        closed_attribute(is_open)
    };
    let style = move || {
        let is_open = combobox.open.get();
        let base = anchored.positioner_style();
        let starting = combobox.transition.starting_style();
        let is_starting = starting.is_some();
        positioner_style(base, !is_open, is_starting)
    };
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let anchor_hidden = move || {
        let is_hidden = anchored.anchor_hidden();
        presence(is_hidden)
    };
    let empty = move || {
        let is_empty = combobox.is_list_empty();
        presence(is_empty)
    };
    let draws_backdrop = move || {
        let is_mounted = combobox.is_mounted();
        is_mounted && combobox.modal
    };
    let closing = Signal::derive(move || !combobox.open.get());
    let cutout = Signal::derive_local(move || cutout_of(combobox));
    let node = PositionerNode {
        element: combobox.positioner,
        anchored,
    };
    let placement = Placement { anchored };
    on_cleanup(move || {
        let _ = combobox.positioner.try_set(None);
        let _ = combobox.side.try_set(None);
    });
    view! {
        <Show when=draws_backdrop>
            <InternalBackdrop inert=closing cutout=cutout/>
        </Show>
        <div
            node_ref=node
            role=PRESENTATION
            style=style
            class=move || class.get()
            data-open=open
            data-closed=closed
            data-anchor-hidden=anchor_hidden
            data-side=side_name
            data-align=align_name
            data-empty=empty
        >
            <Provider value=placement>{children()}</Provider>
        </div>
    }
}

/// Locks the page's scroll while a modal combobox is open, as Base UI's
/// `useAnchoredPopupScrollLock`: a list a finger opened locks it only when
/// it is as wide as the viewport.
fn lock_scroll(combobox: Combobox) {
    let touch_fills = RwSignal::new(false);
    let wants_lock = Signal::derive(move || {
        let is_open = combobox.open.get();
        is_open && combobox.modal
    });
    let is_touch_open = Signal::derive(move || {
        let method = combobox.open_method.get();
        method == Some(InteractionType::Touch)
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let wants = wants_lock.get();
        let is_touch = is_touch_open.get();
        let positioner = combobox.positioner.get();
        let measures = wants && is_touch;
        let fills = measures && fills_viewport(positioner.as_ref());
        touch_fills.set(fills);
    });
    let locks = Signal::derive(move || {
        let wants = wants_lock.get();
        let is_touch = is_touch_open.get();
        let fills = touch_fills.get();
        let allows = !is_touch || fills;
        wants && allows
    });
    use_scroll_lock(locks);
}

/// The popup's node: the combobox's state and its transition both follow
/// it.
#[derive(Clone, Copy)]
struct PopupNode {
    element: ElementSignal,
    transition: TransitionPresence,
}

impl<E: ElementType> NodeRefContainer<E> for PopupNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
        let node = self.transition.node();
        NodeRefContainer::<E>::load(node, element);
    }
}

/// The box that holds the list, as Base UI's `Combobox.Popup`. With the
/// input inside it, it is a dialog that takes the focus into the input as
/// it opens and gives it back to the trigger; with the input outside, the
/// focus stays in the input. Attributes given to it land on its `<div>`.
#[component]
pub fn ComboboxPopup(
    /// The popup's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let combobox = use_combobox().combobox;
    let placement = use_context::<Placement>();
    let placement = placement.expect("ComboboxPopup is drawn inside ComboboxPositioner");
    let anchored = placement.anchored;
    let inside_popup = combobox.input_inside_popup;
    let id = move || {
        let is_inside = inside_popup.get();
        is_inside.then(|| combobox.popup_id())
    };
    let role = move || {
        let is_inside = inside_popup.get();
        popup_role_of(is_inside)
    };
    let open = move || {
        let is_open = combobox.open.get();
        open_attribute(is_open)
    };
    let closed = move || {
        let is_open = combobox.open.get();
        closed_attribute(is_open)
    };
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let anchor_hidden = move || {
        let is_hidden = anchored.anchor_hidden();
        presence(is_hidden)
    };
    let empty = move || {
        let is_empty = combobox.is_list_empty();
        presence(is_empty)
    };
    let starting = move || combobox.transition.starting_style();
    let ending = move || combobox.transition.ending_style();
    let style = move || {
        let starting = combobox.transition.starting_style();
        starting.map(|_| NO_TRANSITION_STYLE)
    };
    let focus = move |event: ev::FocusEvent| popup_focus(combobox, &event);
    let node = PopupNode {
        element: combobox.popup,
        transition: combobox.transition,
    };
    on_cleanup(move || {
        let _ = combobox.popup.try_set(None);
    });
    let trap = use_focus_trap(trap_options(combobox));
    let before_guard = move || {
        let draws = trap.draws_guards();
        draws.then(|| view! { <FocusGuard on_focus=trap.before_guard()/> })
    };
    let after_guard = move || {
        let draws = trap.draws_guards();
        draws.then(|| view! { <FocusGuard on_focus=trap.after_guard()/> })
    };
    let draws_dismiss = move || {
        let is_inside = inside_popup.get();
        let manages_focus = !is_inside || combobox.modal;
        manages_focus
            .then(|| view! { <DismissButton combobox=combobox element=combobox.end_dismiss/> })
    };
    view! {
        <AttributeInterceptor let:attrs>
            {before_guard}
            <div
                node_ref=node
                id=id
                role=role
                tabindex=-1
                {..attrs}
                data-base-ui-focusable=PRESENT
                style=style
                class=move || class.get()
                data-open=open
                data-closed=closed
                data-side=side_name
                data-align=align_name
                data-anchor-hidden=anchor_hidden
                data-empty=empty
                data-starting-style=starting
                data-ending-style=ending
                on:focusin=focus
            >
                {children()}
            </div>
            {draws_dismiss}
            {after_guard}
        </AttributeInterceptor>
    }
}

fn popup_role_of(inside_popup: bool) -> &'static str {
    if inside_popup {
        return DIALOG;
    }
    PRESENTATION
}

/// The focus that lands on the popup or its list goes on to the input,
/// unless a finger opened the list.
fn popup_focus(combobox: Combobox, event: &ev::FocusEvent) {
    let method = combobox.open_method.get_untracked();
    let is_touch = method == Some(InteractionType::Touch);
    if is_touch {
        return;
    }
    let target = event.target();
    let target = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(target) = target else {
        return;
    };
    let current = event.current_target();
    let current = current.and_then(|current| current.dyn_into::<Element>().ok());
    let is_popup = current.as_ref() == Some(&target);
    let list = combobox.list.get_untracked();
    let in_list = holds(list.as_ref(), &target);
    let moves_on = is_popup || in_list;
    if !moves_on {
        return;
    }
    combobox.focus_input();
}

/// The focus of a combobox's popup, as Base UI's `ComboboxPopup` sets up
/// `FloatingFocusManager`: a popup that holds the input is a non-modal
/// dialog whose input takes the focus, and the focus goes back to the
/// trigger; a popup below its input leaves the focus in the input.
fn trap_options(combobox: Combobox) -> FocusTrapOptions {
    let inside_popup = combobox.input_inside_popup.get_untracked();
    let modal = !inside_popup || combobox.modal;
    let mounted = Signal::derive(move || combobox.is_mounted());
    let initial_focus = initial_focus_of(combobox, inside_popup);
    let reference = reference_of(combobox, inside_popup);
    let on_focus_out = Callback::new(move |event: ev::FocusEvent| {
        let event: Event = event.into();
        combobox.set_open(false, OpenChangeReason::FocusOut, Some(event), false);
    });
    let inside_elements = Callback::new(move |()| dismiss_elements(combobox));
    FocusTrapOptions {
        open: combobox.open,
        mounted,
        popup: combobox.popup.into(),
        trigger: reference,
        opened_with: combobox.open_method.into(),
        closed_with: combobox.closed_with.into(),
        modal,
        initial_focus,
        return_focus: Signal::stored(inside_popup),
        close_on_focus_out: true,
        on_focus_out: Some(on_focus_out),
        previous_focusable: reference,
        inside_elements: Some(inside_elements),
        ..FocusTrapOptions::new()
    }
}

/// The element the popup belongs to: the trigger when the input is inside
/// the popup, else the input.
fn reference_of(combobox: Combobox, inside_popup: bool) -> Signal<Option<Element>, LocalStorage> {
    if inside_popup {
        return combobox.trigger.into();
    }
    combobox.input.into()
}

/// Where the focus goes as the popup opens: the input inside it, or the
/// popup itself when a finger opened it, which keeps the virtual keyboard
/// shut; nowhere when the input is outside.
fn initial_focus_of(combobox: Combobox, inside_popup: bool) -> FocusOnOpen {
    if !inside_popup {
        return FocusOnOpen::Unchanged;
    }
    let choose = Callback::new(move |opened_with: Option<InteractionType>| {
        let is_touch = opened_with == Some(InteractionType::Touch);
        if is_touch {
            return InitialFocusTarget::Popup;
        }
        let input = combobox.input.get_untracked();
        let Some(input) = input else {
            return InitialFocusTarget::FirstTabbable;
        };
        InitialFocusTarget::Element(input)
    });
    FocusOnOpen::Chosen(choose)
}

/// The hidden dismiss buttons around the popup, which count as inside it.
fn dismiss_elements(combobox: Combobox) -> Vec<Element> {
    let start = combobox.start_dismiss.get_untracked();
    let end = combobox.end_dismiss.get_untracked();
    let mut elements = Vec::with_capacity(2);
    elements.extend(start);
    elements.extend(end);
    elements
}

/// The list's node, which the combobox's state follows.
#[derive(Clone, Copy)]
struct ListNode {
    element: ElementSignal,
}

impl<E: ElementType> NodeRefContainer<E> for ListNode {
    fn load(self, element: &Element) {
        let loaded = element.clone();
        self.element.set(Some(loaded));
    }
}

/// The list of items, as Base UI's `Combobox.List`: `each` draws one item
/// from each item the query keeps, or `children` draws the items. Enter
/// on it picks the highlighted item. Attributes given to it land on its
/// `<div>`.
#[component]
pub fn ComboboxList(
    /// The list's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Draws one item from each item the query keeps.
    #[prop(optional)]
    each: Option<Callback<ItemLabel, AnyView>>,
    /// The items, drawn in place of `each`.
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let combobox = use_combobox().combobox;
    let multiselectable = combobox.multiple.then_some(TRUE);
    let read_only = combobox.read_only.then_some(TRUE);
    let empty = move || {
        let is_empty = combobox.is_list_empty();
        presence(is_empty)
    };
    let key_down = move |event: ev::KeyboardEvent| list_key_down(combobox, &event);
    let node = ListNode {
        element: combobox.list,
    };
    on_cleanup(move || {
        let _ = combobox.list.try_set(None);
    });
    let items = move || {
        if let Some(children) = children.as_ref() {
            return children().into_any();
        }
        let Some(each) = each else {
            return ().into_any();
        };
        let drawn = move || {
            let kept = combobox.filtered.get();
            let mut views = Vec::with_capacity(kept.len());
            for item in kept {
                views.push(each.run(item));
            }
            views
        };
        drawn.into_any()
    };
    view! {
        <AttributeInterceptor let:attrs>
            <div
                node_ref=node
                tabindex=-1
                id=move || combobox.list_id()
                role=LISTBOX
                aria-multiselectable=multiselectable
                aria-readonly={read_only}
                {..attrs}
                class=move || class.get()
                data-empty=empty
                on:keydown=key_down
            >
                {items()}
            </div>
        </AttributeInterceptor>
    }
}

/// Enter on the list picks the highlighted item, as Base UI's
/// `ComboboxList`; with none highlighted, a form can still submit.
fn list_key_down(combobox: Combobox, event: &ev::KeyboardEvent) {
    let is_disabled = combobox.disabled.get_untracked();
    let ignores = is_disabled || combobox.read_only;
    if ignores {
        return;
    }
    let is_enter = event.key() == "Enter";
    if !is_enter {
        return;
    }
    let has_active = combobox.active.get_untracked().is_some();
    if !has_active {
        return;
    }
    event.prevent_default();
    event.stop_propagation();
    combobox.press_active();
}

/// The message shown while the query keeps no item, as Base UI's
/// `Combobox.Empty`: the element stays in the page as a polite live region,
/// and its children show only while the list is empty. Attributes given to
/// it land on its `<div>`.
#[component]
pub fn ComboboxEmpty(
    /// The message's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let combobox = use_combobox().combobox;
    let shows = move || combobox.is_list_empty();
    view! {
        <AttributeInterceptor let:attrs>
            <div
                role=STATUS
                aria-live=POLITE
                aria-atomic={TRUE}
                {..attrs}
                class=move || class.get()
            >
                {
                    let children = children.clone();
                    view! { <Show when=shows>{children()}</Show> }
                }
            </div>
        </AttributeInterceptor>
    }
}
