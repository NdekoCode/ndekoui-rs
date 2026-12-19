//! The button that opens a menu, as Base UI's `Menu.Trigger`.

use std::time::Duration;

use leptos::attribute_interceptor::AttributeInterceptor;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::menu::{PressRelease, TriggerPress, press_opens, release_cancels_open};
use ndekoui_core::popup::{OpenChangeReason, open_attribute};
use web_sys::{Element, Event, EventTarget, FocusEvent, KeyboardEvent, MouseEvent, PointerEvent};

use super::{MenuContext, OpenRequest, holds, is_same, use_menu};
use crate::button::{Button, bool_text};
use crate::dialog::{click_interaction, interaction_of};
use crate::focus_trap::FocusGuard;
use crate::id::use_id;
use crate::list_navigation::{is_typeable, is_virtual_pointer};
use crate::listener::listen_once;
use crate::tooltip::{TriggerSettings, TriggerWiring, use_trigger_wiring};

const MENU: &str = "menu";
const MOUSE_UP: &str = "mouseup";
const MOUSE: &str = "mouse";
const PEN: &str = "pen";
/// The press of a screen reader's virtual pointer, as Floating UI's
/// `useClick` names it.
pub(crate) const VIRTUAL: &str = "virtual";
const CLICK: &str = "click";
const MOUSE_DOWN: &str = "mousedown";
const KEY_DOWN: &str = "keydown";
const KEY_UP: &str = "keyup";
const ROOT_OWNER_ATTRIBUTE: &str = "data-rootownerid";
const BEFORE: &str = "::before";
const AFTER: &str = "::after";
const CONTENT: &str = "content";
const NONE: &str = "none";
const WIDTH: &str = "width";
const HEIGHT: &str = "height";
const PIXELS: &str = "px";
/// How long a press holds the trigger before a release over an item
/// presses that item.
const MOUSE_UP_DELAY: Duration = Duration::from_millis(200);
/// The drift a release may keep around the trigger and still count as on
/// it, as Base UI's `BOUNDARY_OFFSET`.
const BOUNDARY_OFFSET: f64 = 5.0;

/// What one trigger keeps between the events of a press.
#[derive(Clone, Copy)]
struct Trigger {
    context: MenuContext,
    /// The pointer of the press under way, Floating UI's `pointerTypeRef`:
    /// `virtual` for a screen reader's.
    press_pointer: StoredValue<Option<String>>,
    /// The pointer type of the last `pointerdown`, which a click without
    /// one reports, as Base UI's `useEnhancedClickHandler` keeps it.
    last_pointer: StoredValue<String>,
    /// The timer after which a release over an item presses it.
    mouse_up_timer: StoredValue<Option<TimeoutHandle>>,
    /// Whether the page listens for the release of the press under way.
    awaits_release: StoredValue<bool>,
    /// Counts the frames a press waits for, so a later press drops the
    /// earlier one.
    frame: StoredValue<u64>,
}

/// The button that opens and closes the menu, as Base UI's
/// `Menu.Trigger`: a press opens the menu, the arrow keys open it on its
/// first or last item. Attributes given to it land on the `<button>`.
#[component]
pub fn MenuTrigger(
    /// The button's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the trigger ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// `tabindex`, in place of the one Base UI gives.
    #[prop(into, optional)]
    tabindex: MaybeProp<i32>,
    /// The button's `id`, when another part names it, such as the tooltip
    /// whose trigger it is too. A fresh one otherwise.
    #[prop(optional, into)]
    id: Option<String>,
    /// Whether a popup other than the menu is open from the button, such
    /// as its tooltip: the button carries `data-popup-open` while either
    /// is.
    #[prop(into, optional)]
    also_open: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = use_menu();
    let menu = context.menu;
    let trigger = Trigger {
        context,
        press_pointer: StoredValue::new(None),
        last_pointer: StoredValue::new(String::new()),
        mouse_up_timer: StoredValue::new(None),
        awaits_release: StoredValue::new(false),
        frame: StoredValue::new(0),
    };
    let id = id.unwrap_or_else(use_id);
    let is_disabled = Signal::derive(move || {
        let own = disabled.get();
        let from_root = menu.disabled.get();
        own || from_root
    });
    let expanded = move || {
        let is_open = menu.open.get();
        bool_text(is_open)
    };
    let controls = move || {
        let is_open = menu.open.get();
        if !is_open {
            return None;
        }
        let popup_id = menu.popup_id.get_value();
        Some(popup_id)
    };
    let popup_open = move || {
        let is_open = menu.open.get();
        open_attribute(is_open)
    };
    let any_popup_open = move || {
        let is_open = menu.open.get();
        let is_other_open = also_open.get();
        open_attribute(is_open || is_other_open)
    };
    let on_mouse_down = Callback::new(move |event: ev::MouseEvent| trigger.mouse_down(&event));
    let on_click = Callback::new(move |event: ev::MouseEvent| trigger.click(&event));
    let on_pointer_down =
        Callback::new(move |event: ev::PointerEvent| trigger.pointer_down(&event));
    let on_key_down = Callback::new(move |event: ev::KeyboardEvent| trigger.key_down(&event));
    let focus = move |event: ev::FocusEvent| trigger.focus(event.as_ref());
    let pointer_enter = move |event: ev::PointerEvent| {
        context.navigation.trigger_pointer(&event);
    };
    let mouse_move = move |_| trigger.mouse_move();
    let focus_out = move |event: ev::FocusEvent| trigger.focus_out(&event);
    let trigger_id = id.clone();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let found = document().get_element_by_id(&trigger_id);
        menu.trigger.set(found);
    });
    // A press on a closed menu's trigger no longer reaches its items.
    Effect::new(move |_| {
        let is_open = menu.open.get();
        if is_open {
            return;
        }
        menu.tree.allow_mouse_up.set_value(false);
    });
    on_cleanup(move || {
        trigger.clear_mouse_up_timer();
        let _ = menu.trigger.try_set(None);
    });
    let guards = context.guards;
    // The interceptor takes its content as a closure that may run again.
    let children = StoredValue::new(children);
    let before_guard = move || {
        let is_open = menu.open.get();
        is_open.then(|| {
            view! { <FocusGuard on_focus=guards.before_focus() node_ref=guards.before_node()/> }
        })
    };
    let after_guard = move || {
        let is_open = menu.open.get();
        is_open.then(|| {
            view! { <FocusGuard on_focus=guards.after_focus() node_ref=guards.after_node()/> }
        })
    };
    view! {
        <AttributeInterceptor let:attrs>
            {before_guard}
            <Button
                class=class
                disabled=is_disabled
                tabindex=tabindex
                on_click=on_click
                on_mouse_down=on_mouse_down
                on_pointer_down=on_pointer_down
                on_key_down=on_key_down
                attr:id=id.clone()
                attr:aria-haspopup=MENU
                attr:aria-expanded=expanded
                attr:aria-controls=controls
                attr:data-popup-open=any_popup_open
                attr:data-pressed={popup_open}
                {..attrs}
                on:focus=focus
                on:pointerenter=pointer_enter
                on:mousemove=mouse_move
                on:focusout=focus_out
            >
                {children.with_value(|children| children())}
            </Button>
            {after_guard}
        </AttributeInterceptor>
    }
}

/// A trigger of the menu that is the trigger of the tooltip it is drawn in
/// too, as a `Tooltip.Trigger` whose `render` is a `Menu.Trigger`: one
/// button, with the tooltip's `id`, that opens the menu on a press and the
/// tooltip on hover and on keyboard focus.
#[component]
pub fn TooltipMenuTrigger(
    /// The button's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let settings = TriggerSettings {
        id: None,
        handle: None,
        payload: None,
        disabled: MaybeProp::default(),
        delay: None,
        close_delay: None,
        close_on_click: true,
        on_click: None,
        on_pointer_down: None,
    };
    let TriggerWiring {
        dom_id,
        on_click,
        on_pointer_down,
        trigger_attribute,
        disabled_attribute,
        is_open_here,
    } = use_trigger_wiring(settings);
    let click = move |event: ev::MouseEvent| on_click.run(event);
    let pointer_down = move |event: ev::PointerEvent| on_pointer_down.run(event);
    view! {
        <MenuTrigger
            class=class
            id=dom_id
            also_open=is_open_here
            on:click=click
            on:pointerdown=pointer_down
            attr:data-base-ui-tooltip-trigger=trigger_attribute
            attr:data-trigger-disabled=disabled_attribute
        >
            {children()}
        </MenuTrigger>
    }
}

impl Trigger {
    /// A `mousedown`: a press on a closed menu's trigger lets a release
    /// over an item press it, then the press opens or closes the menu in
    /// the next frame, as Floating UI's `useClick` with its `mousedown`
    /// event.
    fn mouse_down(self, event: &MouseEvent) {
        self.arm_release();
        self.context.navigation.trigger_click(event);
        self.press_down(event);
    }

    /// A `click`: names what opens the menu, then toggles it for a click
    /// without a pointer press, as from Enter or Space.
    fn click(self, event: &MouseEvent) {
        self.note_open_method_of_click(event);
        self.context.navigation.trigger_click(event);
        let pointer = self.press_pointer.get_value();
        let follows_press = pointer.is_some();
        if follows_press {
            self.press_pointer.set_value(None);
            return;
        }
        let next_open = self.next_open(is_press_or_key);
        let event: &Event = event.as_ref();
        self.press(next_open, event.clone());
    }

    fn pointer_down(self, event: &PointerEvent) {
        self.note_open_method_of_pointer(event);
        self.context.navigation.trigger_pointer(event);
        let pointer_type = event.pointer_type();
        let is_mouse_like = is_mouse_like(&pointer_type);
        let is_virtual = is_mouse_like && is_virtual_pointer(event);
        let pointer = virtual_or(is_virtual, pointer_type);
        self.press_pointer.set_value(Some(pointer));
    }

    /// A `keydown`: the arrow keys open the menu or move its highlight,
    /// and typed characters reach its items while it is in the page.
    fn key_down(self, event: &KeyboardEvent) {
        let menu = self.context.menu;
        let transition = menu.transition;
        let is_mounted = untrack(move || transition.is_mounted());
        self.context.navigation.trigger_key_down(event);
        if is_mounted {
            self.context.typeahead.key_down(event);
        }
        self.press_pointer.set_value(None);
    }

    /// The focus reaching the trigger itself clears the highlight of the
    /// open menu.
    fn focus(self, event: &Event) {
        let trigger = self.context.menu.trigger.get_untracked();
        let target = event.target();
        let target = target.and_then(|target| target.dyn_into::<Element>().ok());
        let on_trigger = is_same(trigger.as_ref(), target.as_ref());
        if !on_trigger {
            return;
        }
        self.context.navigation.trigger_focus(event);
    }

    /// The focus leaving the trigger of a menu in the page ends the string
    /// typed to find an item, unless it moves into the menu.
    fn focus_out(self, event: &FocusEvent) {
        let transition = self.context.menu.transition;
        let is_mounted = untrack(move || transition.is_mounted());
        if !is_mounted {
            return;
        }
        self.context.typeahead.focus_out(event);
    }

    fn mouse_move(self) {
        let menu = self.context.menu;
        let transition = menu.transition;
        let is_mounted = untrack(move || transition.is_mounted());
        if !is_mounted {
            return;
        }
        let allows = menu.allow_mouse_enter.get_untracked();
        if allows {
            return;
        }
        menu.allow_mouse_enter.set(true);
    }

    /// The press of Floating UI's `useClick` on `mousedown`: the primary
    /// button toggles the menu in the next frame, or at once on an input
    /// or for a screen reader.
    fn press_down(self, event: &MouseEvent) {
        let is_primary = event.button() == 0;
        if !is_primary {
            return;
        }
        let next_open = self.next_open(is_press);
        let target = event.target();
        let target = target.and_then(|target| target.dyn_into::<Element>().ok());
        let on_typeable = target.as_ref().is_some_and(is_typeable);
        let pointer = self.press_pointer.get_value();
        let is_virtual = pointer.as_deref() == Some(VIRTUAL);
        let is_immediate = on_typeable || is_virtual;
        let event: &Event = event.as_ref();
        let event = event.clone();
        if is_immediate {
            self.press(next_open, event);
            return;
        }
        let run = self.next_frame();
        request_animation_frame(move || {
            let current = self.frame.try_get_value();
            let is_current = current == Some(run);
            if !is_current {
                return;
            }
            self.press(next_open, event);
        });
    }

    /// Whether the menu is open after a press, as Floating UI's `useClick`
    /// asks `getNextOpen`. A root menu here never opens on hover, so a
    /// press never sticks to a menu hovering opened.
    fn next_open(self, counts_as_press: fn(&str) -> bool) -> bool {
        let menu = self.context.menu;
        let open = menu.open.get_untracked();
        let opening_event = menu.opening_event();
        let opened_by_press = opening_event.as_deref().map(counts_as_press);
        press_opens(TriggerPress {
            open,
            on_active_trigger: true,
            toggles: true,
            sticks_if_open: false,
            opened_by_press,
        })
    }

    fn press(self, next_open: bool, event: Event) {
        let menu = self.context.menu;
        let trigger = menu.trigger.try_get_untracked().flatten();
        menu.set_open(OpenRequest {
            open: next_open,
            reason: Some(OpenChangeReason::TriggerPress),
            event: Some(event),
            trigger,
        });
    }

    /// Starts a new frame wait, dropping the one under way.
    fn next_frame(self) -> u64 {
        let current = self.frame.get_value();
        let next = current + 1;
        self.frame.set_value(next);
        next
    }

    /// A press on a closed menu's trigger: held for 200 ms, a release over
    /// an item presses it, and a release away from the menu closes it.
    fn arm_release(self) {
        let menu = self.context.menu;
        let is_open = menu.open.get_untracked();
        if is_open {
            return;
        }
        self.clear_mouse_up_timer();
        let tree = menu.tree;
        let started = set_timeout_with_handle(
            move || {
                let _ = tree.allow_mouse_up.try_set_value(true);
            },
            MOUSE_UP_DELAY,
        );
        self.mouse_up_timer.set_value(started.ok());
        let awaits = self.awaits_release.get_value();
        if awaits {
            return;
        }
        self.awaits_release.set_value(true);
        let page: EventTarget = document().into();
        listen_once(&page, MOUSE_UP, move |event| self.released(&event));
    }

    /// The release of a press that began on the trigger, as Base UI's
    /// `handleDocumentMouseUp`: away from the trigger and the menu, it
    /// closes the menu the press opened.
    fn released(self, event: &Event) {
        let _ = self.awaits_release.try_set_value(false);
        let menu = self.context.menu;
        let trigger = menu.trigger.try_get_untracked().flatten();
        let Some(trigger) = trigger else {
            return;
        };
        self.clear_mouse_up_timer();
        let tree = menu.tree;
        let _ = tree.allow_mouse_up.try_set_value(false);
        let Some(mouse_event) = event.dyn_ref::<MouseEvent>() else {
            return;
        };
        let target = event.target();
        let target = target.and_then(|target| target.dyn_into::<Element>().ok());
        let positioner = menu.positioner.get_untracked();
        let root_id = tree.root_id.get_value();
        let release = PressRelease {
            on_trigger: is_inside(Some(&trigger), target.as_ref()),
            in_positioner: is_inside(positioner.as_ref(), target.as_ref()),
            in_tree: is_in_tree(target.as_ref(), &root_id),
            within_trigger_bounds: is_mouse_within_bounds(mouse_event, &trigger),
        };
        let cancels = release_cancels_open(release);
        if !cancels {
            return;
        }
        let event = event.clone();
        tree.close(OpenChangeReason::CancelOpen, Some(event));
    }

    fn clear_mouse_up_timer(self) {
        let handle = self.mouse_up_timer.try_update_value(Option::take);
        let Some(Some(handle)) = handle else {
            return;
        };
        handle.clear();
    }

    /// What opens a closed menu, from the pointer that pressed the
    /// trigger, as Base UI's `useOpenInteractionType`.
    fn note_open_method_of_pointer(self, event: &PointerEvent) {
        let is_prevented = event.default_prevented();
        if is_prevented {
            return;
        }
        let pointer_type = event.pointer_type();
        self.last_pointer.set_value(pointer_type.clone());
        self.note_open_method(&pointer_type);
    }

    fn note_open_method_of_click(self, event: &MouseEvent) {
        let interaction = click_interaction(event, self.last_pointer);
        self.note_open_method(&interaction);
    }

    fn note_open_method(self, interaction: &str) {
        let menu = self.context.menu;
        let is_open = menu.open.get_untracked();
        if is_open {
            return;
        }
        let method = interaction_of(interaction);
        menu.open_method.set(method);
    }
}

/// Whether an event that opened the menu was a press, for a `mousedown`.
pub(crate) fn is_press(event_type: &str) -> bool {
    event_type == CLICK || event_type == MOUSE_DOWN
}

/// Whether an event that opened the menu was a press or a key, for a
/// `click`.
pub(crate) fn is_press_or_key(event_type: &str) -> bool {
    let is_key = event_type == KEY_DOWN || event_type == KEY_UP;
    is_press(event_type) || is_key
}

/// A mouse or a pen, as Floating UI's strict `isMouseLikePointerType`.
pub(crate) fn is_mouse_like(pointer_type: &str) -> bool {
    pointer_type == MOUSE || pointer_type == PEN
}

pub(crate) fn virtual_or(is_virtual: bool, pointer_type: String) -> String {
    if is_virtual {
        return VIRTUAL.to_string();
    }
    pointer_type
}

/// Whether `target` is `container` or inside it.
pub(crate) fn is_inside(container: Option<&Element>, target: Option<&Element>) -> bool {
    let Some(target) = target else {
        return false;
    };
    holds(container, target)
}

/// Whether `target` is inside a popup of the tree whose root has
/// `root_id`, as Base UI's `findRootOwnerId` finds it.
fn is_in_tree(target: Option<&Element>, root_id: &str) -> bool {
    let Some(element) = target else {
        return false;
    };
    let selector = format!("[{ROOT_OWNER_ATTRIBUTE}]");
    let owner = element.closest(&selector);
    let owner = owner.ok().flatten();
    let Some(owner) = owner else {
        return false;
    };
    let owner_id = owner.get_attribute(ROOT_OWNER_ATTRIBUTE);
    owner_id.as_deref() == Some(root_id)
}

/// Whether the pointer of `event` is over `element`, its pseudo-elements
/// included, give or take a small drift, as Base UI's
/// `isMouseWithinBounds`.
pub(crate) fn is_mouse_within_bounds(event: &MouseEvent, element: &Element) -> bool {
    let bounds = pseudo_element_bounds(element);
    let x = f64::from(event.client_x());
    let y = f64::from(event.client_y());
    let after_left = x >= bounds.left - BOUNDARY_OFFSET;
    let before_right = x <= bounds.right + BOUNDARY_OFFSET;
    let below_top = y >= bounds.top - BOUNDARY_OFFSET;
    let above_bottom = y <= bounds.bottom + BOUNDARY_OFFSET;
    let within_width = after_left && before_right;
    let within_height = below_top && above_bottom;
    within_width && within_height
}

/// A box in the viewport.
struct Bounds {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

/// The box of `element`, grown to its `::before` and `::after` when they
/// are larger, as Base UI's `getPseudoElementBounds`.
fn pseudo_element_bounds(element: &Element) -> Bounds {
    let rect = element.get_bounding_client_rect();
    let own = Bounds {
        left: rect.left(),
        right: rect.right(),
        top: rect.top(),
        bottom: rect.bottom(),
    };
    let before = pseudo_size(element, BEFORE);
    let after = pseudo_size(element, AFTER);
    let has_pseudo = before.is_some() || after.is_some();
    if !has_pseudo {
        return own;
    }
    let (before_width, before_height) = before.unwrap_or_default();
    let (after_width, after_height) = after.unwrap_or_default();
    let total_width = rect.width().max(before_width).max(after_width);
    let total_height = rect.height().max(before_height).max(after_height);
    let width_gap = total_width - rect.width();
    let height_gap = total_height - rect.height();
    Bounds {
        left: own.left - width_gap / 2.0,
        right: own.right + width_gap / 2.0,
        top: own.top - height_gap / 2.0,
        bottom: own.bottom + height_gap / 2.0,
    }
}

/// The width and height of a pseudo-element that has content.
fn pseudo_size(element: &Element, pseudo: &str) -> Option<(f64, f64)> {
    let style = window().get_computed_style_with_pseudo_elt(element, pseudo);
    let style = style.ok().flatten()?;
    let content = style.get_property_value(CONTENT).unwrap_or_default();
    let has_content = content != NONE;
    if !has_content {
        return None;
    }
    let width = style.get_property_value(WIDTH).unwrap_or_default();
    let height = style.get_property_value(HEIGHT).unwrap_or_default();
    let width = pixels_of(&width);
    let height = pixels_of(&height);
    Some((width, height))
}

/// A computed length in pixels, 0 for `auto`, as `parseFloat(...) || 0`
/// reads it.
fn pixels_of(text: &str) -> f64 {
    let number = text.trim_end_matches(PIXELS);
    let parsed = number.parse::<f64>();
    parsed.unwrap_or_default()
}
