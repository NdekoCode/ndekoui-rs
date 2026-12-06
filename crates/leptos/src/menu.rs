//! Base UI 1.9.0's Menu for Leptos: a root that holds the open state, a
//! trigger, a portal, a positioner, a popup and the popup's items, drawn
//! with Base UI's attributes.
//!
//! ```ignore
//! view! {
//!     <MenuRoot>
//!         <MenuTrigger>"Actions"</MenuTrigger>
//!         <MenuPortal>
//!             <MenuPositioner side_offset=6.0>
//!                 <MenuPopup>
//!                     <MenuItem>"Rename"</MenuItem>
//!                 </MenuPopup>
//!             </MenuPositioner>
//!         </MenuPortal>
//!     </MenuRoot>
//! }
//! ```
//!
//! A press on the trigger opens the menu. The arrow keys, Home, End
//! and typed characters move the highlight, which the focus follows. A
//! modal menu locks the page's scroll and lays a transparent layer over the
//! page, the trigger left uncovered, so a press outside closes it.

use leptos::context::Provider;
use leptos::ev::FocusEvent;
use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use ndekoui_core::list_navigation::{ListClose, ListOptions, ListOrientation};
use ndekoui_core::menu::{
    HoverReaction, ItemHover, MenuChange, MenuLevel, MenuOpenState, OpenNotice, TreeNode,
    open_change, react_to_item_hover, react_to_notice,
};
use ndekoui_core::popup::{InteractionType, OpenChangeReason};
use ndekoui_core::typeahead::MENU_RESET_MS;
use web_sys::{Element, Event};

use crate::dialog::closing_interaction;
use crate::dismiss::{DismissOptions, use_dismiss};
use crate::id::use_id;
use crate::list_navigation::{ListNavigation, ListNavigationOptions, use_list_navigation};
use crate::motion::{TransitionPresence, use_transition_status};
use crate::trigger_focus_guards::{
    TriggerFocusGuards, TriggerFocusGuardsOptions, use_trigger_focus_guards,
};
use crate::typeahead::{ItemReach, TypeaheadKeys, TypeaheadOptions, use_typeahead};

mod item;
mod popup;
mod submenu;
mod trigger;

pub use item::{
    MenuCheckboxItem, MenuCheckboxItemIndicator, MenuGroup, MenuGroupLabel, MenuItem, MenuLinkItem,
    MenuRadioGroup, MenuRadioItem, MenuRadioItemIndicator,
};
pub use popup::{MenuPopup, MenuPortal, MenuPositioner};
pub(crate) use popup::{NO_TRANSITION_STYLE, fills_viewport, positioner_style};
pub use submenu::{MenuSubmenuRoot, MenuSubmenuTrigger};
pub use trigger::{MenuTrigger, TooltipMenuTrigger};
pub(crate) use trigger::{
    VIRTUAL, is_inside, is_mouse_like, is_mouse_within_bounds, is_press, is_press_or_key,
    virtual_or,
};

const DETAIL: &str = "detail";

/// An element a part loads into the menu's state.
type ElementSignal = RwSignal<Option<Element>, LocalStorage>;

/// An item of the menu, once the page has its element.
#[derive(Clone)]
struct ItemEntry {
    number: u64,
    element: Element,
}

/// One menu's state, which its parts read and change.
#[derive(Clone, Copy)]
struct Menu {
    /// Whether the menu is open.
    open: Signal<bool>,
    /// The open state the menu keeps when the caller does not control it.
    own_open: RwSignal<bool>,
    on_open_change: Option<Callback<bool>>,
    /// Why the menu last opened or closed, and how the change plays.
    state: RwSignal<MenuOpenState>,
    level: MenuLevel,
    modal: bool,
    disabled: Signal<bool>,
    transition: TransitionPresence,
    /// What opened the menu, Base UI's `openMethod`.
    open_method: RwSignal<Option<InteractionType>>,
    /// What closed the menu: the focus goes back to the trigger with its
    /// ring after a close from the keyboard.
    closed_with: RwSignal<Option<InteractionType>>,
    /// The type of the event that opened the menu, Floating UI's
    /// `openEvent`, which a press on the trigger reads.
    open_event: StoredValue<Option<String>>,
    trigger: ElementSignal,
    positioner: ElementSignal,
    popup: ElementSignal,
    /// The guard at the start of the popup, which the Tab key enters the
    /// popup through from the trigger.
    content_guard: NodeRef<Span>,
    items: RwSignal<Vec<ItemEntry>, LocalStorage>,
    /// The items' elements, in page order.
    item_elements: Signal<Vec<Element>, LocalStorage>,
    /// The highlighted item, by its place among the items.
    active: RwSignal<Option<usize>>,
    /// Whether the user is typing, so Space types rather than presses.
    typing: StoredValue<bool>,
    /// Whether the pointer moved over the trigger or the popup since the
    /// menu opened.
    allow_mouse_enter: RwSignal<bool>,
    /// Whether the pointer leaving the popup may close it, until the
    /// pointer moves inside a submenu.
    hover_enabled: RwSignal<bool>,
    popup_id: StoredValue<String>,
    tree: MenuTree,
    node: TreeNode,
}

/// A change of the open state, with what caused it.
struct OpenRequest {
    open: bool,
    reason: Option<OpenChangeReason>,
    event: Option<Event>,
    /// The trigger the change comes from.
    trigger: Option<Element>,
}

impl OpenRequest {
    /// A close for `reason`, from `event`.
    fn close(reason: OpenChangeReason, event: Option<Event>) -> Self {
        Self {
            open: false,
            reason: Some(reason),
            event,
            trigger: None,
        }
    }
}

impl Menu {
    /// Opens or closes the menu, as Base UI's `MenuRoot` sets its state:
    /// a close of a closed menu and the same change again from its trigger
    /// change nothing.
    fn set_open(self, request: OpenRequest) {
        let Some(current_open) = self.open.try_get_untracked() else {
            return;
        };
        let current_state = self.state.get_untracked();
        let current = MenuOpenState {
            open: current_open,
            ..current_state
        };
        let active_trigger = self.active_trigger();
        let from_active_trigger = is_same(request.trigger.as_ref(), active_trigger.as_ref());
        let click_count = request.event.as_ref().and_then(click_count_of);
        let change = MenuChange {
            open: request.open,
            reason: request.reason,
            click_count,
            from_active_trigger,
        };
        let Some(next) = open_change(current, change) else {
            return;
        };
        if let Some(on_open_change) = self.on_open_change {
            on_open_change.run(request.open);
        }
        let opening_event = request.event.as_ref().map(Event::type_);
        let open_event = opening_event.filter(|_| request.open);
        self.open_event.set_value(open_event);
        let is_closing = !request.open;
        if is_closing {
            let closed_with = closing_interaction(request.event.as_ref());
            self.closed_with.set(closed_with);
        }
        self.state.set(next);
        self.own_open.set(request.open);
    }

    /// The trigger that opened the menu, while the menu is in the page, as
    /// Base UI's `activeTriggerElement`.
    fn active_trigger(self) -> Option<Element> {
        let transition = self.transition;
        let is_mounted = untrack(move || transition.is_mounted());
        if !is_mounted {
            return None;
        }
        self.trigger.get_untracked()
    }

    /// Adds an item, or takes its new element, and keeps the page order.
    fn join_item(self, number: u64, element: Element) {
        let entry = ItemEntry { number, element };
        self.items.update(|entries| {
            entries.retain(|held| held.number != number);
            entries.push(entry);
            entries.sort_by(|first, second| page_order(&first.element, &second.element));
        });
    }

    fn leave_item(self, number: u64) {
        self.items.try_update(|entries| {
            entries.retain(|held| held.number != number);
        });
    }

    /// The place of an item among the items.
    fn index_of(self, number: u64) -> Option<usize> {
        self.items
            .with(|entries| entries.iter().position(|entry| entry.number == number))
    }

    /// Highlights the item at `index`, unless it is highlighted already.
    fn highlight(self, index: Option<usize>) {
        let current = self.active.get_untracked();
        if current == index {
            return;
        }
        self.active.set(index);
    }

    /// Takes the type of the event that opened the menu, for a press that
    /// asks whether a press opened it.
    fn opening_event(self) -> Option<String> {
        let event = self.open_event.try_get_value();
        event.flatten()
    }
}

/// The menus a root and its submenus form, which close together, as Base
/// UI's floating tree.
#[derive(Clone, Copy)]
struct MenuTree {
    menus: StoredValue<Vec<Menu>>,
    /// The number the next menu of the tree takes.
    next_node: StoredValue<u32>,
    /// Whether a mouse button released over an item presses it: a press
    /// held on the root's trigger, then dragged to the item.
    allow_mouse_up: StoredValue<bool>,
    /// The id the popups of the tree carry in `data-rootownerid`.
    root_id: StoredValue<String>,
}

impl MenuTree {
    fn new() -> Self {
        let root_id = use_id();
        Self {
            menus: StoredValue::new(Vec::new()),
            next_node: StoredValue::new(0),
            allow_mouse_up: StoredValue::new(false),
            root_id: StoredValue::new(root_id),
        }
    }

    /// Numbers a new menu of the tree, opened from the menu `parent`.
    fn place(self, parent: Option<u32>) -> TreeNode {
        let id = self.next_node.get_value();
        self.next_node.set_value(id + 1);
        TreeNode { id, parent }
    }

    fn join(self, menu: Menu) {
        self.menus.update_value(|menus| menus.push(menu));
    }

    fn leave(self, node: u32) {
        let _ = self.menus.try_update_value(|menus| {
            menus.retain(|menu| menu.node.id != node);
        });
    }

    /// Closes every menu of the tree, as an item press or a release away
    /// from the trigger closes them.
    fn close(self, reason: OpenChangeReason, event: Option<Event>) {
        let menus = self.menus.try_get_value().unwrap_or_default();
        for menu in menus {
            let request = OpenRequest::close(reason, event.clone());
            menu.set_open(request);
        }
    }

    /// Tells every menu of the tree that `notice.node` opened or closed, as
    /// Base UI's `menuopenchange` event: a submenu that opens closes its
    /// open siblings and keeps its parent open under the pointer, a menu
    /// that closes closes its submenus.
    fn notify(self, notice: OpenNotice) {
        let menus = self.menus.try_get_value().unwrap_or_default();
        for menu in menus {
            let reaction = react_to_notice(menu.node, notice);
            if reaction.stops_hover_close {
                menu.hover_enabled.set(false);
            }
            let Some(reason) = reaction.closes else {
                continue;
            };
            let request = OpenRequest::close(reason, None);
            menu.set_open(request);
        }
    }

    /// The pointer moved over `item` of the menu numbered `menu_id`: the
    /// open submenus of that menu opened from another item close, as Base
    /// UI's `itemhover` event.
    fn item_hover(self, menu_id: u32, item: &Element) {
        let menus = self.menus.try_get_value().unwrap_or_default();
        for menu in menus {
            let is_open = menu.open.get_untracked();
            let trigger = menu.trigger.get_untracked();
            let is_trigger = is_same(trigger.as_ref(), Some(item));
            let hover = ItemHover {
                menu: menu_id,
                is_other_item: !is_trigger,
            };
            let reaction = react_to_item_hover(menu.node, is_open, hover, 0, false);
            let closes = reaction == HoverReaction::Close;
            if closes {
                let request = OpenRequest::close(OpenChangeReason::SiblingOpen, None);
                menu.set_open(request);
            }
        }
    }

    /// Whether a submenu opened from the menu numbered `node_id` is open.
    fn has_open_child(self, node_id: u32) -> bool {
        let menus = self.menus.try_get_value().unwrap_or_default();
        menus.iter().any(|menu| {
            let is_child = menu.node.parent == Some(node_id);
            is_child && menu.open.get()
        })
    }

    /// Whether `element` is inside a popup or a trigger of the tree, which
    /// keeps the focus inside the tree.
    fn holds(self, element: &Element) -> bool {
        let menus = self.menus.try_get_value().unwrap_or_default();
        menus.iter().any(|menu| {
            let positioner = menu.positioner.get_untracked();
            let trigger = menu.trigger.get_untracked();
            let in_positioner = holds(positioner.as_ref(), element);
            let in_trigger = holds(trigger.as_ref(), element);
            in_positioner || in_trigger
        })
    }

    /// Whether `element` is inside the popup of a submenu opened, directly
    /// or not, from the menu numbered `node_id`: a press there is no press
    /// outside that menu.
    fn holds_below(self, node_id: u32, element: &Element) -> bool {
        let menus = self.menus.try_get_value().unwrap_or_default();
        menus.iter().any(|menu| {
            let is_below = is_descendant(&menus, menu.node, node_id);
            let positioner = menu.positioner.get_untracked();
            let in_positioner = holds(positioner.as_ref(), element);
            is_below && in_positioner
        })
    }
}

/// Whether the menu `node` was opened, directly or not, from the menu
/// numbered `ancestor`.
fn is_descendant(menus: &[Menu], node: TreeNode, ancestor: u32) -> bool {
    let mut parent = node.parent;
    while let Some(id) = parent {
        if id == ancestor {
            return true;
        }
        let found = menus.iter().find(|menu| menu.node.id == id);
        parent = found.and_then(|menu| menu.node.parent);
    }
    false
}

/// What the parts of one menu share: its state, and the navigation and
/// typeahead that follow its items.
#[derive(Clone, Copy)]
struct MenuContext {
    menu: Menu,
    navigation: ListNavigation,
    typeahead: TypeaheadKeys,
    /// The guards around the trigger while the menu is open.
    guards: TriggerFocusGuards,
}

/// The menu of the part, which must be drawn inside a root.
fn use_menu() -> MenuContext {
    let context = use_context::<MenuContext>();
    context.expect("a menu part is drawn inside MenuRoot")
}

/// What a root reads once, as it starts.
struct MenuSettings {
    open: MaybeProp<bool>,
    default_open: bool,
    on_open_change: Option<Callback<bool>>,
    modal: bool,
    disabled: Signal<bool>,
    loop_focus: bool,
    highlight_item_on_hover: bool,
    level: MenuLevel,
}

/// Groups the parts of a menu, as Base UI's `Menu.Root`. It draws no
/// element.
#[component]
pub fn MenuRoot(
    /// Whether the menu is open, for a menu the caller controls.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    /// Whether the menu starts open, for a menu it controls itself.
    #[prop(optional)]
    default_open: bool,
    /// Runs when the menu opens or closes.
    #[prop(into, optional)]
    on_open_change: Option<Callback<bool>>,
    /// Whether the open menu locks the page's scroll and catches the
    /// presses outside it.
    #[prop(optional, default = true)]
    modal: bool,
    /// Whether the menu ignores the user.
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
    let settings = MenuSettings {
        open,
        default_open,
        on_open_change,
        modal,
        disabled,
        loop_focus,
        highlight_item_on_hover,
        level: MenuLevel::Root,
    };
    let tree = MenuTree::new();
    let context = start_menu(settings, tree, None);
    view! { <Provider value=context>{children()}</Provider> }
}

/// Starts one menu of `tree`, opened from the menu `parent`.
fn start_menu(settings: MenuSettings, tree: MenuTree, parent: Option<u32>) -> MenuContext {
    let own_open = RwSignal::new(settings.default_open);
    let controlled = settings.open;
    let open = Signal::derive(move || {
        let given = controlled.get();
        given.unwrap_or_else(|| own_open.get())
    });
    let transition = use_transition_status(open);
    let items: RwSignal<Vec<ItemEntry>, LocalStorage> = RwSignal::new_local(Vec::new());
    let item_elements = Signal::derive_local(move || {
        items.with(|entries| {
            let elements = entries.iter().map(|entry| entry.element.clone());
            elements.collect()
        })
    });
    let popup_id = use_id();
    let node = tree.place(parent);
    let menu = Menu {
        open,
        own_open,
        on_open_change: settings.on_open_change,
        state: RwSignal::new(MenuOpenState::default()),
        level: settings.level,
        modal: settings.modal,
        disabled: settings.disabled,
        transition,
        open_method: RwSignal::new(None),
        closed_with: RwSignal::new(None),
        open_event: StoredValue::new(None),
        trigger: RwSignal::new_local(None),
        positioner: RwSignal::new_local(None),
        popup: RwSignal::new_local(None),
        content_guard: NodeRef::new(),
        items,
        item_elements,
        active: RwSignal::new(None),
        typing: StoredValue::new(false),
        allow_mouse_enter: RwSignal::new(false),
        hover_enabled: RwSignal::new(true),
        popup_id: StoredValue::new(popup_id),
        tree,
        node,
    };
    tree.join(menu);
    on_cleanup(move || tree.leave(node.id));
    let navigation = use_list_navigation(navigation_options(menu, &settings));
    let typeahead = use_typeahead(typeahead_options(menu));
    let guards = use_trigger_focus_guards(guard_options(menu));
    follow_menu(menu);
    MenuContext {
        menu,
        navigation,
        typeahead,
        guards,
    }
}

/// The axis of the menu a submenu opens from: Base UI reads it from the
/// parent menu's list navigation, which lies vertically. A submenu's arrow
/// across it, `ArrowRight`, opens the submenu on its first item.
const PARENT_MENU_ORIENTATION: ListOrientation = ListOrientation::Vertical;

/// The list navigation of a menu's items, as Base UI's `MenuRoot` sets
/// up `useListNavigation`.
fn navigation_options(menu: Menu, settings: &MenuSettings) -> ListNavigationOptions {
    let list = ListOptions {
        loops: settings.loop_focus,
        nested: settings.level == MenuLevel::Submenu,
        parent_orientation: PARENT_MENU_ORIENTATION,
        ..ListOptions::default()
    };
    let on_navigate = Callback::new(move |(index, _event): (Option<usize>, Option<Event>)| {
        menu.highlight(index);
    });
    let on_open = Callback::new(move |event: Event| {
        let trigger = menu.trigger.get_untracked();
        menu.set_open(OpenRequest {
            open: true,
            reason: Some(OpenChangeReason::ListNavigation),
            event: Some(event),
            trigger,
        });
    });
    let on_close = Callback::new(move |(close, event): (ListClose, Event)| {
        let reason = list_close_reason(close);
        let request = OpenRequest::close(reason, Some(event));
        menu.set_open(request);
    });
    ListNavigationOptions {
        open: menu.open,
        popup: menu.popup.into(),
        trigger: menu.trigger.into(),
        items: menu.item_elements,
        active: menu.active.into(),
        selected: Signal::stored(None),
        settings: Signal::stored(list),
        highlights_on_hover: Signal::stored(settings.highlight_item_on_hover),
        resets_on_pointer_leave: Signal::stored(true),
        disabled: settings.disabled,
        on_navigate,
        on_open,
        on_close,
        return_focus: menu.trigger.into(),
    }
}

fn list_close_reason(close: ListClose) -> OpenChangeReason {
    match close {
        ListClose::Navigation => OpenChangeReason::ListNavigation,
        ListClose::FocusOut => OpenChangeReason::FocusOut,
    }
}

/// The typeahead of a menu's items, as Base UI's `MenuRoot` sets up
/// `useTypeahead`.
fn typeahead_options(menu: Menu) -> TypeaheadOptions {
    let on_match = Callback::new(move |(index, _event): (usize, Event)| {
        let is_open = menu.open.get_untracked();
        if !is_open {
            return;
        }
        menu.highlight(Some(index));
    });
    let on_typing = Callback::new(move |typing: bool| {
        menu.typing.set_value(typing);
    });
    TypeaheadOptions {
        open: menu.open,
        items: menu.item_elements,
        active: menu.active.into(),
        selected: Signal::stored(None),
        reset_ms: MENU_RESET_MS,
        disabled: menu.disabled,
        trigger: menu.trigger.into(),
        popup: menu.positioner.into(),
        on_match,
        on_typing: Some(on_typing),
        reach: ItemReach::Shown,
    }
}

/// The guards around a menu's trigger, as Base UI's `MenuTrigger` sets up
/// `useTriggerFocusGuards`.
fn guard_options(menu: Menu) -> TriggerFocusGuardsOptions {
    let content_guard = menu.content_guard;
    let content_guard = Signal::derive_local(move || {
        let span = content_guard.get()?;
        Some(span.into())
    });
    let on_close = Callback::new(move |event: FocusEvent| {
        let event: Event = event.into();
        let request = OpenRequest::close(OpenChangeReason::FocusOut, Some(event));
        menu.set_open(request);
    });
    TriggerFocusGuardsOptions {
        trigger: menu.trigger.into(),
        positioner: menu.positioner.into(),
        content_guard,
        on_close,
    }
}

/// The dismissal and the state a menu keeps as it opens and closes.
fn follow_menu(menu: Menu) {
    let listens = Signal::derive(move || {
        let is_open = menu.open.get();
        let is_disabled = menu.disabled.get();
        is_open && !is_disabled
    });
    let is_trigger = Callback::new(move |element: Element| {
        let trigger = menu.trigger.get_untracked();
        holds(trigger.as_ref(), &element)
    });
    let on_dismiss = Callback::new(move |(reason, event): (OpenChangeReason, Event)| {
        let request = OpenRequest::close(reason, Some(event));
        menu.set_open(request);
    });
    let tree = menu.tree;
    let node_id = menu.node.id;
    let escape_key = Signal::derive(move || !tree.has_open_child(node_id));
    let is_inside_tree = Callback::new(move |element: Element| tree.holds_below(node_id, &element));
    use_dismiss(DismissOptions {
        open: listens,
        popup: menu.positioner.into(),
        escape_key,
        is_trigger: Some(is_trigger),
        is_inside_tree: Some(is_inside_tree),
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    // The tree hears each change, as Base UI's positioner emits
    // `menuopenchange`.
    Effect::new(move |_| {
        let is_open = menu.open.get();
        let state = menu.state.get_untracked();
        let notice = OpenNotice {
            open: is_open,
            node: menu.node,
            reason: state.reason,
        };
        tree.notify(notice);
    });
    // A closed menu forgets what opened it, and lets the pointer close it
    // again.
    Effect::new(move |_| {
        let is_open = menu.open.get();
        if is_open {
            return;
        }
        menu.open_method.set(None);
        let hover_off = !menu.hover_enabled.get_untracked();
        if hover_off {
            menu.hover_enabled.set(true);
        }
    });
    // A menu out of the page waits for the pointer to move again.
    Effect::new(move |_| {
        let is_mounted = menu.transition.is_mounted();
        if is_mounted {
            return;
        }
        menu.allow_mouse_enter.set(false);
    });
}

/// The `detail` of an event that has one, as a click counts its presses.
fn click_count_of(event: &Event) -> Option<i32> {
    let key = JsValue::from_str(DETAIL);
    let found = js_sys::Reflect::get(event, &key).ok()?;
    let count = found.as_f64()?;
    Some(count as i32)
}

/// Whether `element` is `container` or inside it.
pub(crate) fn holds(container: Option<&Element>, element: &Element) -> bool {
    let Some(container) = container else {
        return false;
    };
    container.contains(Some(element.as_ref()))
}

pub(crate) fn is_same(first: Option<&Element>, second: Option<&Element>) -> bool {
    let (Some(first), Some(second)) = (first, second) else {
        return false;
    };
    let first: &web_sys::Node = first.as_ref();
    first.is_same_node(Some(second.as_ref()))
}

/// Whether `first` comes before `second` in the page.
pub(crate) fn page_order(first: &Element, second: &Element) -> std::cmp::Ordering {
    crate::composite::page_order(first.as_ref(), second.as_ref())
}
