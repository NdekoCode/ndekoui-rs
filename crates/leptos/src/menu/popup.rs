//! The popup of a menu, as Base UI's `Menu.Portal`, `Menu.Positioner` and
//! `Menu.Popup`.

use leptos::attribute_interceptor::AttributeInterceptor;
use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::menu::{MenuLevel, draws_backdrop, locks_scroll, touch_open_locks_scroll};
use ndekoui_core::popup::{InteractionType, OpenChangeReason, closed_attribute, open_attribute};
use web_sys::{Element, Event};

use super::{ElementSignal, Menu, MenuContext, OpenRequest, use_menu};
use crate::button::presence;
use crate::focus_trap::{FocusGuard, FocusOnOpen, FocusTrapOptions, RestoreFocus, use_focus_trap};
use crate::internal_backdrop::InternalBackdrop;
use crate::motion::TransitionPresence;
use crate::portal::Portal;
use crate::position::{
    Align, AnchorPosition, DROPDOWN_COLLISION_AVOIDANCE, POPUP_COLLISION_AVOIDANCE,
    PositionerOptions, Side, use_anchor_position,
};
use crate::scroll_lock::use_scroll_lock;

const MENU: &str = "menu";
const PRESENTATION: &str = "presentation";
/// The role of the element that owns a submenu's portal.
const GROUP: &str = "group";
const PRESENT: &str = "";
/// The style that keeps a closing positioner from catching the pointer.
const INERT_STYLE: &str = "pointer-events: none;";
/// The style that keeps an entering element from animating its starting
/// look, Base UI's `DISABLED_TRANSITIONS_STYLE`.
pub(crate) const NO_TRANSITION_STYLE: &str = "transition: none;";

/// Draws its children in a portal while the menu is in the page, as Base
/// UI's `Menu.Portal`.
#[component]
pub fn MenuPortal(children: ChildrenFn) -> impl IntoView {
    let menu = use_menu().menu;
    let is_mounted = move || menu.transition.is_mounted();
    let is_submenu = menu.level == MenuLevel::Submenu;
    view! {
        <Show when=is_mounted>
            {
                let children = children.clone();
                if is_submenu {
                    return view! { <Portal owner_role=GROUP>{children()}</Portal> }.into_any();
                }
                view! { <Portal>{children()}</Portal> }.into_any()
            }
        </Show>
    }
}

/// Where the positioner placed the menu, which the popup reports.
#[derive(Clone, Copy)]
struct Placement {
    anchored: AnchorPosition,
}

/// The positioner's node: the menu's state and its placement both follow
/// it.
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

/// Places the menu next to its trigger, as Base UI's `Menu.Positioner`,
/// over the transparent layer that catches the presses outside a modal
/// menu. It locks the page's scroll while a modal menu is open.
#[component]
pub fn MenuPositioner(
    /// The side of the trigger the menu goes on.
    #[prop(optional)]
    side: Option<Side>,
    /// The gap between the trigger and the menu, in pixels.
    #[prop(optional)]
    side_offset: f64,
    /// How the menu lines up with the trigger along the side.
    #[prop(optional)]
    align: Option<Align>,
    /// How far the menu moves along the side, in pixels.
    #[prop(optional)]
    align_offset: f64,
    /// The positioner's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let menu = use_menu().menu;
    let options = positioner_options(menu.level, side, side_offset, align, align_offset);
    let anchored = use_anchor_position(options);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let trigger = menu.trigger.get();
        anchored.set_anchor(trigger);
    });
    lock_scroll(menu);
    let open = move || {
        let is_open = menu.open.get();
        open_attribute(is_open)
    };
    let closed = move || {
        let is_open = menu.open.get();
        closed_attribute(is_open)
    };
    let style = move || {
        let is_open = menu.open.get();
        let base = anchored.positioner_style();
        let starting = menu.transition.starting_style();
        let is_starting = starting.is_some();
        positioner_style(base, !is_open, is_starting)
    };
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let anchor_hidden = move || {
        let is_hidden = anchored.anchor_hidden();
        presence(is_hidden)
    };
    let nested = nested_attribute(menu.level);
    let instant = move || instant_attribute(menu);
    let draws = move || {
        let state = menu.state.get();
        let is_mounted = menu.transition.is_mounted();
        draws_backdrop(menu.level, is_mounted, menu.modal, state.reason)
    };
    let closing = Signal::derive(move || !menu.open.get());
    // Only a root menu draws the layer, which leaves its trigger uncovered.
    let cutout: Signal<Option<Element>, LocalStorage> = menu.trigger.into();
    let node = PositionerNode {
        element: menu.positioner,
        anchored,
    };
    let placement = Placement { anchored };
    on_cleanup(move || {
        let _ = menu.positioner.try_set(None);
    });
    view! {
        <Show when=draws>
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
            data-nested=nested
            data-instant=instant
        >
            <Provider value=placement>{children()}</Provider>
        </div>
    }
}

/// Base UI's placement of a menu: a root menu below its trigger, which
/// never goes across, a submenu at the end of its trigger's line.
fn positioner_options(
    level: MenuLevel,
    side: Option<Side>,
    side_offset: f64,
    align: Option<Align>,
    align_offset: f64,
) -> PositionerOptions {
    let is_submenu = level == MenuLevel::Submenu;
    let default_side = default_side_of(is_submenu);
    let default_align = default_align_of(is_submenu);
    let collision_avoidance = collision_avoidance_of(is_submenu);
    PositionerOptions {
        side: side.unwrap_or(default_side),
        side_offset,
        align: align.unwrap_or(default_align),
        align_offset,
        collision_avoidance,
        ..PositionerOptions::default()
    }
}

fn default_side_of(is_submenu: bool) -> Side {
    if is_submenu {
        return Side::InlineEnd;
    }
    Side::Bottom
}

fn default_align_of(is_submenu: bool) -> Align {
    if is_submenu {
        return Align::Start;
    }
    Align::Center
}

fn collision_avoidance_of(is_submenu: bool) -> ndekoui_core::position::CollisionAvoidance {
    if is_submenu {
        return POPUP_COLLISION_AVOIDANCE;
    }
    DROPDOWN_COLLISION_AVOIDANCE
}

/// Locks the page's scroll while a modal menu is open, as Base UI's
/// `useAnchoredPopupScrollLock`: a menu a finger opened locks it only when
/// it is as wide as the viewport.
fn lock_scroll(menu: Menu) {
    let touch_fills = RwSignal::new(false);
    let wants_lock = Signal::derive(move || {
        let is_open = menu.open.get();
        let state = menu.state.get();
        locks_scroll(menu.level, is_open, menu.modal, state.reason)
    });
    let is_touch_open = Signal::derive(move || {
        let method = menu.open_method.get();
        method == Some(InteractionType::Touch)
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let wants = wants_lock.get();
        let is_touch = is_touch_open.get();
        let positioner = menu.positioner.get();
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

/// Whether the positioner is about as wide as the viewport.
pub(crate) fn fills_viewport(positioner: Option<&Element>) -> bool {
    let Some(positioner) = positioner else {
        return false;
    };
    let root = document().document_element();
    let viewport_width = root.map(|root| root.client_width()).unwrap_or_default();
    let popup_width = positioner
        .dyn_ref::<web_sys::HtmlElement>()
        .map(|element| element.offset_width())
        .unwrap_or_default();
    touch_open_locks_scroll(f64::from(viewport_width), f64::from(popup_width))
}

pub(crate) fn positioner_style(base: String, is_inert: bool, is_starting: bool) -> String {
    let mut style = base;
    if is_inert {
        style.push(' ');
        style.push_str(INERT_STYLE);
    }
    if is_starting {
        style.push(' ');
        style.push_str(NO_TRANSITION_STYLE);
    }
    style
}

fn nested_attribute(level: MenuLevel) -> Option<&'static str> {
    let is_nested = level == MenuLevel::Submenu;
    is_nested.then_some(PRESENT)
}

/// The value of `data-instant`, while a change skips its animation.
fn instant_attribute(menu: Menu) -> Option<&'static str> {
    let state = menu.state.get();
    let instant = state.instant?;
    Some(instant.as_str())
}

/// The popup's node: the menu's state and its transition both follow it.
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

/// The menu itself, as Base UI's `Menu.Popup`: it takes the keys that
/// move the highlight and the characters typed to find an item.
/// Attributes given to it land on the popup.
#[component]
pub fn MenuPopup(
    /// The popup's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = use_menu();
    let menu = context.menu;
    let placement = use_context::<Placement>();
    let placement = placement.expect("MenuPopup is drawn inside MenuPositioner");
    let anchored = placement.anchored;
    let id = menu.popup_id.get_value();
    let root_id = menu.tree.root_id.get_value();
    let labelled_by = move || {
        let trigger = menu.trigger.get();
        let id = trigger.map(|trigger| trigger.id());
        id.filter(|id| !id.is_empty())
    };
    let open = move || {
        let is_open = menu.open.get();
        open_attribute(is_open)
    };
    let closed = move || {
        let is_open = menu.open.get();
        closed_attribute(is_open)
    };
    let side_name = move || anchored.side().as_str();
    let align_name = move || anchored.align().as_str();
    let nested = nested_attribute(menu.level);
    let instant = move || instant_attribute(menu);
    let starting = move || menu.transition.starting_style();
    let ending = move || menu.transition.ending_style();
    let style = move || {
        let starting = menu.transition.starting_style();
        starting.map(|_| NO_TRANSITION_STYLE)
    };
    let key_down = move |event: ev::KeyboardEvent| {
        context.navigation.popup_key_down(&event);
        context.typeahead.key_down(&event);
    };
    let focus_out = move |event: ev::FocusEvent| context.typeahead.focus_out(&event);
    let pointer_move = move |event: ev::PointerEvent| {
        context.navigation.popup_pointer_move(&event);
    };
    let mouse_move = move |_| popup_mouse_move(menu);
    let click = move |_| {
        let hover_enabled = menu.hover_enabled.get_untracked();
        if hover_enabled {
            menu.hover_enabled.set(false);
        }
    };
    let node = PopupNode {
        element: menu.popup,
        transition: menu.transition,
    };
    on_cleanup(move || {
        let _ = menu.popup.try_set(None);
    });
    let trap = use_focus_trap(trap_options(context));
    // The popup always stands in `MenuPortal`, so its guards come with it,
    // as Base UI draws them: waiting for the trap to find the portal drew
    // them a frame after the first item took the focus, and a Tab pressed
    // in that frame left the page.
    let draws_guards = move || menu.transition.is_mounted();
    let before_guard = move || {
        let draws = draws_guards();
        draws.then(|| {
            view! { <FocusGuard on_focus=trap.before_guard() node_ref=menu.content_guard/> }
        })
    };
    let after_guard = move || {
        let draws = draws_guards();
        draws.then(|| view! { <FocusGuard on_focus=trap.after_guard()/> })
    };
    view! {
        <AttributeInterceptor let:attrs>
            {before_guard}
            <div
                node_ref=node
                id=id.clone()
                role=MENU
                tabindex=-1
                {..attrs}
                data-base-ui-focusable=PRESENT
                aria-labelledby=labelled_by
                style=style
                class=move || class.get()
                data-open=open
                data-closed=closed
                data-side=side_name
                data-align=align_name
                data-nested=nested
                data-instant=instant
                data-starting-style=starting
                data-ending-style=ending
                data-rootownerid=root_id.clone()
                on:keydown=key_down
                on:focusout=focus_out
                on:pointermove=pointer_move
                on:mousemove=mouse_move
                on:click=click
            >
                {children()}
            </div>
            {after_guard}
        </AttributeInterceptor>
    }
}

/// The focus of a menu's popup, as Base UI's `MenuPopup` sets up
/// `FloatingFocusManager`: a root menu takes the focus as it opens and
/// lets the Tab key out through its trigger's guards.
fn trap_options(context: MenuContext) -> FocusTrapOptions {
    let menu = context.menu;
    let guards = context.guards;
    let mounted = Signal::derive(move || menu.transition.is_mounted());
    let is_root = menu.level == MenuLevel::Root;
    let initial_focus = initial_focus_of(is_root);
    let on_focus_out = Callback::new(move |event: ev::FocusEvent| {
        let event: Event = event.into();
        let request = OpenRequest::close(OpenChangeReason::FocusOut, Some(event));
        menu.set_open(request);
    });
    // The focus stays where it is after the pointer closed a submenu by
    // leaving it.
    let return_focus = Signal::derive(move || {
        let state = menu.state.get();
        state.reason != Some(OpenChangeReason::TriggerHover)
    });
    let tree = menu.tree;
    let is_inside_tree = Callback::new(move |element: Element| tree.holds(&element));
    let mut options = FocusTrapOptions {
        open: menu.open,
        mounted,
        popup: menu.popup.into(),
        trigger: menu.trigger.into(),
        opened_with: menu.open_method.into(),
        closed_with: menu.closed_with.into(),
        modal: false,
        initial_focus,
        return_focus,
        restore_focus: RestoreFocus::Tabbable,
        close_on_focus_out: true,
        on_focus_out: Some(on_focus_out),
        previous_focusable: menu.trigger.into(),
        is_inside_tree: Some(is_inside_tree),
        ..FocusTrapOptions::new()
    };
    if is_root {
        let before_trigger = guards.before_element();
        let inside_elements = Callback::new(move |()| {
            let guard = before_trigger.get_untracked();
            guard.into_iter().collect()
        });
        options.inside_elements = Some(inside_elements);
        options.next_focusable = guards.after_element();
    }
    options
}

/// Where the focus goes as a menu opens: a root menu's first item or
/// popup, while a submenu leaves it where it is.
fn initial_focus_of(is_root: bool) -> FocusOnOpen {
    if is_root {
        return FocusOnOpen::FirstTabbable;
    }
    FocusOnOpen::Unchanged
}

/// The pointer moving over the popup: it may now open submenus, and a
/// submenu no longer closes as the pointer leaves it.
fn popup_mouse_move(menu: Menu) {
    let allows = menu.allow_mouse_enter.get_untracked();
    if !allows {
        menu.allow_mouse_enter.set(true);
    }
    let is_submenu = menu.level == MenuLevel::Submenu;
    if !is_submenu {
        return;
    }
    let hover_enabled = menu.hover_enabled.get_untracked();
    if hover_enabled {
        menu.hover_enabled.set(false);
    }
}
