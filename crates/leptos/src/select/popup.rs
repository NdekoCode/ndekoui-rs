//! The popup of a select, as Base UI's `Select.Portal`,
//! `Select.Positioner`, `Select.Popup`, `Select.List` and the scroll
//! arrows.

use std::time::Duration;

use leptos::attribute_interceptor::AttributeInterceptor;
use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::popup::{InteractionType, OpenChangeReason, closed_attribute, open_attribute};
use ndekoui_core::scroll_area::{
    DISABLE_SCROLLBAR_CLASS, DISABLE_SCROLLBAR_PRECEDENCE, DISABLE_SCROLLBAR_STYLE,
};
use ndekoui_core::select::{
    ItemBox, ListScroll, SCROLL_ARROW_STEP_MS, arrow_step_target, scroll_arrows,
};
use web_sys::{Element, Event, HtmlElement};

use super::{ElementSignal, Select, SelectContext, use_select};
use crate::button::presence;
use crate::focus_trap::{FocusGuard, FocusOnOpen, FocusTrapOptions, RestoreFocus, use_focus_trap};
use crate::internal_backdrop::InternalBackdrop;
use crate::menu::{NO_TRANSITION_STYLE, fills_viewport, positioner_style};
use crate::motion::{TransitionPresence, use_transition_status};
use crate::portal::Portal;
use crate::position::{
    Align, AnchorPosition, DROPDOWN_COLLISION_AVOIDANCE, PositionerOptions, Side,
    use_anchor_position,
};
use crate::scroll_lock::use_scroll_lock;

const PRESENTATION: &str = "presentation";
const LISTBOX: &str = "listbox";
const PRESENT: &str = "";
const TRUE: &str = "true";
const UP: &str = "up";
const DOWN: &str = "down";
const ARROW_STYLE: &str = "position: absolute;";

/// Draws its children in a portal while the popup is in the page, as Base
/// UI's `Select.Portal`: open, closing, or hidden while the trigger has
/// the focus.
#[component]
pub fn SelectPortal(children: ChildrenFn) -> impl IntoView {
    let select = use_select().select;
    let is_drawn = move || select.is_drawn();
    view! {
        <Show when=is_drawn>
            {
                let children = children.clone();
                view! { <Portal>{children()}</Portal> }
            }
        </Show>
    }
}

/// Where the positioner placed the popup, which the popup reports.
#[derive(Clone, Copy)]
struct Placement {
    anchored: AnchorPosition,
}

/// The positioner's node: the select's state and its placement both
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

/// Places the popup next to the trigger, as Base UI's
/// `Select.Positioner`, over the transparent layer that catches the
/// presses outside a modal select. It locks the page's scroll while a
/// modal select is open.
#[component]
pub fn SelectPositioner(
    /// The side of the trigger the popup goes on.
    #[prop(optional)]
    side: Option<Side>,
    /// The gap between the trigger and the popup, in pixels.
    #[prop(optional)]
    side_offset: f64,
    /// How the popup lines up with the trigger along the side.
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
    let select = use_select().select;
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
        let trigger = select.trigger.get();
        anchored.set_anchor(trigger);
    });
    Effect::new(move |_| {
        let side = anchored.side();
        select.side.set(Some(side.as_str()));
    });
    lock_scroll(select);
    let open = move || {
        let is_open = select.open.get();
        open_attribute(is_open)
    };
    let closed = move || {
        let is_open = select.open.get();
        closed_attribute(is_open)
    };
    let hidden = move || !select.transition.is_mounted();
    let style = move || {
        let is_open = select.open.get();
        let base = anchored.positioner_style();
        let starting = select.transition.starting_style();
        let is_starting = starting.is_some();
        positioner_style(base, !is_open, is_starting)
    };
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let anchor_hidden = move || {
        let is_hidden = anchored.anchor_hidden();
        presence(is_hidden)
    };
    let draws_backdrop = move || {
        let is_mounted = select.transition.is_mounted();
        is_mounted && select.modal
    };
    let closing = Signal::derive(move || !select.open.get());
    let cutout: Signal<Option<Element>, LocalStorage> = select.trigger.into();
    let node = PositionerNode {
        element: select.positioner,
        anchored,
    };
    let placement = Placement { anchored };
    on_cleanup(move || {
        let _ = select.positioner.try_set(None);
        let _ = select.side.try_set(None);
    });
    view! {
        <Show when=draws_backdrop>
            <InternalBackdrop inert=closing cutout=cutout/>
        </Show>
        <div
            node_ref=node
            role=PRESENTATION
            hidden=hidden
            style=style
            class=move || class.get()
            data-open=open
            data-closed=closed
            data-anchor-hidden=anchor_hidden
            data-side=side_name
            data-align=align_name
        >
            <Provider value=placement>{children()}</Provider>
        </div>
    }
}

/// Locks the page's scroll while a modal select is open, as Base UI's
/// `useAnchoredPopupScrollLock`: a list a finger opened locks it only when
/// it is as wide as the viewport.
fn lock_scroll(select: Select) {
    let touch_fills = RwSignal::new(false);
    let wants_lock = Signal::derive(move || {
        let is_open = select.open.get();
        is_open && select.modal
    });
    let is_touch_open = Signal::derive(move || {
        let method = select.open_method.get();
        method == Some(InteractionType::Touch)
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let wants = wants_lock.get();
        let is_touch = is_touch_open.get();
        let positioner = select.positioner.get();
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

/// The popup's node: the select's state and its transition both follow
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

/// The popup itself, as Base UI's `Select.Popup`: it takes the keys that
/// move the highlight and the characters typed to find an item. Without a
/// `SelectList` it is the list. Attributes given to it land on the popup.
#[component]
pub fn SelectPopup(
    /// The popup's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = use_select();
    let select = context.select;
    let placement = use_context::<Placement>();
    let placement = placement.expect("SelectPopup is drawn inside SelectPositioner");
    let anchored = placement.anchored;
    let has_list = move || select.list.with(Option::is_some);
    let role = move || {
        let with_list = has_list();
        if with_list {
            return PRESENTATION;
        }
        LISTBOX
    };
    let id = move || {
        let with_list = has_list();
        if with_list {
            return None;
        }
        Some(select.list_id())
    };
    let read_only = move || {
        let with_list = has_list();
        let shows = !with_list && select.read_only;
        shows.then_some(TRUE)
    };
    let open = move || {
        let is_open = select.open.get();
        open_attribute(is_open)
    };
    let closed = move || {
        let is_open = select.open.get();
        closed_attribute(is_open)
    };
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let starting = move || select.transition.starting_style();
    let ending = move || select.transition.ending_style();
    let style = move || {
        let starting = select.transition.starting_style();
        starting.map(|_| NO_TRANSITION_STYLE)
    };
    let key_down = move |event: ev::KeyboardEvent| {
        context.navigation.popup_key_down(&event);
        context.typeahead.key_down(&event);
    };
    let focus_out = move |event: ev::FocusEvent| {
        select.note_focus_leaving(&event);
        context.typeahead.focus_out(&event);
    };
    let pointer_move = move |event: ev::PointerEvent| {
        context.navigation.popup_pointer_move(&event);
    };
    let scroll = move |_| {
        let with_list = has_list();
        if with_list {
            return;
        }
        let popup = select.popup.get_untracked();
        show_arrows(select, popup.as_ref());
    };
    let node = PopupNode {
        element: select.popup,
        transition: select.transition,
    };
    on_cleanup(move || {
        let _ = select.popup.try_set(None);
    });
    follow_arrows(select);
    let trap = use_focus_trap(trap_options(context));
    // The popup always stands in `SelectPortal`, so its guards come with
    // it, as Base UI draws them.
    let draws_guards = move || select.transition.is_mounted();
    let before_guard = move || {
        let draws = draws_guards();
        draws.then(|| view! { <FocusGuard on_focus=trap.before_guard()/> })
    };
    let after_guard = move || {
        let draws = draws_guards();
        draws.then(|| view! { <FocusGuard on_focus=trap.after_guard()/> })
    };
    let scrollbar_style = move || {
        let has_arrows = select.arrow_count.get() > 0;
        has_arrows.then(|| {
            view! {
                <style data-precedence=DISABLE_SCROLLBAR_PRECEDENCE data-href=DISABLE_SCROLLBAR_CLASS>
                    {DISABLE_SCROLLBAR_STYLE}
                </style>
            }
        })
    };
    view! {
        <AttributeInterceptor let:attrs>
            {scrollbar_style}
            {before_guard}
            <div
                node_ref=node
                id=id
                role=role
                aria-readonly=read_only
                tabindex=-1
                {..attrs}
                data-base-ui-focusable=PRESENT
                style=style
                class=move || class.get()
                data-open=open
                data-closed=closed
                data-side=side_name
                data-align=align_name
                data-starting-style=starting
                data-ending-style=ending
                on:keydown=key_down
                on:focusout=focus_out
                on:pointermove=pointer_move
                on:scroll=scroll
            >
                {children()}
            </div>
            {after_guard}
        </AttributeInterceptor>
    }
}

/// The focus of a select's popup, as Base UI's `SelectPopup` sets up
/// `FloatingFocusManager`: the popup takes the focus as it opens and
/// gives it back to the trigger as it closes.
fn trap_options(context: SelectContext) -> FocusTrapOptions {
    let select = context.select;
    let mounted = Signal::derive(move || select.transition.is_mounted());
    let on_focus_out = Callback::new(move |event: ev::FocusEvent| {
        let event: Event = event.into();
        select.set_open(false, OpenChangeReason::FocusOut, Some(event));
    });
    FocusTrapOptions {
        open: select.open,
        mounted,
        popup: select.popup.into(),
        trigger: select.trigger.into(),
        opened_with: select.open_method.into(),
        closed_with: select.closed_with.into(),
        modal: false,
        initial_focus: FocusOnOpen::FirstTabbable,
        return_focus: Signal::stored(true),
        restore_focus: RestoreFocus::Tabbable,
        close_on_focus_out: true,
        on_focus_out: Some(on_focus_out),
        previous_focusable: select.trigger.into(),
        ..FocusTrapOptions::new()
    }
}

/// The arrows follow the list as it opens: Base UI checks them in the
/// frame after the popup is placed.
fn follow_arrows(select: Select) {
    Effect::new(move |_| {
        let is_open = select.open.get();
        let popup = select.popup.get();
        let list = select.list.get();
        let is_ending = select.transition.ending_style().is_some();
        let checks = is_open && !is_ending;
        if !checks {
            return;
        }
        let scroller = list.or(popup);
        request_animation_frame(move || show_arrows(select, scroller.as_ref()));
    });
}

/// Shows the arrows `scroller` can scroll toward, Base UI's
/// `handleScrollArrowVisibility`.
fn show_arrows(select: Select, scroller: Option<&Element>) {
    let Some(scroller) = scroller else {
        return;
    };
    let scroll = scroll_of(scroller);
    let arrows = scroll_arrows(scroll);
    let current = select.arrows.try_get_untracked();
    let is_same = current == Some(arrows);
    if is_same {
        return;
    }
    let _ = select.arrows.try_set(arrows);
}

fn scroll_of(scroller: &Element) -> ListScroll {
    ListScroll {
        scroll_top: scroller.scroll_top().into(),
        scroll_height: scroller.scroll_height().into(),
        client_height: scroller.client_height().into(),
    }
}

/// The element that scrolls: the list, or the popup without one.
fn scroller_of(select: Select) -> Option<Element> {
    let list = select.list.get_untracked();
    list.or_else(|| select.popup.get_untracked())
}

/// The list of the items, as Base UI's `Select.List`: it scrolls inside
/// the popup, without a scroll bar while the popup draws scroll arrows.
/// Attributes given to it land on its `<div>`.
#[component]
pub fn SelectList(
    /// The list's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let select = use_select().select;
    let node = NodeRef::<leptos::html::Div>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let loaded = node.get();
        let element = loaded.map(Element::from);
        select.list.set(element);
    });
    on_cleanup(move || {
        let _ = select.list.try_set(None);
    });
    let id = move || select.list_id();
    let read_only = select.read_only.then_some(TRUE);
    let classes = move || {
        let caller = class.get();
        let has_arrows = select.arrow_count.get() > 0;
        let method = select.open_method.get();
        let is_touch = method == Some(InteractionType::Touch);
        let hides_scrollbar = has_arrows && !is_touch;
        list_classes(caller, hides_scrollbar)
    };
    let scroll = move |_| {
        let list = select.list.get_untracked();
        show_arrows(select, list.as_ref());
    };
    view! {
        <div
            node_ref=node
            id=id
            role=LISTBOX
            aria-readonly=read_only
            class=classes
            on:scroll=scroll
        >
            {children()}
        </div>
    }
}

fn list_classes(caller: Option<String>, hides_scrollbar: bool) -> Option<String> {
    if !hides_scrollbar {
        return caller;
    }
    let Some(caller) = caller else {
        return Some(DISABLE_SCROLLBAR_CLASS.to_string());
    };
    Some(format!("{caller} {DISABLE_SCROLLBAR_CLASS}"))
}

/// Scrolls the list up while the pointer rests on it, as Base UI's
/// `Select.ScrollUpArrow`; it shows once the list leaves its top.
#[component]
pub fn SelectScrollUpArrow(
    /// The arrow's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the arrow stays in the page while it cannot scroll.
    #[prop(optional)]
    keep_mounted: bool,
    children: ChildrenFn,
) -> impl IntoView {
    draw_arrow(true, class, keep_mounted, children)
}

/// Scrolls the list down while the pointer rests on it, as Base UI's
/// `Select.ScrollDownArrow`; it shows until the list reaches its bottom.
#[component]
pub fn SelectScrollDownArrow(
    /// The arrow's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the arrow stays in the page while it cannot scroll.
    #[prop(optional)]
    keep_mounted: bool,
    children: ChildrenFn,
) -> impl IntoView {
    draw_arrow(false, class, keep_mounted, children)
}

/// One scroll arrow, as Base UI's `SelectScrollArrow`: the pointer moving
/// over it scrolls the list an item at a time, every 40 ms.
fn draw_arrow(
    is_up: bool,
    class: MaybeProp<String>,
    keep_mounted: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let select = use_select().select;
    let placement = use_context::<Placement>();
    let placement = placement.expect("a scroll arrow is drawn inside SelectPositioner");
    let anchored = placement.anchored;
    select.arrow_count.update(|count| *count += 1);
    on_cleanup(move || {
        let _ = select.arrow_count.try_update(|count| {
            *count = count.saturating_sub(1);
        });
    });
    let visible = Signal::derive(move || {
        let arrows = select.arrows.get();
        let method = select.open_method.get();
        let is_touch = method == Some(InteractionType::Touch);
        let can_scroll = arrow_side(arrows, is_up);
        can_scroll && !is_touch
    });
    let transition = use_transition_status(visible);
    let shows = move || {
        let is_mounted = transition.is_mounted();
        keep_mounted || is_mounted
    };
    let timer: StoredValue<Option<TimeoutHandle>> = StoredValue::new(None);
    let node = NodeRef::<leptos::html::Div>::new();
    let mouse_move = move |event: ev::MouseEvent| {
        let is_still = event.movement_x() == 0 && event.movement_y() == 0;
        let is_running = timer.with_value(Option::is_some);
        let ignores = is_still || is_running;
        if ignores {
            return;
        }
        select.highlight(None);
        schedule_step(select, is_up, node, timer);
    };
    let mouse_leave = move |_| clear_step(timer);
    on_cleanup(move || clear_step(timer));
    let direction = direction_of(is_up);
    let data_visible = move || {
        let is_visible = visible.get();
        presence(is_visible)
    };
    let side_name = move || anchored.side().as_str();
    let starting = move || transition.starting_style();
    let ending = move || transition.ending_style();
    let arrow_node = ArrowNode { node, transition };
    view! {
        <Show when=shows>
            <div
                node_ref=arrow_node
                aria-hidden=TRUE
                style=ARROW_STYLE
                class=move || class.get()
                data-direction=direction
                data-visible=data_visible
                data-side=side_name
                data-starting-style=starting
                data-ending-style=ending
                on:mousemove=mouse_move
                on:mouseleave=mouse_leave
            >
                {children()}
            </div>
        </Show>
    }
}

/// The arrow's node: its own reference and its transition both follow it.
#[derive(Clone, Copy)]
struct ArrowNode {
    node: NodeRef<leptos::html::Div>,
    transition: TransitionPresence,
}

impl NodeRefContainer<leptos::html::Div> for ArrowNode {
    fn load(self, element: &Element) {
        NodeRefContainer::<leptos::html::Div>::load(self.node, element);
        let presence = self.transition.node();
        NodeRefContainer::<leptos::html::Div>::load(presence, element);
    }
}

fn arrow_side(arrows: ndekoui_core::select::ScrollArrows, is_up: bool) -> bool {
    if is_up {
        return arrows.up;
    }
    arrows.down
}

fn direction_of(is_up: bool) -> &'static str {
    if is_up {
        return UP;
    }
    DOWN
}

/// Runs the next step of an arrow after 40 ms.
fn schedule_step(
    select: Select,
    is_up: bool,
    node: NodeRef<leptos::html::Div>,
    timer: StoredValue<Option<TimeoutHandle>>,
) {
    let delay = Duration::from_millis(SCROLL_ARROW_STEP_MS.into());
    let started = set_timeout_with_handle(move || step(select, is_up, node, timer), delay);
    let _ = timer.try_set_value(started.ok());
}

fn clear_step(timer: StoredValue<Option<TimeoutHandle>>) {
    let handle = timer.try_update_value(Option::take);
    let Some(Some(handle)) = handle else {
        return;
    };
    handle.clear();
}

/// One step of an arrow, Base UI's `scrollNextItem`: the list scrolls to
/// the next item past the arrow, and steps again until it reaches its
/// edge.
fn step(
    select: Select,
    is_up: bool,
    node: NodeRef<leptos::html::Div>,
    timer: StoredValue<Option<TimeoutHandle>>,
) {
    let _ = timer.try_set_value(None);
    let Some(scroller) = scroller_of(select) else {
        return;
    };
    select.highlight(None);
    show_arrows(select, Some(&scroller));
    let scroll = scroll_of(&scroller);
    let max = scroll.max_scroll_top();
    let top = scroll.normalized_top();
    let reached_top = is_up && top == 0.0;
    let reached_bottom = !is_up && top == max;
    let differs = top != scroll.scroll_top;
    if differs {
        scroller.set_scroll_top(top as i32);
    }
    let at_edge = reached_top || reached_bottom;
    if at_edge {
        return;
    }
    let items = select.item_elements.get_untracked();
    let has_items = !items.is_empty();
    if has_items {
        let boxes = boxes_of(&items);
        let arrow_height = arrow_height_of(node);
        let target = arrow_step_target(&boxes, is_up, scroll, arrow_height);
        scroller.set_scroll_top(target as i32);
    }
    schedule_step(select, is_up, node, timer);
}

fn boxes_of(items: &[Element]) -> Vec<ItemBox> {
    let mut boxes = Vec::with_capacity(items.len());
    for item in items {
        let Some(item) = item.dyn_ref::<HtmlElement>() else {
            continue;
        };
        let item_box = ItemBox {
            top: item.offset_top().into(),
            height: item.offset_height().into(),
        };
        boxes.push(item_box);
    }
    boxes
}

fn arrow_height_of(node: NodeRef<leptos::html::Div>) -> f64 {
    let Some(arrow) = node.get_untracked() else {
        return 0.0;
    };
    arrow.offset_height().into()
}
