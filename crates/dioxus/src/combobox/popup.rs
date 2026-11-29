//! The combobox's portal, positioner, popup, list and empty state, as Base
//! UI's `Combobox.Portal`, `Combobox.Positioner`, `Combobox.Popup`,
//! `Combobox.List` and `Combobox.Empty`.

use dioxus::prelude::*;
use ndekoui_core::popup::{InteractionType, OpenChangeReason, closed_attribute, open_attribute};

use super::{Combobox, ItemLabel, TRUE, pointer_interaction, use_combobox};
use crate::button::presence;
use crate::focus_trap::{
    FocusGuard, FocusOnOpen, FocusTrapOptions, InitialFocusTarget, use_focus_trap,
};
use crate::internal_backdrop::InternalBackdrop;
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
const NONE: &str = "none";
const BUTTON: &str = "button";
const DISMISS: &str = "Dismiss";
const MOUSE: &str = "mouse";
const VISUALLY_HIDDEN: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:-1px;position:fixed;top:0;left:0";

/// Draws the popup at the end of the page while it is in the page, as
/// Base UI's `Combobox.Portal`.
#[component]
pub fn ComboboxPortal(children: Element) -> Element {
    let combobox = use_combobox().combobox;
    let is_mounted = combobox.is_mounted();
    if !is_mounted {
        return rsx! {};
    }
    // A popup that leaves the focus free has the portal's guards around it
    // while it is open, as Base UI's `FloatingPortal` draws them for a
    // non-modal focus manager.
    let inside_popup = (combobox.input_inside_popup)();
    let modal = !inside_popup || combobox.modal;
    let is_open = combobox.is_open();
    let guards = is_open && !modal;
    rsx! {
        Portal { guards, {children} }
    }
}

/// What the positioner tells the popup and the input inside it.
#[derive(Clone, Copy)]
pub(super) struct Placement {
    anchored: AnchorPosition,
}

/// The element the backdrop leaves uncovered: the input's group, the
/// input, or the trigger.
fn cutout_of(combobox: Combobox) -> Option<String> {
    let group = (combobox.group_id)();
    let input = group.or_else(|| (combobox.input_id)());
    input.or_else(|| (combobox.trigger_id)())
}

/// Places the popup against the input's group, or the trigger of an input
/// drawn inside the popup, as Base UI's `Combobox.Positioner`.
#[component]
pub fn ComboboxPositioner(
    side: Option<Side>,
    #[props(default)] side_offset: f64,
    align: Option<Align>,
    #[props(default)] align_offset: f64,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let combobox = use_combobox().combobox;
    let options = PositionerOptions {
        side: side.unwrap_or(Side::Bottom),
        side_offset,
        align: align.unwrap_or(Align::Center),
        align_offset,
        collision_avoidance: DROPDOWN_COLLISION_AVOIDANCE,
        ..PositionerOptions::default()
    };
    let anchored = use_anchor_position(options, Some(combobox.anchor));
    use_context_provider(|| Placement { anchored });
    let placed_side = anchored.side().as_str();
    let current_side = *combobox.side.peek();
    let side_changed = current_side != Some(placed_side);
    if side_changed {
        let mut held = combobox.side;
        held.set(Some(placed_side));
    }
    lock_scroll(combobox);
    use_drop(move || {
        let mut in_page = combobox.positioner_in_page;
        let _ = in_page.try_write().map(|mut held| *held = false);
        let mut side = combobox.side;
        let _ = side.try_write().map(|mut held| *held = None);
    });
    let mounted = move |event: MountedEvent| {
        anchored.on_positioner_mounted(event);
        let mut in_page = combobox.positioner_in_page;
        in_page.set(true);
    };
    let is_open = combobox.is_open();
    let is_mounted = combobox.is_mounted();
    let draws_backdrop = is_mounted && combobox.modal;
    let cutout_id = cutout_of(combobox);
    let starting = combobox.transition.starting_style();
    let is_starting = starting.is_some();
    let pointer_events = (!is_open).then_some(NONE);
    let transition = is_starting.then_some(NONE);
    let anchor_hidden = presence(anchored.anchor_hidden());
    let is_empty = combobox.is_list_empty();
    let id = combobox.positioner_id.cloned();
    rsx! {
        if draws_backdrop {
            InternalBackdrop { inert: !is_open, cutout_id }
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
            "data-side": placed_side,
            "data-align": anchored.align().as_str(),
            "data-empty": presence(is_empty),
            "data-ndekoui-positioner": anchored.positioner_mark(),
            onmounted: mounted,
            ..attributes,
            {children}
        }
    }
}

/// A modal combobox locks the page while it is open, unless a finger
/// opened it: Base UI leaves the page free for the on-screen keyboard.
fn lock_scroll(combobox: Combobox) {
    let is_open = combobox.is_open();
    let wants_lock = is_open && combobox.modal;
    let method = (combobox.open_method)();
    let is_touch_open = method == Some(InteractionType::Touch);
    let locks = wants_lock && !is_touch_open;
    use_scroll_lock(locks);
}

/// The popup, as Base UI's `Combobox.Popup`: a dialog around an input
/// drawn inside it, or a plain box around the list.
#[component]
pub fn ComboboxPopup(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let combobox = use_combobox().combobox;
    let placement = try_use_context::<Placement>();
    let placement = placement.expect("ComboboxPopup is drawn inside ComboboxPositioner");
    let anchored = placement.anchored;
    let inside_popup = (combobox.input_inside_popup)();
    let id = inside_popup.then(|| combobox.popup_id());
    let role = popup_role_of(inside_popup);
    let is_open = combobox.is_open();
    let transition = combobox.transition;
    let starting = transition.starting_style();
    let is_starting = starting.is_some();
    let transition_style = is_starting.then_some(NONE);
    let is_empty = combobox.is_list_empty();
    let manages_focus = !inside_popup || combobox.modal;
    use_focus_trap(trap_options(combobox, inside_popup));
    use_drop(move || {
        let mut in_page = combobox.popup_in_page;
        let _ = in_page.try_write().map(|mut held| *held = false);
    });
    let mounted = move |_event: MountedEvent| {
        transition.on_mounted();
        let mut in_page = combobox.popup_in_page;
        in_page.set(true);
    };
    let focus_in = move |_event: FocusEvent| popup_focus(combobox);
    let end_dismiss_id = combobox.end_dismiss_id.cloned();
    rsx! {
        FocusGuard {}
        div {
            id,
            role,
            tabindex: -1,
            "data-base-ui-focusable": PRESENT,
            transition: transition_style,
            class,
            "data-open": open_attribute(is_open),
            "data-closed": closed_attribute(is_open),
            "data-side": anchored.side().as_str(),
            "data-align": anchored.align().as_str(),
            "data-anchor-hidden": presence(anchored.anchor_hidden()),
            "data-empty": presence(is_empty),
            "data-starting-style": starting,
            "data-ending-style": transition.ending_style(),
            "data-ndekoui-transition": transition.mark(),
            onmounted: mounted,
            onfocusin: focus_in,
            ..attributes,
            {children}
        }
        if manages_focus {
            DismissButton { id: end_dismiss_id }
        }
        FocusGuard {}
    }
}

fn popup_role_of(inside_popup: bool) -> &'static str {
    if inside_popup {
        return DIALOG;
    }
    PRESENTATION
}

/// The focus that reaches the popup or its list goes on to the input, as
/// Base UI's popup forwards it, unless a finger opened the list.
fn popup_focus(combobox: Combobox) {
    let method = *combobox.open_method.peek();
    let is_touch = method == Some(InteractionType::Touch);
    if is_touch {
        return;
    }
    combobox.focus_input();
}

fn trap_options(combobox: Combobox, inside_popup: bool) -> FocusTrapOptions {
    let modal = !inside_popup || combobox.modal;
    let initial_focus = initial_focus_of(combobox, inside_popup);
    let reference = combobox.reference_id();
    let on_focus_out = use_callback(move |()| {
        combobox.set_open(
            false,
            OpenChangeReason::FocusOut,
            super::focus_interaction(),
            false,
        );
    });
    let popup_in_page = (combobox.popup_in_page)();
    let popup_id = popup_in_page.then(|| trapped_id(combobox, inside_popup));
    let start = combobox.start_dismiss_id.cloned();
    let end = combobox.end_dismiss_id.cloned();
    FocusTrapOptions {
        open: combobox.is_open(),
        mounted: combobox.is_mounted(),
        popup_id,
        trigger_id: reference.clone(),
        opened_with: (combobox.open_method)(),
        closed_with: (combobox.closed_with)(),
        modal,
        initial_focus,
        return_focus: inside_popup,
        close_on_focus_out: true,
        on_focus_out: Some(on_focus_out),
        previous_focusable_id: reference,
        inside_ids: vec![start, end],
        ..FocusTrapOptions::new()
    }
}

/// The element the focus trap follows: the popup around an input drawn
/// inside it, whose focus guards stand beside it, else the positioner.
fn trapped_id(combobox: Combobox, inside_popup: bool) -> String {
    if inside_popup {
        return combobox.popup_id();
    }
    combobox.positioner_id.cloned()
}

/// Where the focus goes as the list opens: an input inside the popup takes
/// it, and an input outside keeps it.
fn initial_focus_of(combobox: Combobox, inside_popup: bool) -> FocusOnOpen {
    let choose = use_callback(move |opened_with: Option<InteractionType>| {
        let is_touch = opened_with == Some(InteractionType::Touch);
        if is_touch {
            return InitialFocusTarget::Popup;
        }
        let input = combobox.input_id.peek().clone();
        let Some(input) = input else {
            return InitialFocusTarget::FirstTabbable;
        };
        InitialFocusTarget::Element(input)
    });
    if !inside_popup {
        return FocusOnOpen::Unchanged;
    }
    FocusOnOpen::Chosen(choose)
}

/// The list, as Base UI's `Combobox.List`: the items the query keeps,
/// drawn by `each`, or the caller's children.
#[component]
pub fn ComboboxList(
    #[props(into)] class: Option<String>,
    /// Draws one item the query keeps.
    each: Option<Callback<ItemLabel, Element>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let combobox = use_combobox().combobox;
    let multiselectable = combobox.multiple.then_some(TRUE);
    let read_only = combobox.read_only.then_some(TRUE);
    let is_empty = combobox.is_list_empty();
    let id = combobox.list_id();
    let key_down = move |event: KeyboardEvent| list_key_down(combobox, &event);
    let kept = (combobox.filtered)();
    let mut drawn = Vec::new();
    if each.is_some() {
        drawn = kept;
    }
    rsx! {
        div {
            tabindex: -1,
            id,
            role: LISTBOX,
            "aria-multiselectable": multiselectable,
            "aria-readonly": read_only,
            class,
            "data-empty": presence(is_empty),
            onkeydown: key_down,
            ..attributes,
            for item in drawn {
                {draw_item(each, item)}
            }
            {children}
        }
    }
}

fn draw_item(each: Option<Callback<ItemLabel, Element>>, item: ItemLabel) -> Element {
    let Some(each) = each else {
        return rsx! {};
    };
    each.call(item)
}

fn list_key_down(combobox: Combobox, event: &KeyboardEvent) {
    let is_disabled = *combobox.disabled.peek();
    let ignores = is_disabled || combobox.read_only;
    if ignores {
        return;
    }
    let is_enter = event.key() == Key::Enter;
    if !is_enter {
        return;
    }
    let has_active = combobox.active.peek().is_some();
    if !has_active {
        return;
    }
    event.prevent_default();
    event.stop_propagation();
    combobox.press_active();
}

/// The message the list shows while the query keeps no item, as Base
/// UI's `Combobox.Empty`, announced politely.
#[component]
pub fn ComboboxEmpty(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let combobox = use_combobox().combobox;
    let shows = combobox.is_list_empty();
    rsx! {
        div {
            role: STATUS,
            "aria-live": POLITE,
            "aria-atomic": TRUE,
            class,
            ..attributes,
            if shows {
                {children}
            }
        }
    }
}

/// A hidden button that closes the list, for a screen reader, as Base
/// UI's dismiss buttons around the popup.
#[component]
pub(super) fn DismissButton(id: String) -> Element {
    let combobox = use_combobox().combobox;
    let click = move |_event: MouseEvent| {
        combobox.set_open(
            false,
            OpenChangeReason::ClosePress,
            pointer_interaction(MOUSE),
            false,
        );
    };
    rsx! {
        span {
            id,
            role: BUTTON,
            "aria-label": DISMISS,
            style: VISUALLY_HIDDEN,
            onclick: click,
        }
    }
}
