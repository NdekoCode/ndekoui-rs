//! The menu's portal, positioner and popup, as Base UI's `Menu.Portal`,
//! `Menu.Positioner` and `Menu.Popup`.

use dioxus::prelude::*;
use ndekoui_core::menu::{MenuLevel, draws_backdrop};
use ndekoui_core::popup::{closed_attribute, open_attribute};

use super::{Menu, MenuContext, use_menu};
use crate::button::presence;
use crate::focus_trap::FocusGuard;
use crate::internal_backdrop::InternalBackdrop;
use crate::portal::Portal;
use crate::position::{
    Align, AnchorPosition, CollisionAvoidance, DROPDOWN_COLLISION_AVOIDANCE,
    POPUP_COLLISION_AVOIDANCE, PositionerOptions, Side, use_anchor_position,
};

const MENU: &str = "menu";
const PRESENTATION: &str = "presentation";
/// The role of the element that owns a submenu's portal.
const GROUP: &str = "group";
const PRESENT: &str = "";
const NONE: &str = "none";

/// Draws its children in a portal while the menu is in the page, as Base
/// UI's `Menu.Portal`. While the menu is open, the portal draws the guards
/// that lead the Tab key from the trigger into the popup and out of it.
#[component]
pub fn MenuPortal(children: Element) -> Element {
    let menu = use_menu().menu;
    let is_mounted = menu.transition.is_mounted();
    if !is_mounted {
        return rsx! {};
    }
    let is_open = menu.is_open();
    let is_submenu = menu.level == MenuLevel::Submenu;
    let owner_role = is_submenu.then_some(GROUP);
    rsx! {
        Portal { guards: is_open, owner_role, {children} }
    }
}

/// Where the positioner placed the menu, which the popup reports.
#[derive(Clone, Copy)]
struct Placement {
    anchored: AnchorPosition,
}

/// Places the menu next to its trigger, as Base UI's `Menu.Positioner`,
/// over the transparent layer that catches the presses outside a modal
/// menu. Other attributes reach its `<div>`.
#[component]
pub fn MenuPositioner(
    /// The side of the trigger the menu goes on.
    side: Option<Side>,
    /// The gap between the trigger and the menu, in pixels.
    #[props(default)]
    side_offset: f64,
    /// How the menu lines up with the trigger along the side.
    align: Option<Align>,
    /// How far the menu moves along the side, in pixels.
    #[props(default)]
    align_offset: f64,
    /// The positioner's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let menu = use_menu().menu;
    let options = positioner_options(menu.level, side, side_offset, align, align_offset);
    let anchored = use_anchor_position(options, Some(menu.anchor));
    use_context_provider(|| Placement { anchored });
    let hover = menu.hover.cloned();
    use_drop(move || {
        let mut in_page = menu.positioner_in_page;
        let _ = in_page.try_write().map(|mut held| *held = false);
        if let Some(hover) = hover {
            hover.set_popup(None);
        }
    });
    let mounted = move |event: MountedEvent| {
        anchored.on_positioner_mounted(event);
        let mut in_page = menu.positioner_in_page;
        in_page.set(true);
        if let Some(hover) = hover {
            hover.set_popup(Some(&anchored));
        }
    };
    let is_open = menu.is_open();
    let state = (menu.state)();
    let is_mounted = menu.transition.is_mounted();
    let draws = draws_backdrop(menu.level, is_mounted, menu.modal, state.reason);
    let trigger_id = (menu.trigger_id)();
    let starting = menu.transition.starting_style();
    let is_starting = starting.is_some();
    let pointer_events = (!is_open).then_some(NONE);
    let transition = is_starting.then_some(NONE);
    let anchor_hidden = presence(anchored.anchor_hidden());
    let nested = nested_attribute(menu.level);
    let instant = instant_attribute(menu);
    let id = menu.positioner_id.cloned();
    rsx! {
        if draws {
            InternalBackdrop { inert: !is_open, cutout_id: trigger_id }
        }
        div {
            id,
            role: PRESENTATION,
            style: anchored.positioner_style(),
            opacity: anchored.positioner_opacity(),
            pointer_events,
            transition,
            class,
            "data-open": open_attribute(is_open),
            "data-closed": closed_attribute(is_open),
            "data-anchor-hidden": anchor_hidden,
            "data-side": anchored.side().as_str(),
            "data-align": anchored.align().as_str(),
            "data-nested": nested,
            "data-instant": instant,
            "data-ndekoui-positioner": anchored.positioner_mark(),
            onmounted: mounted,
            ..attributes,
            {children}
        }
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

fn collision_avoidance_of(is_submenu: bool) -> CollisionAvoidance {
    if is_submenu {
        return POPUP_COLLISION_AVOIDANCE;
    }
    DROPDOWN_COLLISION_AVOIDANCE
}

fn nested_attribute(level: MenuLevel) -> Option<&'static str> {
    let is_nested = level == MenuLevel::Submenu;
    is_nested.then_some(PRESENT)
}

/// The value of `data-instant`, while a change skips its animation.
fn instant_attribute(menu: Menu) -> Option<&'static str> {
    let state = (menu.state)();
    let instant = state.instant?;
    Some(instant.as_str())
}

/// The menu itself, as Base UI's `Menu.Popup`: it takes the keys that
/// move the highlight and the characters typed to find an item. Other
/// attributes reach its `<div>`.
#[component]
pub fn MenuPopup(
    /// The popup's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_menu();
    let menu = context.menu;
    let placement = try_use_context::<Placement>();
    let placement = placement.expect("MenuPopup is drawn inside MenuPositioner");
    let anchored = placement.anchored;
    let id = menu.popup_id.cloned();
    let root_id = menu.tree.root_id.cloned();
    let labelled_by = (menu.trigger_id)();
    let is_open = menu.is_open();
    let transition = menu.transition;
    let starting = transition.starting_style();
    let is_starting = starting.is_some();
    let transition_style = is_starting.then_some(NONE);
    use_drop(move || {
        let mut in_page = menu.popup_in_page;
        let _ = in_page.try_write().map(|mut held| *held = false);
    });
    let mounted = move |_event: MountedEvent| {
        transition.on_mounted();
        let mut in_page = menu.popup_in_page;
        in_page.set(true);
    };
    let key_down = move |event: KeyboardEvent| popup_key_down(context, &event);
    let focus_in = move |_event: FocusEvent| context.typeahead.focus_in();
    let focus_out = move |_event: FocusEvent| context.typeahead.focus_out();
    let pointer_move = move |_event: PointerEvent| context.navigation.popup_pointer_move();
    let mouse_move = move |_event: MouseEvent| popup_mouse_move(menu);
    let click = move |_event: MouseEvent| {
        let hover_enabled = *menu.hover_enabled.peek();
        if !hover_enabled {
            return;
        }
        let mut held = menu.hover_enabled;
        held.set(false);
    };
    rsx! {
        FocusGuard {}
        div {
            id,
            role: MENU,
            tabindex: -1,
            "data-base-ui-focusable": PRESENT,
            "aria-labelledby": labelled_by,
            transition: transition_style,
            class,
            "data-open": open_attribute(is_open),
            "data-closed": closed_attribute(is_open),
            "data-side": anchored.side().as_str(),
            "data-align": anchored.align().as_str(),
            "data-nested": nested_attribute(menu.level),
            "data-instant": instant_attribute(menu),
            "data-starting-style": starting,
            "data-ending-style": transition.ending_style(),
            "data-rootownerid": root_id,
            "data-ndekoui-transition": transition.mark(),
            onmounted: mounted,
            onkeydown: key_down,
            onfocusin: focus_in,
            onfocusout: focus_out,
            onpointermove: pointer_move,
            onmousemove: mouse_move,
            onclick: click,
            ..attributes,
            {children}
        }
        FocusGuard {}
    }
}

/// A key on the popup: the navigation and the typeahead take it. A key
/// they leave goes on to the parent menu's popup, which reads it as coming
/// from outside its own popup, as a React portal's key would.
fn popup_key_down(context: MenuContext, event: &KeyboardEvent) {
    let menu = context.menu;
    let from_submenu = menu.tree.take_nested_key();
    let navigation_stops = context.navigation.popup_key_down(event, from_submenu);
    let typeahead_stops = context.typeahead.key_down(event);
    let stops = navigation_stops || typeahead_stops;
    let is_submenu = menu.level == MenuLevel::Submenu;
    let goes_up = is_submenu && !stops;
    if goes_up {
        menu.tree.pass_key_up();
    }
}

/// The pointer moving over the popup: it may now open submenus, and a
/// submenu no longer closes as the pointer leaves it.
fn popup_mouse_move(menu: Menu) {
    let allows = *menu.allow_mouse_enter.peek();
    if !allows {
        let mut allow_mouse_enter = menu.allow_mouse_enter;
        allow_mouse_enter.set(true);
    }
    let is_submenu = menu.level == MenuLevel::Submenu;
    if !is_submenu {
        return;
    }
    let hover_enabled = *menu.hover_enabled.peek();
    if !hover_enabled {
        return;
    }
    let mut held = menu.hover_enabled;
    held.set(false);
}
