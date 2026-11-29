//! The items of a menu, as Base UI's `Menu.Item`, `Menu.CheckboxItem`,
//! `Menu.RadioGroup`, `Menu.RadioItem`, their indicators, `Menu.Group` and
//! `Menu.GroupLabel`.

use std::sync::atomic::{AtomicU64, Ordering};

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::tachys::html::attribute::custom::custom_attribute;
use leptos::tachys::html::event::on;
use ndekoui_core::button::{
    ButtonElement, ButtonState, CompositeButtonState, KeyEvent, KeyResponse, PressEvent,
    composite_button_attributes, composite_key_down, press,
};
use ndekoui_core::menu::item_tab_index;
use ndekoui_core::popup::OpenChangeReason;
use web_sys::{Element, HtmlElement};

use super::{MenuContext, use_menu};
use crate::button::{KeyReading, bool_text, handle_key, handle_press, presence};
use crate::click::{Modifiers, click_as_mouse};
use crate::id::use_id;
use crate::motion::use_transition_status;
use crate::typeahead::give_label;

const MENU_ITEM: &str = "menuitem";
const MENU_ITEM_CHECKBOX: &str = "menuitemcheckbox";
const MENU_ITEM_RADIO: &str = "menuitemradio";
const GROUP: &str = "group";
const TRUE: &str = "true";
const SPACE: &str = " ";

/// The number of the next item.
static NEXT_ITEM: AtomicU64 = AtomicU64::new(0);

/// What sets one kind of item apart.
struct ItemSetup {
    role: &'static str,
    /// Whether a checkable item is checked.
    checked: Option<Signal<bool>>,
    /// Whether a press closes the menu.
    close_on_click: bool,
    /// The caller's handler of a press.
    on_click: Option<Callback<ev::MouseEvent>>,
    /// What the item does as it is pressed, after the caller's handler and
    /// before the menu closes: a checkbox flips, a radio takes its value.
    action: Option<Callback<ev::MouseEvent>>,
    /// Where a link item leads.
    href: Option<String>,
}

/// The element an item draws: a `<div>`, or a link's `<a>`.
#[derive(Clone, Copy)]
pub(super) enum ItemNode {
    Div(NodeRef<html::Div>),
    Link(NodeRef<html::A>),
}

impl ItemNode {
    /// The element once in the page, read reactively.
    fn get(self) -> Option<Element> {
        match self {
            Self::Div(node) => {
                let loaded = node.get()?;
                Some(loaded.into())
            }
            Self::Link(node) => {
                let loaded = node.get()?;
                Some(loaded.into())
            }
        }
    }

    /// The element once in the page.
    fn get_untracked(self) -> Option<HtmlElement> {
        match self {
            Self::Div(node) => element_of(node),
            Self::Link(node) => {
                let loaded = node.get_untracked()?;
                Some(loaded.into())
            }
        }
    }

    /// How the element takes Enter: the browser follows a link.
    fn button_element(self) -> ButtonElement {
        match self {
            Self::Div(_) => ButtonElement::Other,
            Self::Link(_) => ButtonElement::Link,
        }
    }
}

/// One item as the page shows it: the element and the state its
/// attributes and indicators read.
#[derive(Clone, Copy)]
pub(super) struct ItemParts {
    pub(super) node: ItemNode,
    pub(super) highlighted: Memo<bool>,
    pub(super) disabled: Signal<bool>,
}

/// Joins the item to its menu's list once the page has its element, and
/// tells whether the menu highlights it.
pub(super) fn join_menu(context: MenuContext, disabled: Signal<bool>) -> ItemParts {
    let node = NodeRef::<html::Div>::new();
    join_menu_at(context, disabled, ItemNode::Div(node))
}

/// Joins the item drawn at `node` to its menu's list, as `join_menu`.
pub(super) fn join_menu_at(
    context: MenuContext,
    disabled: Signal<bool>,
    node: ItemNode,
) -> ItemParts {
    let menu = context.menu;
    let number = NEXT_ITEM.fetch_add(1, Ordering::Relaxed);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let loaded = node.get();
        let Some(element) = loaded else {
            return;
        };
        menu.join_item(number, element);
    });
    on_cleanup(move || menu.leave_item(number));
    let highlighted = Memo::new(move |_| {
        let index = menu.index_of(number);
        let active = menu.active.get();
        index.is_some() && index == active
    });
    ItemParts {
        node,
        highlighted,
        disabled,
    }
}

/// Gives the item's element the `label` typing matches, once in the page.
pub(super) fn label_item(node: ItemNode, label: Option<String>) {
    let Some(label) = label else {
        return;
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let loaded = node.get();
        let Some(element) = loaded else {
            return;
        };
        give_label(&element, &label);
    });
}

/// The item's own element, once in the page.
pub(super) fn element_of(node: NodeRef<html::Div>) -> Option<HtmlElement> {
    let loaded = node.get_untracked()?;
    Some(loaded.into())
}

/// Draws an item: a `<div>` with Base UI's attributes and handlers, which
/// a click, Enter or Space presses.
fn draw_item(
    context: MenuContext,
    parts: ItemParts,
    setup: ItemSetup,
    class: MaybeProp<String>,
    children: Children,
) -> AnyView {
    let menu = context.menu;
    let navigation = context.navigation;
    let id = use_id();
    let node = parts.node;
    let highlighted = parts.highlighted;
    let disabled = parts.disabled;
    let state = move || ButtonState {
        disabled: disabled.get_untracked(),
        focusable_when_disabled: true,
    };
    let tab_index = move || {
        let is_open = menu.open.get();
        let is_highlighted = highlighted.get();
        item_tab_index(is_open, is_highlighted, false)
    };
    let aria_disabled = move || {
        let is_disabled = disabled.get();
        let composite = CompositeButtonState {
            disabled: is_disabled,
            focusable_when_disabled: Some(true),
        };
        let attributes = composite_button_attributes(ButtonElement::Other, composite);
        attributes.aria_disabled.map(bool_text)
    };
    let data_disabled = move || {
        let is_disabled = disabled.get();
        presence(is_disabled)
    };
    let data_highlighted = move || {
        let is_highlighted = highlighted.get();
        presence(is_highlighted)
    };
    let checked = setup.checked;
    let aria_checked = move || {
        let is_checked = checked?.get();
        Some(bool_text(is_checked))
    };
    let data_checked = move || {
        let is_checked = checked?.get();
        presence(is_checked)
    };
    let data_unchecked = move || {
        let is_checked = checked?.get();
        presence(!is_checked)
    };
    let close_on_click = setup.close_on_click;
    let on_click = setup.on_click;
    let action = setup.action;
    let click = move |event: ev::MouseEvent| {
        let response = press(state(), PressEvent::Click);
        let item_click = Callback::new(move |event: ev::MouseEvent| {
            run_press(context, node, on_click, action, &event);
            if close_on_click {
                let event: &web_sys::Event = event.as_ref();
                menu.tree
                    .close(OpenChangeReason::ItemPress, Some(event.clone()));
            }
        });
        handle_press(response, event, Some(item_click));
    };
    let pointer_down = move |event: ev::PointerEvent| {
        let response = press(state(), PressEvent::PointerDown);
        handle_press(response, event, None);
    };
    let typing = menu.typing;
    let key_down = move |event: ev::KeyboardEvent| {
        let page_element = node.get_untracked();
        let reading = KeyReading {
            element: node.button_element(),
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
        let Some(element) = node.get_untracked() else {
            return;
        };
        navigation.item_focus(element.as_ref(), event.as_ref());
    };
    let mouse_move = move |event: ev::MouseEvent| {
        let Some(element) = node.get_untracked() else {
            return;
        };
        navigation.item_mouse_move(element.as_ref(), &event);
        menu.tree.item_hover(menu.node.id, element.as_ref());
    };
    let pointer_leave = move |event: ev::PointerEvent| {
        navigation.item_pointer_leave(&event);
    };
    let role = setup.role;
    let mouse_up = move |event: ev::MouseEvent| {
        let is_regular = role == MENU_ITEM;
        let allows_release = menu.tree.allow_mouse_up.get_value();
        let presses = is_regular && allows_release;
        if !presses {
            return;
        }
        let Some(element) = node.get_untracked() else {
            return;
        };
        let modifiers = Modifiers::of_mouse(&event);
        click_as_mouse(element.as_ref(), modifiers);
    };
    let states = (
        custom_attribute("aria-checked", aria_checked),
        custom_attribute("aria-disabled", aria_disabled),
        custom_attribute("data-checked", data_checked),
        custom_attribute("data-unchecked", data_unchecked),
        custom_attribute("data-disabled", data_disabled),
        custom_attribute("data-highlighted", data_highlighted),
    );
    let events = (
        on(ev::click, click),
        on(ev::pointerdown, pointer_down),
        on(ev::keydown, key_down),
        on(ev::focus, focus),
        on(ev::mousemove, mouse_move),
        on(ev::pointerleave, pointer_leave),
        on(ev::mouseup, mouse_up),
    );
    let href = setup.href;
    match node {
        ItemNode::Div(node) => view! {
            <div
                node_ref=node
                id=id
                role=role
                tabindex=tab_index
                class=move || class.get()
                {..states}
                {..events}
            >
                {children()}
            </div>
        }
        .into_any(),
        ItemNode::Link(node) => view! {
            <a
                node_ref=node
                href=href
                id=id
                role=role
                tabindex=tab_index
                class=move || class.get()
                {..states}
                {..events}
            >
                {children()}
            </a>
        }
        .into_any(),
    }
}

/// The handlers of a press, in Base UI's order: the caller's, the item's
/// own action, then the list's, which focuses the item for Safari.
fn run_press(
    context: MenuContext,
    node: ItemNode,
    on_click: Option<Callback<ev::MouseEvent>>,
    action: Option<Callback<ev::MouseEvent>>,
    event: &ev::MouseEvent,
) {
    if let Some(on_click) = on_click {
        on_click.run(event.clone());
    }
    if let Some(action) = action {
        action.run(event.clone());
    }
    let Some(element) = node.get_untracked() else {
        return;
    };
    context.navigation.item_click(element.as_ref());
}

/// A menu item's `keydown`: Enter and Space press it, unless Space is
/// typed to find an item.
pub(super) fn item_key_down(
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

/// Whether the item or its whole menu is disabled.
fn disabled_with_menu(context: MenuContext, own: Signal<bool>) -> Signal<bool> {
    let menu = context.menu;
    Signal::derive(move || {
        let is_disabled = own.get();
        let menu_disabled = menu.disabled.get();
        is_disabled || menu_disabled
    })
}

/// One action of the menu, as Base UI's `Menu.Item`: a click, Enter or
/// Space runs it, then the menu closes. Attributes given to it land on its
/// `<div>`.
#[component]
pub fn MenuItem(
    /// The item's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the item ignores presses. It can still be highlighted.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Whether a press closes the menu.
    #[prop(optional, default = true)]
    close_on_click: bool,
    /// Runs when the item is pressed.
    #[prop(into, optional)]
    on_click: Option<Callback<ev::MouseEvent>>,
    /// The text typing matches, instead of the item's own text.
    #[prop(into, optional)]
    label: Option<String>,
    children: Children,
) -> impl IntoView {
    let context = use_menu();
    let disabled = disabled_with_menu(context, disabled);
    let parts = join_menu(context, disabled);
    label_item(parts.node, label);
    let setup = ItemSetup {
        role: MENU_ITEM,
        checked: None,
        close_on_click,
        on_click,
        action: None,
        href: None,
    };
    draw_item(context, parts, setup, class, children)
}

/// A link of the menu, as Base UI's `Menu.LinkItem`: an `<a>` the
/// browser follows on a click or Enter, and Space presses. The menu stays
/// open unless `close_on_click`.
#[component]
pub fn MenuLinkItem(
    /// Where the link leads.
    #[prop(into, optional)]
    href: Option<String>,
    /// The item's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether a press closes the menu.
    #[prop(optional)]
    close_on_click: bool,
    /// The text typing matches, instead of the item's own text.
    #[prop(into, optional)]
    label: Option<String>,
    children: Children,
) -> impl IntoView {
    let context = use_menu();
    let node = ItemNode::Link(NodeRef::new());
    let disabled = Signal::stored(false);
    let parts = join_menu_at(context, disabled, node);
    label_item(node, label);
    let setup = ItemSetup {
        role: MENU_ITEM,
        checked: None,
        close_on_click,
        on_click: None,
        action: None,
        href,
    };
    draw_item(context, parts, setup, class, children)
}

/// What an item's indicator reads.
#[derive(Clone, Copy)]
struct CheckState {
    checked: Signal<bool>,
    disabled: Signal<bool>,
    highlighted: Memo<bool>,
}

/// An item that turns a setting on or off, as Base UI's
/// `Menu.CheckboxItem`. A press flips it and leaves the menu open.
#[component]
pub fn MenuCheckboxItem(
    /// The item's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the item is checked, for an item the caller controls.
    #[prop(into, optional)]
    checked: MaybeProp<bool>,
    /// Whether the item starts checked, for an item it controls itself.
    #[prop(optional)]
    default_checked: bool,
    /// Runs with the new state when the item is pressed.
    #[prop(into, optional)]
    on_checked_change: Option<Callback<bool>>,
    /// Whether the item ignores presses.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Whether a press closes the menu.
    #[prop(optional)]
    close_on_click: bool,
    /// Runs when the item is pressed.
    #[prop(into, optional)]
    on_click: Option<Callback<ev::MouseEvent>>,
    children: Children,
) -> impl IntoView {
    let context = use_menu();
    let own_checked = RwSignal::new(default_checked);
    let is_checked = Signal::derive(move || {
        let given = checked.get();
        given.unwrap_or_else(|| own_checked.get())
    });
    let flip = Callback::new(move |_event: ev::MouseEvent| {
        let current = is_checked.get_untracked();
        let next = !current;
        if let Some(on_checked_change) = on_checked_change {
            on_checked_change.run(next);
        }
        own_checked.set(next);
    });
    let disabled = disabled_with_menu(context, disabled);
    let parts = join_menu(context, disabled);
    let setup = ItemSetup {
        role: MENU_ITEM_CHECKBOX,
        checked: Some(is_checked),
        close_on_click,
        on_click,
        action: Some(flip),
        href: None,
    };
    let check = CheckState {
        checked: is_checked,
        disabled,
        highlighted: parts.highlighted,
    };
    view! {
        <Provider value=check>
            {draw_item(context, parts, setup, class, children)}
        </Provider>
    }
}

/// The value a radio group holds, and how its items change it.
#[derive(Clone, Copy)]
struct RadioGroupState {
    value: Signal<Option<String>>,
    choose: Callback<String>,
    disabled: Signal<bool>,
}

/// The id of a group's label, which the group's `aria-labelledby` reads.
#[derive(Clone, Copy)]
struct GroupLabelSlot(RwSignal<Option<String>>);

/// Items of which one at most is checked, as Base UI's
/// `Menu.RadioGroup`. Attributes given to it land on its `<div>`.
#[component]
pub fn MenuRadioGroup(
    /// The group's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The checked item's value, for a group the caller controls.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// The value checked at first, for a group it controls itself.
    #[prop(into, optional)]
    default_value: Option<String>,
    /// Runs with the value of the item pressed.
    #[prop(into, optional)]
    on_value_change: Option<Callback<String>>,
    /// Whether every item of the group ignores presses.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let own_value = RwSignal::new(default_value);
    let current = Signal::derive(move || {
        let given = value.get();
        given.or_else(|| own_value.get())
    });
    let choose = Callback::new(move |chosen: String| {
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(chosen.clone());
        }
        own_value.set(Some(chosen));
    });
    let group = RadioGroupState {
        value: current,
        choose,
        disabled,
    };
    let label = GroupLabelSlot(RwSignal::new(None));
    let aria_disabled = move || {
        let is_disabled = disabled.get();
        is_disabled.then_some(TRUE)
    };
    view! {
        <Provider value=group>
            <Provider value=label>
                <div
                    role=GROUP
                    aria-labelledby=move || label.0.get()
                    aria-disabled=aria_disabled
                    class=move || class.get()
                >
                    {children()}
                </div>
            </Provider>
        </Provider>
    }
}

/// An item of a radio group, as Base UI's `Menu.RadioItem`. A press checks
/// it and leaves the menu open.
#[component]
pub fn MenuRadioItem(
    /// The value the group takes as the item is pressed.
    #[prop(into)]
    value: String,
    /// The item's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the item ignores presses.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Whether a press closes the menu.
    #[prop(optional)]
    close_on_click: bool,
    /// Runs when the item is pressed.
    #[prop(into, optional)]
    on_click: Option<Callback<ev::MouseEvent>>,
    children: Children,
) -> impl IntoView {
    let context = use_menu();
    let group = use_context::<RadioGroupState>();
    let group = group.expect("MenuRadioItem is drawn inside MenuRadioGroup");
    let own_value = StoredValue::new(value);
    let is_checked = Signal::derive(move || {
        let chosen = group.value.get();
        let mine = own_value.get_value();
        chosen.as_deref() == Some(mine.as_str())
    });
    let choose = Callback::new(move |_event: ev::MouseEvent| {
        let mine = own_value.get_value();
        group.choose.run(mine);
    });
    let own_disabled = Signal::derive(move || {
        let is_disabled = disabled.get();
        let group_disabled = group.disabled.get();
        is_disabled || group_disabled
    });
    let disabled = disabled_with_menu(context, own_disabled);
    let parts = join_menu(context, disabled);
    let setup = ItemSetup {
        role: MENU_ITEM_RADIO,
        checked: Some(is_checked),
        close_on_click,
        on_click,
        action: Some(choose),
        href: None,
    };
    let check = CheckState {
        checked: is_checked,
        disabled,
        highlighted: parts.highlighted,
    };
    view! {
        <Provider value=check>
            {draw_item(context, parts, setup, class, children)}
        </Provider>
    }
}

/// Shows whether a checkbox item is checked, as Base UI's
/// `Menu.CheckboxItemIndicator`: it enters as the item is checked and
/// leaves once its exit animations end.
#[component]
pub fn MenuCheckboxItemIndicator(
    /// The indicator's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the indicator stays in the page while unchecked.
    #[prop(optional)]
    keep_mounted: bool,
    children: ChildrenFn,
) -> impl IntoView {
    draw_indicator(class, keep_mounted, children)
}

/// Shows whether a radio item is checked, as Base UI's
/// `Menu.RadioItemIndicator`.
#[component]
pub fn MenuRadioItemIndicator(
    /// The indicator's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Whether the indicator stays in the page while unchecked.
    #[prop(optional)]
    keep_mounted: bool,
    children: ChildrenFn,
) -> impl IntoView {
    draw_indicator(class, keep_mounted, children)
}

/// The `<span aria-hidden>` of an item's indicator, in the page while its
/// item is checked and while it leaves.
fn draw_indicator(
    class: MaybeProp<String>,
    keep_mounted: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let check = use_context::<CheckState>();
    let check = check.expect("an item indicator is drawn inside a checkbox or radio item");
    let transition = use_transition_status(check.checked);
    let shows = move || {
        let is_mounted = transition.is_mounted();
        keep_mounted || is_mounted
    };
    let data_checked = move || {
        let is_checked = check.checked.get();
        presence(is_checked)
    };
    let data_unchecked = move || {
        let is_checked = check.checked.get();
        presence(!is_checked)
    };
    let data_disabled = move || {
        let is_disabled = check.disabled.get();
        presence(is_disabled)
    };
    let data_highlighted = move || {
        let is_highlighted = check.highlighted.get();
        presence(is_highlighted)
    };
    let starting = move || transition.starting_style();
    let ending = move || transition.ending_style();
    view! {
        <Show when=shows>
            <span
                node_ref=transition.node()
                aria-hidden=TRUE
                data-checked=data_checked
                data-unchecked=data_unchecked
                data-disabled=data_disabled
                data-highlighted=data_highlighted
                data-starting-style=starting
                data-ending-style=ending
                class=move || class.get()
            >
                {children()}
            </span>
        </Show>
    }
}

/// Groups related items, as Base UI's `Menu.Group`. Attributes given to it
/// land on its `<div>`.
#[component]
pub fn MenuGroup(
    /// The group's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let label = GroupLabelSlot(RwSignal::new(None));
    view! {
        <Provider value=label>
            <div
                role=GROUP
                aria-labelledby=move || label.0.get()
                class=move || class.get()
            >
                {children()}
            </div>
        </Provider>
    }
}

/// Names its group, as Base UI's `Menu.GroupLabel`: the group reads its id,
/// and screen readers skip its own text.
#[component]
pub fn MenuGroupLabel(
    /// The label's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let slot = use_context::<GroupLabelSlot>();
    let slot = slot.expect("MenuGroupLabel is drawn inside MenuGroup or MenuRadioGroup");
    let id = use_id();
    let own_id = StoredValue::new(id.clone());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let id = own_id.get_value();
        slot.0.set(Some(id));
    });
    on_cleanup(move || {
        let id = own_id.get_value();
        slot.0.try_update(|current| {
            let is_mine = current.as_deref() == Some(id.as_str());
            if is_mine {
                *current = None;
            }
        });
    });
    view! {
        <div id=id aria-hidden=TRUE class=move || class.get()>
            {children()}
        </div>
    }
}
