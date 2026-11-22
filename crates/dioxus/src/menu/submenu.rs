//! Submenus, as Base UI's `Menu.SubmenuRoot` and `Menu.SubmenuTrigger`.

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_core::button::{ButtonElement, ButtonState, PressEvent, press};
use ndekoui_core::hover_intent::{HoverSettings, OpenedWith, TriggerId};
use ndekoui_core::menu::{MenuLevel, submenu_trigger_tab_index};
use ndekoui_core::popup::OpenChangeReason;

use super::item::{item_key_down, join_menu, stop_typed_space};
use super::{
    EventFacts, Menu, MenuContext, MenuSettings, OpenRequest, interaction_of, start_menu, use_menu,
};
use crate::button::{bool_text, handle_key, presence};
use crate::hover_intent::{Hover, HoverOptions, use_hover_intent};
use crate::id::use_id;

const MENU: &str = "menu";
const MENU_ITEM: &str = "menuitem";
const CLICK: &str = "click";
const MOUSE_DOWN: &str = "mousedown";
const MOUSE: &str = "mouse";
const PEN: &str = "pen";

/// The submenu's only trigger, for its hover.
const TRIGGER: TriggerId = 0;

/// The menu a submenu opens from, for its trigger, which is one of that
/// menu's items.
#[derive(Clone, Copy)]
struct SubmenuParent(MenuContext);

/// Groups the parts of a submenu, as Base UI's `Menu.SubmenuRoot`: a
/// `MenuSubmenuTrigger` among the items of the menu around it, and the
/// submenu's own portal, positioner and popup. It draws no element.
#[component]
pub fn MenuSubmenuRoot(
    /// Whether the submenu is open, for a submenu the caller controls.
    open: Option<bool>,
    /// Whether the submenu starts open, for a submenu it controls itself.
    #[props(default)]
    default_open: bool,
    /// Runs when the submenu opens or closes.
    on_open_change: Option<EventHandler<bool>>,
    /// Whether the submenu ignores the user.
    #[props(default)]
    disabled: bool,
    /// Whether the arrow keys wrap from the last item to the first and
    /// back.
    #[props(default = true)]
    loop_focus: bool,
    /// Whether the pointer highlights the item under it.
    #[props(default = true)]
    highlight_item_on_hover: bool,
    children: Element,
) -> Element {
    let parent = use_menu();
    let settings = MenuSettings {
        open,
        default_open,
        on_open_change,
        modal: false,
        disabled,
        loop_focus,
        highlight_item_on_hover,
        level: MenuLevel::Submenu,
    };
    let tree = parent.menu.tree;
    let parent_node = Some(parent.menu.node.id);
    let context = start_menu(settings, tree, parent_node);
    use_context_provider(move || SubmenuParent(parent));
    use_context_provider(move || context);
    rsx! {
        {children}
    }
}

/// What the submenu's trigger keeps between the events of a press.
#[derive(Clone, Copy)]
struct SubmenuTrigger {
    context: MenuContext,
    open_on_hover: bool,
    /// The pointer type of the press under way, which the `mousedown`
    /// handled, so its `click` does nothing more.
    press_pointer: CopyValue<Option<String>>,
    /// The pointer type of the last `pointerdown`, empty after a key.
    last_pointer: CopyValue<String>,
}

/// The item that opens a submenu, as Base UI's `Menu.SubmenuTrigger`: the
/// pointer resting on it, a press, Enter, Space or the arrow key toward
/// the submenu open it. Other attributes reach its `<div>`.
#[component]
pub fn MenuSubmenuTrigger(
    /// The item's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the trigger ignores the user.
    #[props(default)]
    disabled: bool,
    /// Whether the pointer resting on the trigger opens the submenu.
    #[props(default = true)]
    open_on_hover: bool,
    /// How long the pointer rests before the submenu opens, in
    /// milliseconds.
    #[props(default = 100)]
    delay: u32,
    /// How long the submenu waits to close once the pointer leaves, in
    /// milliseconds.
    #[props(default)]
    close_delay: u32,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_menu();
    let menu = context.menu;
    let parent = try_use_context::<SubmenuParent>();
    let parent = parent
        .expect("MenuSubmenuTrigger is drawn inside MenuSubmenuRoot")
        .0;
    let own_disabled = disabled;
    let is_disabled_memo = use_memo(use_reactive((&own_disabled,), move |(own,)| {
        let from_root = (menu.disabled)();
        let from_parent = (parent.menu.disabled)();
        own || from_root || from_parent
    }));
    let parts = join_menu(parent, is_disabled_memo);
    let mut trigger_item = menu.trigger_item;
    trigger_item.set(Some(parts.number));
    let trigger = use_hook(|| SubmenuTrigger {
        context,
        open_on_hover,
        press_pointer: CopyValue::new(None),
        last_pointer: CopyValue::new(String::new()),
    });
    let is_disabled = is_disabled_memo();
    let hover = use_submenu_hover(
        context,
        parent,
        is_disabled,
        open_on_hover,
        delay,
        close_delay,
    );
    let id = use_id();
    let anchor = menu.anchor;
    let mounted_id = id.clone();
    let mounted = move |event: MountedEvent| {
        anchor.on_mounted(event);
        let mut trigger_id = menu.trigger_id;
        trigger_id.set(Some(mounted_id.clone()));
        hover.add_trigger(TRIGGER, anchor);
        parent.menu.items_changed();
    };
    use_drop(move || {
        hover.remove_trigger(TRIGGER);
        let mut trigger_id = menu.trigger_id;
        let _ = trigger_id.try_write().map(|mut held| *held = None);
    });
    let state = ButtonState {
        disabled: is_disabled,
        focusable_when_disabled: true,
    };
    let is_open = menu.is_open();
    let is_highlighted = (parts.highlighted)();
    let tab_index = submenu_trigger_tab_index(is_open, is_highlighted, false);
    let popup_id = menu.popup_id.cloned();
    let controls = is_open.then_some(popup_id);
    let aria_disabled = is_disabled.then(|| bool_text(true));
    let mark = parts.mark;
    let mark_value = mark.cloned();
    let pointer_down = move |event: PointerEvent| {
        let mut last_pointer = trigger.last_pointer;
        last_pointer.set(event.pointer_type());
        let response = press(state, PressEvent::PointerDown);
        if response.prevent_default {
            event.prevent_default();
        }
    };
    let mouse_down = move |event: MouseEvent| trigger.mouse_down(&event);
    let click = move |event: MouseEvent| {
        let response = press(state, PressEvent::Click);
        if response.prevent_default {
            event.prevent_default();
        }
        if !response.calls_handler {
            return;
        }
        trigger.click();
    };
    let typing = parent.menu.typing;
    let key_down = move |event: KeyboardEvent| {
        let mut last_pointer = trigger.last_pointer;
        last_pointer.set(String::new());
        context.navigation.trigger_key_down(&event);
        if !is_disabled {
            stop_typed_space(&event, typing.cloned());
        }
        handle_key(ButtonElement::Other, state, event, None, item_key_down);
    };
    let focus = move |_event: FocusEvent| {
        let held = mark.read();
        let index = parent.menu.index_of_now(&held);
        drop(held);
        let Some(index) = index else {
            return;
        };
        parent.navigation.item_focus(index);
    };
    let highlighted = parts.highlighted;
    let blur = move |_event: FocusEvent| {
        parent.navigation.item_blur();
        let is_highlighted = *highlighted.peek();
        if is_highlighted {
            parent.menu.highlight(None);
        }
    };
    let number = parts.number;
    let mouse_move = move |_event: MouseEvent| {
        let held = mark.read();
        let index = parent.menu.index_of_now(&held);
        drop(held);
        if let Some(index) = index {
            parent.navigation.item_mouse_move(index);
        }
        parent.menu.tree.item_hover(parent.menu.node.id, number);
    };
    let pointer_enter = move |_event: PointerEvent| parent.navigation.item_pointer_enter();
    let pointer_leave = move |event: PointerEvent| {
        parent.navigation.item_pointer_leave(event.pointer_type());
    };
    rsx! {
        div {
            id,
            role: MENU_ITEM,
            tabindex: tab_index,
            "aria-haspopup": MENU,
            "aria-expanded": bool_text(is_open),
            "aria-controls": controls,
            "aria-disabled": aria_disabled,
            "data-popup-open": presence(is_open),
            "data-highlighted": presence(is_highlighted),
            "data-disabled": presence(is_disabled),
            class,
            "data-ndekoui-menu-item": mark_value,
            "data-ndekoui-anchor": anchor.mark(),
            onmounted: mounted,
            onpointerdown: pointer_down,
            onmousedown: mouse_down,
            onclick: click,
            onkeydown: key_down,
            onfocus: focus,
            onblur: blur,
            onmousemove: mouse_move,
            onpointerenter: pointer_enter,
            onpointerleave: pointer_leave,
            ..attributes,
            {children}
        }
    }
}

impl SubmenuTrigger {
    fn mouse_down(self, event: &MouseEvent) {
        let button = event.trigger_button();
        let is_main_button = button == Some(MouseButton::Primary);
        if !is_main_button {
            return;
        }
        let pointer = self.last_pointer.cloned();
        let mut press_pointer = self.press_pointer;
        press_pointer.set(Some(pointer.clone()));
        let is_mouse_like = is_mouse_like(&pointer);
        let ignores = is_mouse_like && self.open_on_hover;
        if ignores {
            return;
        }
        self.note_open_method(&pointer);
        let facts = EventFacts::click(MOUSE_DOWN, &pointer);
        self.toggle(facts);
    }

    fn click(self) {
        let mut press_pointer = self.press_pointer;
        let pressed = press_pointer.cloned();
        press_pointer.set(None);
        if pressed.is_some() {
            return;
        }
        let pointer = self.last_pointer.cloned();
        self.note_open_method(&pointer);
        let facts = EventFacts::click(CLICK, &pointer);
        self.toggle(facts);
    }

    fn toggle(self, facts: EventFacts) {
        let menu = self.context.menu;
        let is_open = menu.is_open_now();
        let opening_event = menu.open_event.cloned();
        let opened_by_press = opening_event.is_some_and(is_press);
        let sticks = self.open_on_hover && !opened_by_press;
        let stays_open = is_open && sticks;
        let next_open = !is_open || stays_open;
        menu.set_open(OpenRequest {
            open: next_open,
            reason: Some(OpenChangeReason::TriggerPress),
            facts,
            from_trigger: true,
        });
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

/// The hover that opens a submenu from its trigger, as Base UI's
/// `SubmenuTrigger` sets up `useHoverReferenceInteraction`, with the safe
/// polygon toward the submenu.
fn use_submenu_hover(
    context: MenuContext,
    parent: MenuContext,
    disabled: bool,
    open_on_hover: bool,
    delay: u32,
    close_delay: u32,
) -> Hover {
    let menu = context.menu;
    let tree = menu.tree;
    let node_id = menu.node.id;
    let handle = menu.hover;
    let on_open = use_callback(move |_trigger: TriggerId| {
        menu.set_open(OpenRequest {
            open: true,
            reason: Some(OpenChangeReason::TriggerHover),
            facts: EventFacts::default(),
            from_trigger: true,
        });
        if let Some(hover) = handle.cloned() {
            hover.opened(OpenedWith::Hover);
        }
    });
    let on_close = use_callback(move |()| {
        let request = OpenRequest::close(OpenChangeReason::TriggerHover, EventFacts::default());
        menu.set_open(request);
        if let Some(hover) = handle.cloned() {
            hover.closed(true);
        }
    });
    let hover_enabled = (menu.hover_enabled)();
    let enabled = hover_enabled && open_on_hover && !disabled;
    let settings = HoverSettings {
        mouse_only: true,
        open_delay: delay,
        close_delay,
        rest_ms: delay,
        safe_polygon: true,
        block_pointer_events: true,
        ..HoverSettings::default()
    };
    let is_mounted = menu.transition.is_mounted();
    let mut active_trigger = use_signal(move || is_mounted.then_some(TRIGGER));
    let follow_mount = use_reactive((&is_mounted,), move |(is_mounted,)| {
        let next = is_mounted.then_some(TRIGGER);
        let current = *active_trigger.peek();
        if current == next {
            return;
        }
        active_trigger.set(next);
    });
    use_effect(follow_mount);
    let transition = menu.transition;
    let is_closing = use_callback(move |()| transition.ending_style().is_some());
    let has_open_child = use_callback(move |()| tree.has_open_child_now(node_id));
    let should_open = use_callback(move |()| *parent.menu.allow_mouse_enter.peek());
    let waits_for_pointer = delay > 0;
    let should_open = waits_for_pointer.then_some(should_open);
    let keeps_on_leave = use_callback(move |_leave| tree.has_open_child_now(node_id));
    let parent_hover = parent.menu.hover.cloned();
    let hover = use_hover_intent(HoverOptions {
        enabled,
        settings,
        is_closing: Some(is_closing),
        should_open,
        parent: parent_hover,
        has_open_child: Some(has_open_child),
        keeps_on_leave: Some(keeps_on_leave),
        move_opens: true,
        guard_stale_open: true,
        ..HoverOptions::new(menu.open, active_trigger, on_open, on_close)
    });
    let mut held = handle;
    held.set(Some(hover));
    follow_other_changes(menu, hover);
    hover
}

/// Tells the hover of the opens and closes it did not make, so it knows
/// how the submenu opened.
fn follow_other_changes(menu: Menu, hover: Hover) {
    let is_open = menu.is_open();
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&is_open,), move |(is_open,)| {
        let state = *menu.state.peek();
        let by_hover = state.reason == Some(OpenChangeReason::TriggerHover);
        if by_hover {
            return;
        }
        if !is_open {
            hover.closed(false);
            return;
        }
        let with = opened_with_of(state.reason);
        hover.opened(with);
    });
    use_effect(follow);
}

fn opened_with_of(reason: Option<OpenChangeReason>) -> OpenedWith {
    match reason {
        Some(OpenChangeReason::TriggerPress) => OpenedWith::Press,
        Some(OpenChangeReason::ListNavigation) => OpenedWith::Key,
        _ => OpenedWith::Other,
    }
}

/// Whether a pointer type is the mouse's or a pen's, which hover opens
/// for.
fn is_mouse_like(pointer: &str) -> bool {
    let is_mouse = pointer == MOUSE;
    let is_pen = pointer == PEN;
    is_mouse || is_pen
}

/// Whether an event that opened the submenu was a press.
fn is_press(event_type: &str) -> bool {
    event_type == CLICK || event_type == MOUSE_DOWN
}
