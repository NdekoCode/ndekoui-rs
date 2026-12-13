//! The menu's trigger, as Base UI's `Menu.Trigger`.

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_core::button::{
    ButtonElement, ButtonState, PressEvent, button_attributes, key_down, press,
};
use ndekoui_core::menu::{PressRelease, TriggerPress, press_opens, release_cancels_open};
use ndekoui_core::popup::{OpenChangeReason, open_attribute};
use serde::Deserialize;

use super::{EventFacts, MenuContext, OpenRequest, interaction_of, use_menu};
use crate::button::{bool_text, handle_key, presence};
use crate::focus_trap::FocusGuard;
use crate::id::use_id;
use crate::list_navigation::is_virtual_pointer;
use crate::time::wait_ms;
use crate::tooltip::{TriggerSettings, TriggerWiring, use_trigger_wiring};

const MENU: &str = "menu";
const MOUSE: &str = "mouse";
const PEN: &str = "pen";
/// The pointer type a press from a screen reader's virtual pointer takes.
pub(crate) const VIRTUAL: &str = "virtual";
const CLICK: &str = "click";
const MOUSE_DOWN: &str = "mousedown";
const KEY_DOWN: &str = "keydown";
const KEY_UP: &str = "keyup";

/// How long a press must last on the trigger before releasing it over an
/// item presses that item, in milliseconds.
const MOUSE_UP_DELAY_MS: u64 = 200;

/// Waits for the next frame.
pub(crate) const NEXT_FRAME: &str = r#"
await new Promise((resolve) => requestAnimationFrame(resolve));
dioxus.send(true);
"#;

/// Waits for the next release of a mouse button on the page, and sends
/// where it landed, as Base UI's `MenuTrigger` reads it: on the trigger,
/// in the positioner, in a popup of the tree, and within the trigger's box,
/// its pseudo-elements and a small drift included.
pub(crate) const WATCH_RELEASE: &str = r#"
const [triggerId, positionerId, rootId] = await dioxus.recv();
const BOUNDARY_OFFSET = 5;
function pseudoSize(element, pseudo) {
  const style = getComputedStyle(element, pseudo);
  if (style.content === "none") {
    return null;
  }
  return [parseFloat(style.width) || 0, parseFloat(style.height) || 0];
}
function bounds(element) {
  const rect = element.getBoundingClientRect();
  const before = pseudoSize(element, "::before");
  const after = pseudoSize(element, "::after");
  if (!before && !after) {
    return rect;
  }
  const [beforeWidth, beforeHeight] = before ?? [0, 0];
  const [afterWidth, afterHeight] = after ?? [0, 0];
  const width = Math.max(rect.width, beforeWidth, afterWidth);
  const height = Math.max(rect.height, beforeHeight, afterHeight);
  const widthGap = width - rect.width;
  const heightGap = height - rect.height;
  return {
    left: rect.left - widthGap / 2,
    right: rect.right + widthGap / 2,
    top: rect.top - heightGap / 2,
    bottom: rect.bottom + heightGap / 2,
  };
}
document.addEventListener(
  "mouseup",
  (event) => {
    const target = event.target instanceof Element ? event.target : null;
    const trigger = document.getElementById(triggerId);
    const positioner = document.getElementById(positionerId);
    const onTrigger = !!trigger && !!target && trigger.contains(target);
    const inPositioner = !!positioner && !!target && positioner.contains(target);
    const owner = target ? target.closest("[data-rootownerid]") : null;
    const inTree = !!owner && owner.getAttribute("data-rootownerid") === rootId;
    let within = false;
    if (trigger) {
      const box = bounds(trigger);
      const x = event.clientX;
      const y = event.clientY;
      const withinWidth = x >= box.left - BOUNDARY_OFFSET && x <= box.right + BOUNDARY_OFFSET;
      const withinHeight = y >= box.top - BOUNDARY_OFFSET && y <= box.bottom + BOUNDARY_OFFSET;
      within = withinWidth && withinHeight;
    }
    dioxus.send({ onTrigger, inPositioner, inTree, withinTriggerBounds: within });
  },
  { once: true },
);
"#;

/// Where a release of the mouse button landed.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReleaseFacts {
    pub(crate) on_trigger: bool,
    pub(crate) in_positioner: bool,
    pub(crate) in_tree: bool,
    pub(crate) within_trigger_bounds: bool,
}

/// What the trigger keeps between the events of a press.
#[derive(Clone, Copy)]
struct Trigger {
    context: MenuContext,
    /// The pointer type of the press under way, which the `mousedown`
    /// handled, so its `click` does nothing more.
    press_pointer: CopyValue<Option<String>>,
    /// The pointer type of the last `pointerdown`, empty after a key, which
    /// a click reports.
    last_pointer: CopyValue<String>,
    /// Counts the waits for a release, so a later one replaces an earlier
    /// one.
    mouse_up_timer: CopyValue<u64>,
    /// Whether the page listens for the release of the press.
    awaits_release: CopyValue<bool>,
    /// Counts the frames a press waits for, so a later press drops the
    /// earlier one.
    frame: CopyValue<u64>,
}

/// The button that opens the menu, as Base UI's `Menu.Trigger`: a press,
/// Enter, Space or the arrow keys open it. Other attributes reach the
/// `<button>` through `attributes`.
#[component]
pub fn MenuTrigger(
    /// The classes of the button.
    #[props(into)]
    class: Option<String>,
    /// Whether the button ignores the user.
    #[props(default)]
    disabled: bool,
    /// The button's `id`, when another part names it, such as the tooltip
    /// whose trigger it is too. A fresh one otherwise.
    #[props(into)]
    id: Option<String>,
    /// Whether a popup other than the menu is open from the button, such
    /// as its tooltip: the button carries `data-popup-open` while either
    /// is.
    #[props(default)]
    also_open: bool,
    /// Runs on `click`, before the menu hears it.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Runs on `pointerdown`, before the menu hears it.
    onpointerdown: Option<EventHandler<PointerEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_menu();
    let menu = context.menu;
    let trigger = use_hook(|| Trigger {
        context,
        press_pointer: CopyValue::new(None),
        last_pointer: CopyValue::new(String::new()),
        mouse_up_timer: CopyValue::new(0),
        awaits_release: CopyValue::new(false),
        frame: CopyValue::new(0),
    });
    let fresh_id = use_id();
    let id = id.unwrap_or(fresh_id);
    let from_root = (menu.disabled)();
    let is_disabled = disabled || from_root;
    let state = ButtonState {
        disabled: is_disabled,
        focusable_when_disabled: false,
    };
    let base = button_attributes(ButtonElement::Native, state);
    // The caller's `tabindex` replaces Base UI's, as a `tabIndex` prop
    // does in React.
    let caller_sets_tab_index = attributes.iter().any(is_tab_index);
    let mut tab_index = Some(base.tab_index);
    if caller_sets_tab_index {
        tab_index = None;
    }
    let is_open = menu.is_open();
    let expanded = bool_text(is_open);
    let popup_id = menu.popup_id.cloned();
    let controls = is_open.then_some(popup_id);
    let popup_open = open_attribute(is_open);
    let is_any_open = is_open || also_open;
    let any_popup_open = open_attribute(is_any_open);
    let data_disabled = presence(base.data_disabled);
    let anchor = menu.anchor;
    let mounted_id = id.clone();
    let mounted = move |event: MountedEvent| {
        anchor.on_mounted(event);
        let mut trigger_id = menu.trigger_id;
        trigger_id.set(Some(mounted_id.clone()));
    };
    use_drop(move || {
        let mut trigger_id = menu.trigger_id;
        let _ = trigger_id.try_write().map(|mut held| *held = None);
    });
    // A press on a closed menu's trigger no longer reaches its items.
    // Effects run once the page has the render, and never on the server.
    let forget_release = use_reactive((&is_open,), move |(is_open,)| {
        if is_open {
            return;
        }
        let mut allow_mouse_up = menu.tree.allow_mouse_up;
        allow_mouse_up.set(false);
    });
    use_effect(forget_release);
    let pointer_down = move |event: PointerEvent| {
        if let Some(onpointerdown) = onpointerdown {
            onpointerdown.call(event.clone());
        }
        let response = press(state, PressEvent::PointerDown);
        if response.prevent_default {
            event.prevent_default();
        }
        if !response.calls_handler {
            return;
        }
        trigger.pointer_down(&event);
    };
    let mouse_down = move |event: MouseEvent| {
        let response = press(state, PressEvent::MouseDown);
        if response.prevent_default {
            event.prevent_default();
        }
        if !response.calls_handler {
            return;
        }
        trigger.mouse_down(&event);
    };
    let click = move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event.clone());
        }
        let response = press(state, PressEvent::Click);
        if response.prevent_default {
            event.prevent_default();
        }
        if !response.calls_handler {
            return;
        }
        trigger.click();
    };
    let key_down_handler = move |event: KeyboardEvent| {
        if !is_disabled {
            trigger.key_down(&event);
        }
        handle_key(ButtonElement::Native, state, event, None, key_down);
    };
    let key_up_handler = move |event: KeyboardEvent| {
        handle_key(
            ButtonElement::Native,
            state,
            event,
            None,
            ndekoui_core::button::key_up,
        );
    };
    let focus = move |_event: FocusEvent| context.navigation.trigger_focus();
    let pointer_enter = move |event: PointerEvent| {
        let is_virtual = is_virtual_pointer(&event);
        context.navigation.trigger_pointer(is_virtual);
    };
    let mouse_move = move |_event: MouseEvent| trigger.mouse_move();
    let focus_in = move |_event: FocusEvent| context.typeahead.focus_in();
    let focus_out = move |_event: FocusEvent| trigger.focus_out();
    let guards = context.guards;
    rsx! {
        if is_open {
            FocusGuard { id: guards.before_id() }
        }
        button {
            r#type: base.button_type,
            disabled: base.disabled,
            tabindex: tab_index,
            "data-disabled": data_disabled,
            class,
            id,
            "aria-haspopup": MENU,
            "aria-expanded": expanded,
            "aria-controls": controls,
            "data-popup-open": any_popup_open,
            "data-pressed": popup_open,
            "data-ndekoui-anchor": anchor.mark(),
            onmounted: mounted,
            onpointerdown: pointer_down,
            onmousedown: mouse_down,
            onclick: click,
            onkeydown: key_down_handler,
            onkeyup: key_up_handler,
            onfocus: focus,
            onpointerenter: pointer_enter,
            onmousemove: mouse_move,
            onfocusin: focus_in,
            onfocusout: focus_out,
            ..attributes,
            {children}
        }
        if is_open {
            FocusGuard { id: guards.after_id() }
        }
    }
}

/// A trigger of the menu that is the trigger of the tooltip it is drawn in
/// too, as a `Tooltip.Trigger` whose `render` is a `Menu.Trigger`: one
/// button, with the tooltip's `id`, that opens the menu on a press and the
/// tooltip on hover and on keyboard focus. Both popups place themselves
/// by the menu's anchor.
#[component]
pub fn TooltipMenuTrigger(
    /// The classes of the button.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_menu();
    let anchor = context.menu.anchor;
    let settings = TriggerSettings {
        id: None,
        handle: None,
        payload: None,
        disabled: None,
        delay: None,
        close_delay: None,
        close_on_click: true,
        onclick: None,
        onpointerdown: None,
    };
    let TriggerWiring {
        dom_id,
        press,
        trigger_attribute,
        disabled_attribute,
        is_open_here,
    } = use_trigger_wiring(settings, anchor);
    let mut attributes = attributes;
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
    rsx! {
        MenuTrigger {
            class,
            id: dom_id,
            also_open: is_open_here,
            onclick: move |event: MouseEvent| press.click(event),
            onpointerdown: move |event: PointerEvent| press.pointer_down(event),
            attributes,
            {children}
        }
    }
}

impl Trigger {
    /// The press of Floating UI's `useClick` on `mousedown`, after the
    /// release watch of Base UI's `MenuTrigger`.
    fn mouse_down(self, event: &MouseEvent) {
        self.arm_release();
        self.context.navigation.trigger_click(false);
        self.press_down(event);
    }

    /// Floating UI's `useClick` on `click`: a click a `mousedown` did not
    /// handle, from a key or a screen reader, toggles the menu.
    fn click(self) {
        let pointer = self.last_pointer.cloned();
        self.note_open_method(&pointer);
        let is_virtual = pointer.is_empty();
        self.context.navigation.trigger_click(is_virtual);
        let mut press_pointer = self.press_pointer;
        let follows_press = press_pointer.peek().is_some();
        if follows_press {
            press_pointer.set(None);
            return;
        }
        let next_open = self.next_open(is_press_or_key);
        let facts = EventFacts::click(CLICK, &pointer);
        self.press(next_open, facts);
    }

    fn pointer_down(self, event: &PointerEvent) {
        let pointer_type = event.pointer_type();
        let mut last_pointer = self.last_pointer;
        last_pointer.set(pointer_type.clone());
        self.note_open_method(&pointer_type);
        let is_virtual_any = is_virtual_pointer(event);
        self.context.navigation.trigger_pointer(is_virtual_any);
        let is_mouse_like = is_mouse_like(&pointer_type);
        let is_virtual = is_mouse_like && is_virtual_any;
        let pointer = virtual_or(is_virtual, pointer_type);
        let mut press_pointer = self.press_pointer;
        press_pointer.set(Some(pointer));
    }

    fn key_down(self, event: &KeyboardEvent) {
        let menu = self.context.menu;
        let is_mounted = menu.is_mounted_now();
        self.context.navigation.trigger_key_down(event);
        if is_mounted {
            self.context.typeahead.key_down(event);
        }
        let mut press_pointer = self.press_pointer;
        press_pointer.set(None);
        let mut last_pointer = self.last_pointer;
        last_pointer.set(String::new());
    }

    fn focus_out(self) {
        let is_mounted = self.context.menu.is_mounted_now();
        if !is_mounted {
            return;
        }
        self.context.typeahead.focus_out();
    }

    fn mouse_move(self) {
        let menu = self.context.menu;
        let is_mounted = menu.is_mounted_now();
        if !is_mounted {
            return;
        }
        let allows = *menu.allow_mouse_enter.peek();
        if allows {
            return;
        }
        let mut allow_mouse_enter = menu.allow_mouse_enter;
        allow_mouse_enter.set(true);
    }

    /// The press of Floating UI's `useClick` on `mousedown`: the primary
    /// button toggles the menu in the next frame, or at once for a screen
    /// reader.
    fn press_down(self, event: &MouseEvent) {
        let button = event.trigger_button();
        let is_primary = button == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        let next_open = self.next_open(is_press);
        let pointer = self.press_pointer.cloned();
        let is_virtual = pointer.as_deref() == Some(VIRTUAL);
        let pointer_type = pointer.unwrap_or_default();
        let facts = EventFacts::click(MOUSE_DOWN, &pointer_type);
        if is_virtual {
            self.press(next_open, facts);
            return;
        }
        let run = self.next_frame();
        spawn(async move {
            let mut script = document::eval(NEXT_FRAME);
            let _ = script.recv::<bool>().await;
            let current = self.frame.try_peek().map(|frame| *frame);
            let is_current = current == Ok(run);
            if !is_current {
                return;
            }
            self.press(next_open, facts);
        });
    }

    fn next_open(self, counts_as_press: fn(&str) -> bool) -> bool {
        let menu = self.context.menu;
        let open = menu.is_open_now();
        let opening_event = menu.open_event.cloned();
        let opened_by_press = opening_event.map(counts_as_press);
        press_opens(TriggerPress {
            open,
            on_active_trigger: true,
            toggles: true,
            sticks_if_open: false,
            opened_by_press,
        })
    }

    fn press(self, next_open: bool, facts: EventFacts) {
        let menu = self.context.menu;
        menu.set_open(OpenRequest {
            open: next_open,
            reason: Some(OpenChangeReason::TriggerPress),
            facts,
            from_trigger: true,
        });
    }

    fn next_frame(self) -> u64 {
        let mut frame = self.frame;
        let next = frame.cloned() + 1;
        frame.set(next);
        next
    }

    /// Base UI's `MenuTrigger` as a press starts on a closed menu: a press
    /// held a moment lets its release press the item under it, and a
    /// release away from the trigger and the menu closes it.
    fn arm_release(self) {
        let menu = self.context.menu;
        let is_open = menu.is_open_now();
        if is_open {
            return;
        }
        let mut timer = self.mouse_up_timer;
        let run = timer.cloned() + 1;
        timer.set(run);
        let tree = menu.tree;
        spawn(async move {
            wait_ms(MOUSE_UP_DELAY_MS).await;
            let current = timer.try_peek().map(|count| *count);
            let is_current = current == Ok(run);
            if !is_current {
                return;
            }
            let mut allow_mouse_up = tree.allow_mouse_up;
            allow_mouse_up.set(true);
        });
        let mut awaits = self.awaits_release;
        let is_waiting = awaits.cloned();
        if is_waiting {
            return;
        }
        awaits.set(true);
        let trigger_id = menu.trigger_id.peek().clone();
        let trigger_id = trigger_id.unwrap_or_default();
        let positioner_id = menu.positioner_id.cloned();
        let root_id = tree.root_id.cloned();
        spawn(async move {
            let mut script = document::eval(WATCH_RELEASE);
            let _ = script.send((trigger_id, positioner_id, root_id));
            let facts = script.recv::<ReleaseFacts>().await;
            let Ok(facts) = facts else {
                return;
            };
            self.released(facts);
        });
    }

    fn released(self, facts: ReleaseFacts) {
        let mut awaits = self.awaits_release;
        awaits.set(false);
        let mut timer = self.mouse_up_timer;
        let count = timer.cloned();
        timer.set(count + 1);
        let tree = self.context.menu.tree;
        let mut allow_mouse_up = tree.allow_mouse_up;
        allow_mouse_up.set(false);
        let release = PressRelease {
            on_trigger: facts.on_trigger,
            in_positioner: facts.in_positioner,
            in_tree: facts.in_tree,
            within_trigger_bounds: facts.within_trigger_bounds,
        };
        let cancels = release_cancels_open(release);
        if !cancels {
            return;
        }
        let facts = EventFacts::click("mouseup", MOUSE);
        tree.close(OpenChangeReason::CancelOpen, facts);
    }

    fn note_open_method(self, interaction: &str) {
        let menu = self.context.menu;
        let is_open = menu.is_open_now();
        if is_open {
            return;
        }
        let method = interaction_of(interaction);
        let mut open_method = menu.open_method;
        open_method.set(method);
    }
}

pub(crate) fn is_press(event_type: &str) -> bool {
    event_type == CLICK || event_type == MOUSE_DOWN
}

pub(crate) fn is_press_or_key(event_type: &str) -> bool {
    let is_key = event_type == KEY_DOWN || event_type == KEY_UP;
    is_press(event_type) || is_key
}

pub(crate) fn is_mouse_like(pointer_type: &str) -> bool {
    pointer_type == MOUSE || pointer_type == PEN
}

fn is_tab_index(attribute: &Attribute) -> bool {
    attribute.name == "tabindex"
}

/// The pointer type a press reports: `virtual` for a screen reader's.
pub(crate) fn virtual_or(is_virtual: bool, pointer_type: String) -> String {
    if is_virtual {
        return VIRTUAL.to_string();
    }
    pointer_type
}
