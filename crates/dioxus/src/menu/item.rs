//! The menu's items, as Base UI's `Menu.Item`, `Menu.CheckboxItem`,
//! `Menu.RadioGroup`, `Menu.RadioItem`, their indicators, `Menu.Group`
//! and `Menu.GroupLabel`.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::button::{
    ButtonElement, ButtonState, CompositeButtonState, KeyEvent, KeyResponse, PressEvent,
    composite_button_attributes, composite_key_down, press,
};
use ndekoui_core::menu::item_tab_index;
use ndekoui_core::popup::OpenChangeReason;

use super::{EventFacts, ITEM_ATTRIBUTE, MenuContext, use_menu};
use crate::button::{bool_text, handle_key, presence};
use crate::id::use_id;
use crate::motion::use_transition_status;

const MENU_ITEM: &str = "menuitem";
const MENU_ITEM_CHECKBOX: &str = "menuitemcheckbox";
const MENU_ITEM_RADIO: &str = "menuitemradio";
const GROUP: &str = "group";
const TRUE: &str = "true";
const SPACE: &str = " ";
const MOUSE: &str = "mouse";

/// Clicks the element a selector finds as a mouse gesture would: `detail`
/// 1 and the `mouse` pointer type, with the modifier keys of the release,
/// as Base UI clicks a menu item released after a press on its trigger.
const CLICK_AS_MOUSE: &str = r#"
const [selector, shiftKey, ctrlKey, altKey, metaKey] = await dioxus.recv();
const target = document.querySelector(selector);
if (target) {
  const init = { bubbles: true, cancelable: true, composed: true, detail: 1, pointerType: "mouse", shiftKey, ctrlKey, altKey, metaKey };
  target.dispatchEvent(new PointerEvent("click", init));
}
"#;

/// The number of the next item.
static NEXT_ITEM: AtomicU64 = AtomicU64::new(0);

/// One item as the page shows it: its mark, and the state its attributes
/// and indicators read.
#[derive(Clone, Copy)]
pub(super) struct ItemParts {
    /// The item's number, which its mark ends with.
    pub(super) number: u64,
    pub(super) mark: CopyValue<String>,
    pub(super) highlighted: Memo<bool>,
    pub(super) disabled: Memo<bool>,
}

/// Joins the item to the list of the menu `context`, and tells whether
/// the menu highlights it. The item tells the menu once it mounts and as
/// it leaves.
pub(super) fn join_menu(context: MenuContext, disabled: Memo<bool>) -> ItemParts {
    let menu = context.menu;
    let number = use_hook(|| NEXT_ITEM.fetch_add(1, Ordering::Relaxed));
    let mark = use_hook(move || CopyValue::new(menu.item_mark(number)));
    use_drop(move || menu.items_changed());
    let highlighted = use_memo(move || {
        let held = mark.read();
        let index = menu.index_of(&held);
        let active = (menu.active)();
        index.is_some() && index == active
    });
    ItemParts {
        number,
        mark,
        highlighted,
        disabled,
    }
}

/// Gives the item the `label` typing matches instead of its text, until
/// it leaves.
fn label_item(context: MenuContext, parts: ItemParts, label: Option<String>) {
    let menu = context.menu;
    let mark = parts.mark;
    use_hook(move || {
        let held = mark.cloned();
        menu.set_label(&held, label);
    });
    use_drop(move || {
        let held = mark.cloned();
        menu.set_label(&held, None);
    });
}

/// Whether an item ignores the user: it does or its menu does.
fn use_disabled(context: MenuContext, own: bool) -> Memo<bool> {
    let menu = context.menu;
    use_memo(use_reactive((&own,), move |(own,)| {
        let menu_disabled = (menu.disabled)();
        own || menu_disabled
    }))
}

/// What sets one kind of item apart.
struct ItemSetup {
    role: &'static str,
    /// Whether a checkable item is checked.
    checked: Option<Memo<bool>>,
    /// Whether a press closes the menu.
    close_on_click: bool,
    /// The caller's handler of a press.
    on_click: Option<EventHandler<MouseEvent>>,
    /// What the item does as it is pressed, after the caller's handler and
    /// before the menu closes: a checkbox flips, a radio takes its value.
    action: Option<Callback<()>>,
    /// Whether the item is a link: it draws an `<a>`.
    link: bool,
    /// Where a link item leads.
    href: Option<String>,
}

/// What an item keeps between the events of a press.
#[derive(Clone, Copy)]
struct Press {
    /// The pointer type of the last `pointerdown`, empty after a key.
    last_pointer: CopyValue<String>,
}

/// Draws an item: a `<div>` with Base UI's attributes and handlers, which
/// a click, Enter or Space presses.
fn draw_item(
    context: MenuContext,
    parts: ItemParts,
    setup: ItemSetup,
    class: Option<String>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let menu = context.menu;
    let navigation = context.navigation;
    let id = use_id();
    let item_press = use_hook(|| Press {
        last_pointer: CopyValue::new(String::new()),
    });
    let mark = parts.mark;
    let number = parts.number;
    let is_disabled = (parts.disabled)();
    let is_highlighted = (parts.highlighted)();
    let state = ButtonState {
        disabled: is_disabled,
        focusable_when_disabled: true,
    };
    let is_open = menu.is_open();
    let tab_index = item_tab_index(is_open, is_highlighted, false);
    let composite = CompositeButtonState {
        disabled: is_disabled,
        focusable_when_disabled: Some(true),
    };
    let base = composite_button_attributes(ButtonElement::Other, composite);
    let aria_disabled = base.aria_disabled.map(bool_text);
    let data_disabled = presence(is_disabled);
    let data_highlighted = presence(is_highlighted);
    let checked = setup.checked.map(|checked| checked());
    let aria_checked = checked.map(bool_text);
    let data_checked = checked.and_then(presence);
    let unchecked = checked.map(|checked| !checked);
    let data_unchecked = unchecked.and_then(presence);
    let close_on_click = setup.close_on_click;
    let on_click = setup.on_click;
    let action = setup.action;
    let role = setup.role;
    let mark_value = mark.cloned();
    let mounted = move |_event: MountedEvent| menu.items_changed();
    let click = move |event: MouseEvent| {
        let response = press(state, PressEvent::Click);
        if response.prevent_default {
            event.prevent_default();
        }
        if !response.calls_handler {
            return;
        }
        if let Some(on_click) = on_click {
            on_click.call(event.clone());
        }
        if let Some(action) = action {
            action.call(());
        }
        let held = mark.read();
        let index = menu.index_of_now(&held);
        drop(held);
        if let Some(index) = index {
            navigation.item_click(index);
        }
        if !close_on_click {
            return;
        }
        let pointer = item_press.last_pointer.cloned();
        let facts = EventFacts::click("click", &pointer);
        menu.tree.close(OpenChangeReason::ItemPress, facts);
    };
    let pointer_down = move |event: PointerEvent| {
        let mut last_pointer = item_press.last_pointer;
        last_pointer.set(event.pointer_type());
        let response = press(state, PressEvent::PointerDown);
        if response.prevent_default {
            event.prevent_default();
        }
    };
    let typing = menu.typing;
    let link = setup.link;
    let href = setup.href;
    let element = button_element_of(link);
    let key_down = move |event: KeyboardEvent| {
        let mut last_pointer = item_press.last_pointer;
        last_pointer.set(String::new());
        if !is_disabled {
            stop_typed_space(&event, typing.cloned());
        }
        handle_key(element, state, event, None, item_key_down);
    };
    let focus = move |_event: FocusEvent| {
        let held = mark.read();
        let index = menu.index_of_now(&held);
        drop(held);
        let Some(index) = index else {
            return;
        };
        navigation.item_focus(index);
    };
    let blur = move |_event: FocusEvent| navigation.item_blur();
    let mouse_move = move |_event: MouseEvent| {
        let held = mark.read();
        let index = menu.index_of_now(&held);
        drop(held);
        if let Some(index) = index {
            navigation.item_mouse_move(index);
        }
        menu.tree.item_hover(menu.node.id, number);
    };
    let pointer_enter = move |_event: PointerEvent| navigation.item_pointer_enter();
    let pointer_leave = move |event: PointerEvent| {
        navigation.item_pointer_leave(event.pointer_type());
    };
    let mouse_up = move |event: MouseEvent| {
        let is_regular = role == MENU_ITEM;
        let allows_release = menu.tree.allow_mouse_up.cloned();
        let presses = is_regular && allows_release;
        if !presses {
            return;
        }
        let mut last_pointer = item_press.last_pointer;
        last_pointer.set(MOUSE.to_string());
        let held = mark.cloned();
        click_as_mouse(ITEM_ATTRIBUTE, &held, &event);
    };
    if !link {
        return rsx! {
            div {
                id,
                role,
                tabindex: tab_index,
                "aria-checked": aria_checked,
                "aria-disabled": aria_disabled,
                "data-checked": data_checked,
                "data-unchecked": data_unchecked,
                "data-disabled": data_disabled,
                "data-highlighted": data_highlighted,
                class,
                "data-ndekoui-menu-item": mark_value,
                onmounted: mounted,
                onclick: click,
                onpointerdown: pointer_down,
                onkeydown: key_down,
                onfocus: focus,
                onblur: blur,
                onmousemove: mouse_move,
                onpointerenter: pointer_enter,
                onpointerleave: pointer_leave,
                onmouseup: mouse_up,
                ..attributes,
                {children}
            }
        };
    }
    rsx! {
        a {
            href,
            id,
            role,
            tabindex: tab_index,
            "aria-checked": aria_checked,
            "aria-disabled": aria_disabled,
            "data-checked": data_checked,
            "data-unchecked": data_unchecked,
            "data-disabled": data_disabled,
            "data-highlighted": data_highlighted,
            class,
            "data-ndekoui-menu-item": mark_value,
            onmounted: mounted,
            onclick: click,
            onpointerdown: pointer_down,
            onkeydown: key_down,
            onfocus: focus,
            onblur: blur,
            onmousemove: mouse_move,
            onpointerenter: pointer_enter,
            onpointerleave: pointer_leave,
            onmouseup: mouse_up,
            ..attributes,
            {children}
        }
    }
}

/// How an item takes Enter: the browser follows a link.
fn button_element_of(link: bool) -> ButtonElement {
    if link {
        return ButtonElement::Link;
    }
    ButtonElement::Other
}

/// Holds Space back while the user types, so it types rather than
/// presses the item.
pub(crate) fn stop_typed_space(event: &KeyboardEvent, is_typing: bool) {
    let key = event.key().to_string();
    let is_space = key == SPACE;
    let types_space = is_space && is_typing;
    if types_space {
        event.prevent_default();
    }
}

/// Clicks the item whose `attribute` holds `mark` as a mouse gesture
/// would.
pub(crate) fn click_as_mouse(attribute: &str, mark: &str, event: &MouseEvent) {
    let modifiers = event.modifiers();
    let selector = format!("[{attribute}=\"{mark}\"]");
    let sent = (
        selector,
        modifiers.shift(),
        modifiers.ctrl(),
        modifiers.alt(),
        modifiers.meta(),
    );
    let script = document::eval(CLICK_AS_MOUSE);
    let _ = script.send(sent);
}

/// The keys of an item, as Base UI's composite button reads them: Enter
/// and Space press it, while the typeahead lets Space type.
pub(crate) fn item_key_down(
    element: ButtonElement,
    state: ButtonState,
    event: KeyEvent,
) -> KeyResponse {
    let composite = CompositeButtonState {
        disabled: state.disabled,
        focusable_when_disabled: Some(state.focusable_when_disabled),
    };
    composite_key_down(element, composite, event, true)
}

/// An action of the menu, as Base UI's `Menu.Item`: a press runs
/// `onclick` and closes the menu. Other attributes reach its `<div>`.
#[component]
pub fn MenuItem(
    /// The item's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the item ignores the user.
    #[props(default)]
    disabled: bool,
    /// Whether a press closes the menu.
    #[props(default = true)]
    close_on_click: bool,
    /// Runs on a press.
    onclick: Option<EventHandler<MouseEvent>>,
    /// The text typing matches, instead of the item's own text.
    #[props(into)]
    label: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_menu();
    let disabled = use_disabled(context, disabled);
    let parts = join_menu(context, disabled);
    label_item(context, parts, label);
    let setup = ItemSetup {
        role: MENU_ITEM,
        checked: None,
        close_on_click,
        on_click: onclick,
        action: None,
        link: false,
        href: None,
    };
    draw_item(context, parts, setup, class, attributes, children)
}

/// A link of the menu, as Base UI's `Menu.LinkItem`: an `<a>` the
/// browser follows on a click or Enter, and Space presses. The menu stays
/// open unless `close_on_click`. Other attributes reach its `<a>`.
#[component]
pub fn MenuLinkItem(
    /// Where the link leads.
    #[props(into)]
    href: Option<String>,
    /// The item's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether a press closes the menu.
    #[props(default)]
    close_on_click: bool,
    /// The text typing matches, instead of the item's own text.
    #[props(into)]
    label: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_menu();
    let disabled = use_memo(|| false);
    let parts = join_menu(context, disabled);
    label_item(context, parts, label);
    let setup = ItemSetup {
        role: MENU_ITEM,
        checked: None,
        close_on_click,
        on_click: None,
        action: None,
        link: true,
        href,
    };
    draw_item(context, parts, setup, class, attributes, children)
}

/// What a checkable item's indicator reads.
#[derive(Clone, Copy)]
struct CheckState {
    checked: Memo<bool>,
    disabled: Memo<bool>,
    highlighted: Memo<bool>,
}

/// An item that turns a setting on or off, as Base UI's
/// `Menu.CheckboxItem`. Other attributes reach its `<div>`.
#[component]
pub fn MenuCheckboxItem(
    /// The item's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the item is checked, for an item the caller controls.
    checked: Option<bool>,
    /// Whether the item starts checked, for an item it controls itself.
    #[props(default)]
    default_checked: bool,
    /// Runs when a press checks or unchecks the item.
    on_checked_change: Option<EventHandler<bool>>,
    /// Whether the item ignores the user.
    #[props(default)]
    disabled: bool,
    /// Whether a press closes the menu.
    #[props(default)]
    close_on_click: bool,
    /// Runs on a press.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_menu();
    let own_checked = use_signal(|| default_checked);
    let is_checked = use_memo(use_reactive((&checked,), move |(checked,)| {
        let own = own_checked();
        checked.unwrap_or(own)
    }));
    let flip = use_callback(move |()| {
        let current = *is_checked.peek();
        let next = !current;
        if let Some(on_checked_change) = on_checked_change {
            on_checked_change.call(next);
        }
        let mut own = own_checked;
        own.set(next);
    });
    let disabled = use_disabled(context, disabled);
    let parts = join_menu(context, disabled);
    let setup = ItemSetup {
        role: MENU_ITEM_CHECKBOX,
        checked: Some(is_checked),
        close_on_click,
        on_click: onclick,
        action: Some(flip),
        link: false,
        href: None,
    };
    use_context_provider(|| CheckState {
        checked: is_checked,
        disabled,
        highlighted: parts.highlighted,
    });
    draw_item(context, parts, setup, class, attributes, children)
}

/// What the radio items of a group share.
#[derive(Clone, Copy)]
struct RadioGroupState {
    value: Memo<Option<String>>,
    choose: Callback<String>,
    disabled: Memo<bool>,
}

/// Where a group's label gives its id.
#[derive(Clone, Copy)]
struct GroupLabelSlot(Signal<Option<String>>);

/// Radio items that share one value, as Base UI's `Menu.RadioGroup`.
/// Other attributes reach its `<div>`.
#[component]
pub fn MenuRadioGroup(
    /// The group's classes.
    #[props(into)]
    class: Option<String>,
    /// The chosen value, for a group the caller controls.
    #[props(into)]
    value: Option<String>,
    /// The value chosen at first, for a group it controls itself.
    #[props(into)]
    default_value: Option<String>,
    /// Runs when a press chooses another value.
    on_value_change: Option<EventHandler<String>>,
    /// Whether the group's items ignore the user.
    #[props(default)]
    disabled: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let own_value = use_signal(move || default_value);
    let current = use_memo(use_reactive((&value,), move |(value,)| {
        let own = own_value();
        value.or(own)
    }));
    let choose = use_callback(move |chosen: String| {
        if let Some(on_value_change) = on_value_change {
            on_value_change.call(chosen.clone());
        }
        let mut own = own_value;
        own.set(Some(chosen));
    });
    let is_disabled = use_memo(use_reactive((&disabled,), move |(disabled,)| disabled));
    use_context_provider(|| RadioGroupState {
        value: current,
        choose,
        disabled: is_disabled,
    });
    let label = use_signal(|| None);
    use_context_provider(|| GroupLabelSlot(label));
    let aria_disabled = disabled.then_some(TRUE);
    rsx! {
        div {
            role: GROUP,
            "aria-labelledby": label(),
            "aria-disabled": aria_disabled,
            class,
            ..attributes,
            {children}
        }
    }
}

/// One choice of a `MenuRadioGroup`, as Base UI's `Menu.RadioItem`.
/// Other attributes reach its `<div>`.
#[component]
pub fn MenuRadioItem(
    /// The value the item chooses.
    #[props(into)]
    value: String,
    /// The item's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the item ignores the user.
    #[props(default)]
    disabled: bool,
    /// Whether a press closes the menu.
    #[props(default)]
    close_on_click: bool,
    /// Runs on a press.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_menu();
    let group = try_use_context::<RadioGroupState>();
    let group = group.expect("MenuRadioItem is drawn inside MenuRadioGroup");
    let own_value = use_hook(|| CopyValue::new(value.clone()));
    let mut held_value = own_value;
    held_value.set(value);
    let is_checked = use_memo(move || {
        let chosen = (group.value)();
        let mine = own_value.cloned();
        chosen.as_deref() == Some(mine.as_str())
    });
    let choose = use_callback(move |()| {
        let mine = own_value.cloned();
        group.choose.call(mine);
    });
    let own_disabled = disabled;
    let disabled = use_memo(use_reactive((&own_disabled,), move |(own,)| {
        let from_group = (group.disabled)();
        let from_menu = (context.menu.disabled)();
        own || from_group || from_menu
    }));
    let parts = join_menu(context, disabled);
    let setup = ItemSetup {
        role: MENU_ITEM_RADIO,
        checked: Some(is_checked),
        close_on_click,
        on_click: onclick,
        action: Some(choose),
        link: false,
        href: None,
    };
    use_context_provider(|| CheckState {
        checked: is_checked,
        disabled,
        highlighted: parts.highlighted,
    });
    draw_item(context, parts, setup, class, attributes, children)
}

/// The mark of a checked `MenuCheckboxItem`, as Base UI's
/// `Menu.CheckboxItemIndicator`: it plays its entry and exit as the item
/// is checked and unchecked.
#[component]
pub fn MenuCheckboxItemIndicator(
    /// The indicator's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the indicator stays in the page while unchecked.
    #[props(default)]
    keep_mounted: bool,
    children: Element,
) -> Element {
    draw_indicator(class, keep_mounted, children)
}

/// The mark of the chosen `MenuRadioItem`, as Base UI's
/// `Menu.RadioItemIndicator`.
#[component]
pub fn MenuRadioItemIndicator(
    /// The indicator's classes.
    #[props(into)]
    class: Option<String>,
    /// Whether the indicator stays in the page while unchosen.
    #[props(default)]
    keep_mounted: bool,
    children: Element,
) -> Element {
    draw_indicator(class, keep_mounted, children)
}

fn draw_indicator(class: Option<String>, keep_mounted: bool, children: Element) -> Element {
    let check = try_use_context::<CheckState>();
    let check = check.expect("an item indicator is drawn inside a checkbox or radio item");
    let is_checked = (check.checked)();
    let transition = use_transition_status(is_checked);
    let is_mounted = transition.is_mounted();
    let shows = keep_mounted || is_mounted;
    if !shows {
        return rsx! {};
    }
    let is_disabled = (check.disabled)();
    let is_highlighted = (check.highlighted)();
    rsx! {
        span {
            "aria-hidden": TRUE,
            "data-checked": presence(is_checked),
            "data-unchecked": presence(!is_checked),
            "data-disabled": presence(is_disabled),
            "data-highlighted": presence(is_highlighted),
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            "data-ndekoui-transition": transition.mark(),
            onmounted: move |_| transition.on_mounted(),
            class,
            {children}
        }
    }
}

/// Items that belong together, as Base UI's `Menu.Group`. Other
/// attributes reach its `<div>`.
#[component]
pub fn MenuGroup(
    /// The group's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let label = use_signal(|| None);
    use_context_provider(|| GroupLabelSlot(label));
    rsx! {
        div {
            role: GROUP,
            "aria-labelledby": label(),
            class,
            ..attributes,
            {children}
        }
    }
}

/// The label of a `MenuGroup` or a `MenuRadioGroup`, as Base UI's
/// `Menu.GroupLabel`. Other attributes reach its `<div>`.
#[component]
pub fn MenuGroupLabel(
    /// The label's classes.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let slot = try_use_context::<GroupLabelSlot>();
    let slot = slot.expect("MenuGroupLabel is drawn inside MenuGroup or MenuRadioGroup");
    let id = use_id();
    let own_id = id.clone();
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let mut label = slot.0;
        label.set(Some(own_id.clone()));
    });
    let dropped_id = id.clone();
    use_drop(move || {
        let mut label = slot.0;
        let written = label.try_write();
        let Ok(mut current) = written else {
            return;
        };
        let is_mine = current.as_deref() == Some(dropped_id.as_str());
        if is_mine {
            *current = None;
        }
    });
    rsx! {
        div {
            id,
            "aria-hidden": TRUE,
            class,
            ..attributes,
            {children}
        }
    }
}
