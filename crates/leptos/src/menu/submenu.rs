//! A menu opened from an item of another, as Base UI's `Menu.SubmenuRoot`
//! and `Menu.SubmenuTrigger`.

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_core::button::{ButtonElement, ButtonState, PressEvent, press};
use ndekoui_core::hover_intent::{HoverSettings, OpenedWith, TriggerId};
use ndekoui_core::menu::{MenuLevel, submenu_trigger_tab_index};
use ndekoui_core::popup::OpenChangeReason;
use web_sys::Element;

use super::item::{ItemNode, element_of, item_key_down, join_menu_at};
use super::{MenuContext, MenuSettings, OpenRequest, start_menu, use_menu};
use crate::button::{KeyReading, bool_text, handle_key, handle_press, presence};
use crate::dialog::{click_interaction, interaction_of};
use crate::hover_intent::{Hover, HoverOptions, use_hover_intent};
use crate::id::use_id;

const MENU: &str = "menu";
const MENU_ITEM: &str = "menuitem";
const SPACE: &str = " ";
const CLICK: &str = "click";
const MOUSE_DOWN: &str = "mousedown";
const MOUSE: &str = "mouse";
const PEN: &str = "pen";
/// The submenu has one trigger.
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
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Whether the submenu starts open, for a submenu it controls itself.
    #[prop(optional)]
    default_open: bool,
    /// Runs when the submenu opens or closes.
    #[prop(into, optional)]
    on_open_change: Option<Callback<bool>>,
    /// Whether the submenu ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Whether the arrow keys wrap from the last item to the first and
    /// back.
    #[prop(optional, default = true)]
    loop_focus: bool,
    /// Whether the pointer highlights the item under it.
    #[prop(optional, default = true)]
    highlight_item_on_hover: bool,
    children: Children,
) -> impl IntoView {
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
    view! {
        <Provider value=SubmenuParent(parent)>
            <Provider value=context>{children()}</Provider>
        </Provider>
    }
}

/// What the submenu's trigger keeps between the events of a press.
#[derive(Clone, Copy)]
struct SubmenuTrigger {
    context: MenuContext,
    open_on_hover: bool,
    /// The pointer type of the press under way, which the `mousedown`
    /// handled, so its `click` does nothing more.
    press_pointer: StoredValue<Option<String>>,
    /// The pointer type of the last `pointerdown`, which a click without
    /// one reports.
    last_pointer: StoredValue<String>,
}

/// The item that opens a submenu, as Base UI's `Menu.SubmenuTrigger`: the
/// pointer resting on it, a press, Enter, Space or the arrow key toward
/// the submenu open it. Attributes given to it land on its `<div>`.
#[component]
pub fn MenuSubmenuTrigger(
    /// The item's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the trigger ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Whether the pointer resting on the trigger opens the submenu.
    #[prop(optional, default = true)]
    open_on_hover: bool,
    /// How long the pointer rests before the submenu opens, in
    /// milliseconds.
    #[prop(optional, default = 100)]
    delay: u32,
    /// How long the submenu waits to close once the pointer leaves, in
    /// milliseconds.
    #[prop(optional)]
    close_delay: u32,
    children: Children,
) -> impl IntoView {
    let context = use_menu();
    let menu = context.menu;
    let parent = use_context::<SubmenuParent>();
    let parent = parent
        .expect("MenuSubmenuTrigger is drawn inside MenuSubmenuRoot")
        .0;
    let is_disabled = Signal::derive(move || {
        let own = disabled.get();
        let from_root = menu.disabled.get();
        let from_parent = parent.menu.disabled.get();
        own || from_root || from_parent
    });
    let node = NodeRef::<html::Div>::new();
    let parts = join_menu_at(parent, is_disabled, ItemNode::Div(node));
    let highlighted = parts.highlighted;
    let trigger = SubmenuTrigger {
        context,
        open_on_hover,
        press_pointer: StoredValue::new(None),
        last_pointer: StoredValue::new(String::new()),
    };
    let hover = use_submenu_hover(
        context,
        parent,
        is_disabled,
        open_on_hover,
        delay,
        close_delay,
    );
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(loaded) = node.get() else {
            return;
        };
        let element: Element = loaded.into();
        menu.trigger.set(Some(element.clone()));
        hover.add_trigger(TRIGGER, element);
    });
    on_cleanup(move || {
        hover.remove_trigger(TRIGGER);
        let _ = menu.trigger.try_set(None);
    });
    let id = use_id();
    let state = move || ButtonState {
        disabled: is_disabled.get_untracked(),
        focusable_when_disabled: true,
    };
    let tab_index = move || {
        let is_open = menu.open.get();
        let is_highlighted = highlighted.get();
        submenu_trigger_tab_index(is_open, is_highlighted, false)
    };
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
        presence(is_open)
    };
    let data_highlighted = move || {
        let is_highlighted = highlighted.get();
        presence(is_highlighted)
    };
    let data_disabled = move || {
        let disabled = is_disabled.get();
        presence(disabled)
    };
    let aria_disabled = move || {
        let disabled = is_disabled.get();
        disabled.then(|| bool_text(true))
    };
    let pointer_down = move |event: ev::PointerEvent| {
        let pointer_type = event.pointer_type();
        trigger.last_pointer.set_value(pointer_type);
        let response = press(state(), PressEvent::PointerDown);
        handle_press(response, event, None);
    };
    let mouse_down = move |event: ev::MouseEvent| trigger.mouse_down(&event);
    let click = move |event: ev::MouseEvent| {
        let response = press(state(), PressEvent::Click);
        let toggle = Callback::new(move |event: ev::MouseEvent| trigger.click(&event));
        handle_press(response, event, Some(toggle));
    };
    let typing = parent.menu.typing;
    let key_down = move |event: ev::KeyboardEvent| {
        context.navigation.trigger_key_down(&event);
        let page_element = element_of(node);
        let reading = KeyReading {
            element: ButtonElement::Other,
            state: state(),
            page_element: page_element.as_ref(),
        };
        let stops_typed_space = Callback::new(move |event: ev::KeyboardEvent| {
            let is_space = event.key() == SPACE;
            let is_typing = typing.get_value();
            let types_space = is_space && is_typing;
            if types_space {
                event.prevent_default();
            }
        });
        handle_key(reading, &event, Some(stops_typed_space), item_key_down);
    };
    let focus = move |event: ev::FocusEvent| {
        let Some(element) = element_of(node) else {
            return;
        };
        parent
            .navigation
            .item_focus(element.as_ref(), event.as_ref());
    };
    // The browser blurs the trigger as a closing menu takes it out of the
    // page, after its state is gone.
    let blur = move |_| {
        let is_highlighted = highlighted.try_get_untracked();
        if is_highlighted == Some(true) {
            parent.menu.highlight(None);
        }
    };
    let mouse_move = move |event: ev::MouseEvent| {
        let Some(element) = element_of(node) else {
            return;
        };
        parent.navigation.item_mouse_move(element.as_ref(), &event);
        parent
            .menu
            .tree
            .item_hover(parent.menu.node.id, element.as_ref());
    };
    let pointer_leave = move |event: ev::PointerEvent| {
        parent.navigation.item_pointer_leave(&event);
    };
    view! {
        <div
            node_ref=node
            id=id
            role=MENU_ITEM
            tabindex=tab_index
            aria-haspopup=MENU
            aria-expanded=expanded
            aria-controls=controls
            aria-disabled=aria_disabled
            data-popup-open=popup_open
            data-highlighted=data_highlighted
            data-disabled=data_disabled
            class=move || class.get()
            on:pointerdown=pointer_down
            on:mousedown=mouse_down
            on:click=click
            on:keydown=key_down
            on:focus=focus
            on:blur=blur
            on:mousemove=mouse_move
            on:pointerleave=pointer_leave
        >
            {children()}
        </div>
    }
}

impl SubmenuTrigger {
    /// A `mousedown`: a press toggles the submenu, except the mouse's
    /// when the pointer opens it by resting, as Floating UI's `useClick`
    /// with its `mousedown` event and `ignoreMouse`.
    fn mouse_down(self, event: &ev::MouseEvent) {
        let is_main_button = event.button() == 0;
        if !is_main_button {
            return;
        }
        let pointer = self.last_pointer.get_value();
        self.press_pointer.set_value(Some(pointer.clone()));
        let is_mouse_like = is_mouse_like(&pointer);
        let ignores = is_mouse_like && self.open_on_hover;
        if ignores {
            return;
        }
        self.note_open_method(&pointer);
        let event: &web_sys::Event = event.as_ref();
        self.toggle(event);
    }

    /// A `click`: the `mousedown` handled a pointer's press, so only a
    /// click from Enter or Space toggles the submenu.
    fn click(self, event: &ev::MouseEvent) {
        let pressed = self.press_pointer.get_value();
        self.press_pointer.set_value(None);
        if pressed.is_some() {
            return;
        }
        let interaction = click_interaction(event, self.last_pointer);
        self.note_open_method(&interaction);
        let event: &web_sys::Event = event.as_ref();
        self.toggle(event);
    }

    /// Opens a closed submenu, and closes an open one unless the pointer
    /// opened it by resting, as `useClick`'s `toggle` and `stickIfOpen`.
    fn toggle(self, event: &web_sys::Event) {
        let menu = self.context.menu;
        let is_open = menu.open.get_untracked();
        let opening_event = menu.opening_event();
        let opened_by_press = opening_event.as_deref().is_some_and(is_press);
        let sticks = self.open_on_hover && !opened_by_press;
        let stays_open = is_open && sticks;
        let next_open = !is_open || stays_open;
        let trigger = menu.trigger.get_untracked();
        menu.set_open(OpenRequest {
            open: next_open,
            reason: Some(OpenChangeReason::TriggerPress),
            event: Some(event.clone()),
            trigger,
        });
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

/// Opens the submenu as the pointer rests on its trigger and closes it as
/// the pointer leaves, through the safe triangle toward the submenu, as
/// Base UI's `MenuSubmenuTrigger` sets up `useHoverReferenceInteraction`.
fn use_submenu_hover(
    context: MenuContext,
    parent: MenuContext,
    disabled: Signal<bool>,
    open_on_hover: bool,
    delay: u32,
    close_delay: u32,
) -> Hover {
    let menu = context.menu;
    let tree = menu.tree;
    let node_id = menu.node.id;
    let handle: StoredValue<Option<Hover>> = StoredValue::new(None);
    let on_open = Callback::new(move |_trigger: TriggerId| {
        let trigger = menu.trigger.get_untracked();
        menu.set_open(OpenRequest {
            open: true,
            reason: Some(OpenChangeReason::TriggerHover),
            event: None,
            trigger,
        });
        if let Some(hover) = handle.get_value() {
            hover.opened(OpenedWith::Hover);
        }
    });
    let on_close = Callback::new(move |()| {
        let request = OpenRequest::close(OpenChangeReason::TriggerHover, None);
        menu.set_open(request);
        if let Some(hover) = handle.get_value() {
            hover.closed(true);
        }
    });
    let enabled = Signal::derive(move || {
        let hover_enabled = menu.hover_enabled.get();
        let is_disabled = disabled.get();
        hover_enabled && open_on_hover && !is_disabled
    });
    let settings = HoverSettings {
        mouse_only: true,
        open_delay: delay,
        close_delay,
        rest_ms: delay,
        safe_polygon: true,
        block_pointer_events: true,
        ..HoverSettings::default()
    };
    let active_trigger = Signal::derive(move || {
        let is_mounted = menu.transition.is_mounted();
        is_mounted.then_some(TRIGGER)
    });
    let closing = Signal::derive(move || menu.transition.ending_style().is_some());
    let has_open_child = Signal::derive(move || tree.has_open_child(node_id));
    let waits_for_pointer = delay > 0;
    let should_open = waits_for_pointer
        .then(|| Callback::new(move |()| parent.menu.allow_mouse_enter.get_untracked()));
    let parent_popup = Callback::new(move |()| parent.menu.positioner.get_untracked());
    let keeps_on_leave = Callback::new(move |_event: ev::MouseEvent| tree.has_open_child(node_id));
    let hover = use_hover_intent(HoverOptions {
        enabled,
        settings: Signal::stored(settings),
        open: menu.open,
        trigger: active_trigger,
        closing,
        popup: menu.positioner.into(),
        has_open_child,
        should_open,
        parent_popup: Some(parent_popup),
        keeps_on_leave: Some(keeps_on_leave),
        move_opens: true,
        guard_stale_open: true,
        ..HoverOptions::new(on_open, on_close)
    });
    handle.set_value(Some(hover));
    follow_other_changes(context, hover);
    hover
}

/// Tells the hover intent about the submenu's changes it did not make: a
/// press or a key opened or closed the submenu.
fn follow_other_changes(context: MenuContext, hover: Hover) {
    let menu = context.menu;
    Effect::new(move |_| {
        let is_open = menu.open.get();
        let state = menu.state.get_untracked();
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
