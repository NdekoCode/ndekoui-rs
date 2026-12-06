//! Base UI 1.9.0's Menu for Dioxus: a root that holds the open state, a
//! trigger, a portal, a positioner, a popup and the popup's items, drawn
//! with Base UI's attributes.
//!
//! ```ignore
//! rsx! {
//!     MenuRoot {
//!         MenuTrigger { "Actions" }
//!         MenuPortal {
//!             MenuPositioner { side_offset: 6.0,
//!                 MenuPopup {
//!                     MenuItem { "Rename" }
//!                 }
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! A press on the trigger opens the menu. The arrow keys, Home, End
//! and typed characters move the highlight, which the focus follows. A
//! modal menu locks the page's scroll and lays a transparent layer over the
//! page, the trigger left uncovered, so a press outside closes it.
//!
//! Scripts read the page, since Dioxus desktop and mobile run Rust outside
//! the webview: the items carry a `data-ndekoui-menu-item` mark, by which a
//! script reads their order and their text, and focuses them. The root and
//! each submenu root hold the menu's behaviour, so the focus goes back to
//! the trigger once the popup has left the page.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::list_navigation::{ListClose, ListOptions, ListOrientation};
use ndekoui_core::menu::{
    HoverReaction, ItemHover, MenuChange, MenuLevel, MenuOpenState, OpenNotice, TreeNode,
    locks_scroll, open_change, react_to_item_hover, react_to_notice,
};
use ndekoui_core::popup::{CloseEvent, InteractionType, OpenChangeReason, close_interaction};
use ndekoui_core::typeahead::MENU_RESET_MS;
use serde::Deserialize;

use crate::dismiss::{DismissOptions, Dismissal, use_dismiss};
use crate::focus_trap::{FocusOnOpen, FocusTrapOptions, RestoreFocus, use_focus_trap};
use crate::hover_intent::Hover;
use crate::id::use_id;
use crate::list_navigation::{
    ListItem, ListNavigation, ListNavigationOptions, use_list_navigation,
};
use crate::motion::{TransitionPresence, use_transition_status};
use crate::position::{Anchor, use_anchor};
use crate::scroll_lock::use_scroll_lock;
use crate::trigger_focus_guards::{
    TriggerFocusGuards, TriggerFocusGuardsOptions, use_trigger_focus_guards,
};
use crate::typeahead::{TypeaheadEntry, TypeaheadKeys, TypeaheadOptions, use_typeahead};

mod item;
mod popup;
mod submenu;
mod trigger;

pub use item::{
    MenuCheckboxItem, MenuCheckboxItemIndicator, MenuGroup, MenuGroupLabel, MenuItem, MenuLinkItem,
    MenuRadioGroup, MenuRadioItem, MenuRadioItemIndicator,
};
pub(crate) use item::{click_as_mouse, item_key_down, stop_typed_space};
pub use popup::{MenuPopup, MenuPortal, MenuPositioner};
pub use submenu::{MenuSubmenuRoot, MenuSubmenuTrigger};
pub use trigger::{MenuTrigger, TooltipMenuTrigger};
pub(crate) use trigger::{
    NEXT_FRAME, ReleaseFacts, VIRTUAL, WATCH_RELEASE, is_mouse_like, is_press, is_press_or_key,
    virtual_or,
};

/// The attribute that holds an item's mark.
const ITEM_ATTRIBUTE: &str = "data-ndekoui-menu-item";

/// Sends the items whose marks start with a prefix, in page order: their
/// marks, their text, and whether they show and are disabled, as Floating
/// UI's `isElementVisible` and Base UI's composite list read them.
const READ_ITEMS: &str = r#"
const prefix = await dioxus.recv();
function isVisible(element) {
  if (!element.isConnected) {
    return false;
  }
  const style = getComputedStyle(element);
  const hidden = style.visibility === "hidden" || style.visibility === "collapse";
  if (hidden) {
    return false;
  }
  if (typeof element.checkVisibility === "function") {
    return element.checkVisibility();
  }
  return style.display !== "none" && style.display !== "contents";
}
const items = document.querySelectorAll(`[data-ndekoui-menu-item^="${prefix}"]`);
const facts = Array.from(items, (item) => {
  const ariaDisabled = item.getAttribute("aria-disabled") === "true";
  return {
    mark: item.getAttribute("data-ndekoui-menu-item"),
    label: item.textContent,
    hidden: !isVisible(item),
    disabled: ariaDisabled || item.hasAttribute("disabled"),
  };
});
dioxus.send(facts);
"#;

/// The number of the next menu, which its items' marks start with.
static NEXT_MENU: AtomicU64 = AtomicU64::new(0);

/// The axis of the menu a submenu opens from: Base UI reads it from the
/// parent menu's list navigation, which lies vertically. A submenu's arrow
/// across it, `ArrowRight`, opens the submenu on its first item.
const PARENT_MENU_ORIENTATION: ListOrientation = ListOrientation::Vertical;

/// An item of the menu as the page shows it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
struct PageItem {
    mark: String,
    label: Option<String>,
    hidden: bool,
    disabled: bool,
}

/// What an event that opens or closes the menu says about itself.
#[derive(Clone, Copy, Debug, Default)]
struct EventFacts {
    /// The type of the event, as Floating UI's `openEvent` keeps it.
    kind: Option<&'static str>,
    /// Its click count: 0 for a click from a key or a screen reader, none
    /// for an event that is no click.
    click_count: Option<i32>,
    /// What closed the menu, when the event closes it.
    closed_with: Option<InteractionType>,
}

impl EventFacts {
    /// A key press.
    fn key() -> Self {
        Self {
            kind: Some("keydown"),
            click_count: None,
            closed_with: Some(InteractionType::Keyboard),
        }
    }

    /// The focus moving away.
    fn focus_out() -> Self {
        Self {
            kind: Some("focusout"),
            click_count: None,
            closed_with: close_interaction(CloseEvent::Focus, None),
        }
    }

    /// A click, from the pointer `pointer_type`, or from a key when it is
    /// empty.
    fn click(kind: &'static str, pointer_type: &str) -> Self {
        let is_virtual = pointer_type.is_empty();
        let click_count = click_count_of(is_virtual);
        let close_event = CloseEvent::Pointer {
            pointer_type,
            is_virtual,
        };
        Self {
            kind: Some(kind),
            click_count: Some(click_count),
            closed_with: close_interaction(close_event, None),
        }
    }
}

/// The `detail` of a click: 0 for one from a key or a screen reader.
fn click_count_of(is_virtual: bool) -> i32 {
    if is_virtual {
        return 0;
    }
    1
}

/// A change of the open state, with what caused it.
#[derive(Clone, Copy, Debug)]
struct OpenRequest {
    open: bool,
    reason: Option<OpenChangeReason>,
    facts: EventFacts,
    /// Whether the change comes from the menu's trigger.
    from_trigger: bool,
}

impl OpenRequest {
    /// A close for `reason`, from an event with `facts`.
    fn close(reason: OpenChangeReason, facts: EventFacts) -> Self {
        Self {
            open: false,
            reason: Some(reason),
            facts,
            from_trigger: false,
        }
    }
}

/// One menu's state, which its parts read and change.
#[derive(Clone, Copy)]
struct Menu {
    /// The number the marks of the menu's items start with.
    number: u64,
    /// Whether the menu is open.
    open: Signal<bool>,
    /// Whether the caller controls the open state.
    controlled: CopyValue<bool>,
    on_open_change: CopyValue<Option<EventHandler<bool>>>,
    /// Why the menu last opened or closed, and how the change plays.
    state: Signal<MenuOpenState>,
    level: MenuLevel,
    modal: bool,
    disabled: Signal<bool>,
    transition: TransitionPresence,
    /// Whether the popup is in the page, as the root last rendered it.
    mounted: CopyValue<bool>,
    /// What opened the menu, Base UI's `openMethod`.
    open_method: Signal<Option<InteractionType>>,
    /// What closed the menu: the focus goes back to the trigger with its
    /// ring after a close from the keyboard.
    closed_with: Signal<Option<InteractionType>>,
    /// The type of the event that opened the menu, Floating UI's
    /// `openEvent`, which a press on the trigger reads.
    open_event: CopyValue<Option<&'static str>>,
    /// The id of the trigger, once it is in the page.
    trigger_id: Signal<Option<String>>,
    /// The item number of a submenu's trigger, among its parent's items.
    trigger_item: CopyValue<Option<u64>>,
    /// The element the positioner anchors to: the trigger.
    anchor: Anchor,
    positioner_id: CopyValue<String>,
    positioner_in_page: Signal<bool>,
    popup_id: CopyValue<String>,
    popup_in_page: Signal<bool>,
    /// The items, in page order.
    items: Signal<Vec<PageItem>>,
    /// The labels items were given for typing, by their marks, as Base
    /// UI's `label` prop of an item.
    labels: CopyValue<HashMap<String, String>>,
    /// Counts the items that joined or left, for the effect that reads
    /// them.
    item_changes: Signal<u64>,
    /// The highlighted item, by its place among the items.
    active: Signal<Option<usize>>,
    /// Whether the user is typing, so Space types rather than presses.
    typing: CopyValue<bool>,
    /// Whether the pointer moved over the trigger or the popup since the
    /// menu opened.
    allow_mouse_enter: Signal<bool>,
    /// Whether the pointer leaving the popup may close it, until the
    /// pointer moves inside a submenu.
    hover_enabled: Signal<bool>,
    /// A submenu's hover, which its positioner reports to.
    hover: CopyValue<Option<Hover>>,
    tree: MenuTree,
    node: TreeNode,
}

impl Menu {
    fn is_open(self) -> bool {
        (self.open)()
    }

    fn is_open_now(self) -> bool {
        let open = self.open.try_peek();
        let Ok(open) = open else {
            return false;
        };
        *open
    }

    /// Opens or closes the menu, as Base UI's `MenuRoot` sets its state:
    /// a close of a closed menu and the same change again from its trigger
    /// change nothing.
    fn set_open(self, request: OpenRequest) {
        let Ok(current_open) = self.open.try_peek().map(|open| *open) else {
            return;
        };
        let current_state = *self.state.peek();
        let current = MenuOpenState {
            open: current_open,
            ..current_state
        };
        let is_mounted = self.is_mounted_now();
        let from_active_trigger = request.from_trigger && is_mounted;
        let change = MenuChange {
            open: request.open,
            reason: request.reason,
            click_count: request.facts.click_count,
            from_active_trigger,
        };
        let Some(next) = open_change(current, change) else {
            return;
        };
        let handler = *self.on_open_change.peek();
        if let Some(handler) = handler {
            handler.call(request.open);
        }
        let open_event = request.facts.kind.filter(|_| request.open);
        let mut stored_event = self.open_event;
        stored_event.set(open_event);
        let is_closing = !request.open;
        if is_closing {
            let mut closed_with = self.closed_with;
            closed_with.set(request.facts.closed_with);
        }
        let mut state = self.state;
        state.set(next);
        let controlled = self.controlled.cloned();
        if controlled {
            return;
        }
        let mut open = self.open;
        open.set(request.open);
    }

    /// Whether the menu's popup is in the page, as the root last rendered
    /// it, read without following it.
    fn is_mounted_now(self) -> bool {
        let mounted = self.mounted.try_peek().map(|mounted| *mounted);
        mounted.unwrap_or_default()
    }

    /// The place of an item among the items.
    fn index_of(self, mark: &str) -> Option<usize> {
        let items = self.items.read();
        items.iter().position(|item| item.mark == mark)
    }

    /// The place of an item among the items, read without following them.
    fn index_of_now(self, mark: &str) -> Option<usize> {
        let items = self.items.peek();
        items.iter().position(|item| item.mark == mark)
    }

    /// Highlights the item at `index`, unless it is highlighted already.
    fn highlight(self, index: Option<usize>) {
        let current = self.active.try_peek().map(|active| *active);
        let Ok(current) = current else {
            return;
        };
        if current == index {
            return;
        }
        let mut active = self.active;
        active.set(index);
    }

    /// The mark of the item numbered `item`.
    fn item_mark(self, item: u64) -> String {
        let menu = self.number;
        format!("{menu}-{item}")
    }

    /// Gives the item `mark` the label typing matches, or takes it back.
    fn set_label(self, mark: &str, label: Option<String>) {
        let mut labels = self.labels;
        let Ok(mut held) = labels.try_write() else {
            return;
        };
        let Some(label) = label else {
            held.remove(mark);
            return;
        };
        held.insert(mark.to_string(), label);
    }

    /// An item joined or left.
    fn items_changed(self) {
        let mut changes = self.item_changes;
        let Ok(count) = changes.try_peek().map(|count| *count) else {
            return;
        };
        let _ = changes.try_write().map(|mut held| *held = count + 1);
    }

    /// Reads the items from the page.
    fn read_items(self) {
        let prefix = format!("{}-", self.number);
        let mut items = self.items;
        spawn(async move {
            let mut script = document::eval(READ_ITEMS);
            let _ = script.send(prefix);
            let read = script.recv::<Vec<PageItem>>().await;
            let Ok(read) = read else {
                return;
            };
            let current = items.try_peek().map(|held| held.clone());
            let Ok(current) = current else {
                return;
            };
            if current == read {
                return;
            }
            items.set(read);
        });
    }

    /// The positioner's id once it is in the page, for the scripts.
    fn shown_positioner_id(self) -> Option<String> {
        let in_page = (self.positioner_in_page)();
        if !in_page {
            return None;
        }
        let id = self.positioner_id.cloned();
        Some(id)
    }

    /// The popup's id once it is in the page, for the scripts.
    fn shown_popup_id(self) -> Option<String> {
        let in_page = (self.popup_in_page)();
        if !in_page {
            return None;
        }
        let id = self.popup_id.cloned();
        Some(id)
    }
}

/// The menus a root and its submenus form, which close together, as Base
/// UI's floating tree.
#[derive(Clone, Copy)]
struct MenuTree {
    menus: CopyValue<Vec<Menu>>,
    /// The number the next menu of the tree takes.
    next_node: CopyValue<u32>,
    /// Whether a mouse button released over an item presses it: a press
    /// held on the root's trigger, then dragged to the item.
    allow_mouse_up: CopyValue<bool>,
    /// The id the popups of the tree carry in `data-rootownerid`.
    root_id: CopyValue<String>,
    /// Whether the key a popup's handler takes bubbled from a submenu's
    /// popup, as a React portal's events bubble.
    nested_key: CopyValue<bool>,
}

impl MenuTree {
    fn new(root_id: String) -> Self {
        Self {
            menus: CopyValue::new(Vec::new()),
            next_node: CopyValue::new(0),
            allow_mouse_up: CopyValue::new(false),
            root_id: CopyValue::new(root_id),
            nested_key: CopyValue::new(false),
        }
    }

    /// Numbers a new menu of the tree, opened from the menu `parent`.
    fn place(self, parent: Option<u32>) -> TreeNode {
        let mut next_node = self.next_node;
        let id = next_node.cloned();
        next_node.set(id + 1);
        TreeNode { id, parent }
    }

    fn join(self, menu: Menu) {
        let mut menus = self.menus;
        menus.write().push(menu);
    }

    fn leave(self, node: u32) {
        let mut menus = self.menus;
        let written = menus.try_write();
        if let Ok(mut menus) = written {
            menus.retain(|menu| menu.node.id != node);
        }
    }

    fn all(self) -> Vec<Menu> {
        let menus = self.menus.try_read();
        let Ok(menus) = menus else {
            return Vec::new();
        };
        menus.clone()
    }

    /// Closes every menu of the tree, as an item press or a release away
    /// from the trigger closes them.
    fn close(self, reason: OpenChangeReason, facts: EventFacts) {
        for menu in self.all() {
            let request = OpenRequest::close(reason, facts);
            menu.set_open(request);
        }
    }

    /// Tells every menu of the tree that `notice.node` opened or closed, as
    /// Base UI's `menuopenchange` event: a submenu that opens closes its
    /// open siblings and keeps its parent open under the pointer, a menu
    /// that closes closes its submenus.
    fn notify(self, notice: OpenNotice) {
        for menu in self.all() {
            let reaction = react_to_notice(menu.node, notice);
            if reaction.stops_hover_close {
                let mut hover_enabled = menu.hover_enabled;
                hover_enabled.set(false);
            }
            let Some(reason) = reaction.closes else {
                continue;
            };
            let request = OpenRequest::close(reason, EventFacts::default());
            menu.set_open(request);
        }
    }

    /// The pointer moved over the item numbered `item` of the menu numbered
    /// `menu_id`: the open submenus of that menu opened from another item
    /// close, as Base UI's `itemhover` event.
    fn item_hover(self, menu_id: u32, item: u64) {
        for menu in self.all() {
            let is_open = menu.is_open_now();
            let trigger_item = menu.trigger_item.cloned();
            let is_trigger = trigger_item == Some(item);
            let hover = ItemHover {
                menu: menu_id,
                is_other_item: !is_trigger,
            };
            let reaction = react_to_item_hover(menu.node, is_open, hover, 0, false);
            let closes = reaction == HoverReaction::Close;
            if closes {
                let request =
                    OpenRequest::close(OpenChangeReason::SiblingOpen, EventFacts::default());
                menu.set_open(request);
            }
        }
    }

    /// Whether a submenu opened from the menu numbered `node_id` is open.
    fn has_open_child(self, node_id: u32) -> bool {
        let menus = self.all();
        menus.iter().any(|menu| {
            let is_child = menu.node.parent == Some(node_id);
            is_child && menu.is_open()
        })
    }

    /// Whether a submenu opened from the menu numbered `node_id` is open,
    /// read without following the menus.
    fn has_open_child_now(self, node_id: u32) -> bool {
        let menus = self.all();
        menus.iter().any(|menu| {
            let is_child = menu.node.parent == Some(node_id);
            is_child && menu.is_open_now()
        })
    }

    /// The ids of the positioners of the submenus opened, directly or not,
    /// from the menu numbered `node_id`: a press there is no press outside
    /// that menu.
    fn positioners_below(self, node_id: u32) -> Vec<String> {
        let menus = self.all();
        let mut ids = Vec::new();
        for menu in &menus {
            let is_below = is_descendant(&menus, menu.node, node_id);
            if !is_below {
                continue;
            }
            let Some(id) = menu.shown_positioner_id() else {
                continue;
            };
            ids.push(id);
        }
        ids
    }

    /// Takes the note that the key a popup's handler sees bubbled from a
    /// submenu's popup.
    fn take_nested_key(self) -> bool {
        let mut nested_key = self.nested_key;
        let nested = nested_key.cloned();
        nested_key.set(false);
        nested
    }

    /// Notes that the key goes on to the popup of the parent menu.
    fn pass_key_up(self) {
        let mut nested_key = self.nested_key;
        nested_key.set(true);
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

/// What the parts of one menu share: its state, the navigation and
/// typeahead that follow its items, and its trigger's focus guards.
#[derive(Clone, Copy)]
struct MenuContext {
    menu: Menu,
    navigation: ListNavigation,
    typeahead: TypeaheadKeys,
    guards: TriggerFocusGuards,
}

/// The menu of the part, which must be drawn inside a root.
fn use_menu() -> MenuContext {
    let context = try_use_context::<MenuContext>();
    context.expect("a menu part is drawn inside MenuRoot")
}

/// What a root reads at each render.
struct MenuSettings {
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
    modal: bool,
    disabled: bool,
    loop_focus: bool,
    highlight_item_on_hover: bool,
    level: MenuLevel,
}

/// Groups the parts of a menu, as Base UI's `Menu.Root`. It draws no
/// element.
#[component]
pub fn MenuRoot(
    /// Whether the menu is open, for a menu the caller controls.
    open: Option<bool>,
    /// Whether the menu starts open, for a menu it controls itself.
    #[props(default)]
    default_open: bool,
    /// Runs when the menu opens or closes.
    on_open_change: Option<EventHandler<bool>>,
    /// Whether the open menu locks the page's scroll and catches the
    /// presses outside it.
    #[props(default = true)]
    modal: bool,
    /// Whether the menu ignores the user.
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
    let root_id = use_id();
    let tree = use_hook(move || MenuTree::new(root_id));
    let context = start_menu(settings, tree, None);
    use_context_provider(move || context);
    rsx! {
        {children}
    }
}

/// Starts one menu of `tree`, opened from the menu `parent`.
fn start_menu(settings: MenuSettings, tree: MenuTree, parent: Option<u32>) -> MenuContext {
    let controlled_open = settings.open;
    let initial_open = controlled_open.unwrap_or(settings.default_open);
    let open = use_signal(move || initial_open);
    let is_open = open();
    let transition = use_transition_status(is_open);
    let anchor = use_anchor();
    let popup_id = use_id();
    let positioner_id = use_id();
    let level = settings.level;
    let modal = settings.modal;
    let initial_disabled = settings.disabled;
    let menu = use_hook(move || {
        let number = NEXT_MENU.fetch_add(1, Ordering::Relaxed);
        let node = tree.place(parent);
        let menu = Menu {
            number,
            open,
            controlled: CopyValue::new(false),
            on_open_change: CopyValue::new(None),
            state: Signal::new(MenuOpenState::default()),
            level,
            modal,
            disabled: Signal::new(initial_disabled),
            transition,
            mounted: CopyValue::new(false),
            open_method: Signal::new(None),
            closed_with: Signal::new(None),
            open_event: CopyValue::new(None),
            trigger_id: Signal::new(None),
            trigger_item: CopyValue::new(None),
            anchor,
            positioner_id: CopyValue::new(positioner_id),
            positioner_in_page: Signal::new(false),
            popup_id: CopyValue::new(popup_id),
            popup_in_page: Signal::new(false),
            items: Signal::new(Vec::new()),
            labels: CopyValue::new(HashMap::new()),
            item_changes: Signal::new(0),
            active: Signal::new(None),
            typing: CopyValue::new(false),
            allow_mouse_enter: Signal::new(false),
            hover_enabled: Signal::new(true),
            hover: CopyValue::new(None),
            tree,
            node,
        };
        tree.join(menu);
        menu
    });
    let node_id = menu.node.id;
    use_drop(move || tree.leave(node_id));
    let mut mounted = menu.mounted;
    mounted.set(transition.is_mounted());
    let mut controlled = menu.controlled;
    controlled.set(controlled_open.is_some());
    let mut on_open_change = menu.on_open_change;
    on_open_change.set(settings.on_open_change);
    follow_props(menu, controlled_open, settings.disabled);
    let navigation = use_list_navigation(navigation_options(menu, &settings));
    let typeahead = use_typeahead(typeahead_options(menu));
    let guards = follow_menu(menu);
    MenuContext {
        menu,
        navigation,
        typeahead,
        guards,
    }
}

/// Follows the props the caller may change: the open state it controls,
/// and whether the menu ignores the user.
fn follow_props(menu: Menu, controlled_open: Option<bool>, disabled: bool) {
    // Effects run once the page has the render, and never on the server.
    let follow_open = use_reactive((&controlled_open,), move |(given,)| {
        let Some(given) = given else {
            return;
        };
        let current = *menu.open.peek();
        if current == given {
            return;
        }
        let mut open = menu.open;
        open.set(given);
    });
    use_effect(follow_open);
    let follow_disabled = use_reactive((&disabled,), move |(disabled,)| {
        let current = *menu.disabled.peek();
        if current == disabled {
            return;
        }
        let mut held = menu.disabled;
        held.set(disabled);
    });
    use_effect(follow_disabled);
}

/// The list navigation of a menu's items, as Base UI's `MenuRoot` sets
/// up `useListNavigation`.
fn navigation_options(menu: Menu, settings: &MenuSettings) -> ListNavigationOptions {
    let list = ListOptions {
        loops: settings.loop_focus,
        nested: settings.level == MenuLevel::Submenu,
        parent_orientation: PARENT_MENU_ORIENTATION,
        ..ListOptions::default()
    };
    let on_navigate = use_callback(move |index: Option<usize>| {
        menu.highlight(index);
    });
    let on_open = use_callback(move |()| {
        menu.set_open(OpenRequest {
            open: true,
            reason: Some(OpenChangeReason::ListNavigation),
            facts: EventFacts::key(),
            from_trigger: true,
        });
    });
    let on_close = use_callback(move |close: ListClose| {
        let reason = list_close_reason(close);
        let request = OpenRequest::close(reason, EventFacts::key());
        menu.set_open(request);
    });
    let items = list_items(menu);
    ListNavigationOptions {
        open: menu.is_open(),
        mounted: (menu.popup_in_page)(),
        popup_id: menu.shown_popup_id(),
        trigger_id: (menu.trigger_id)(),
        item_attribute: ITEM_ATTRIBUTE,
        items,
        active: (menu.active)(),
        selected: None,
        settings: list,
        highlights_on_hover: settings.highlight_item_on_hover,
        resets_on_pointer_leave: true,
        disabled: (menu.disabled)(),
        ..ListNavigationOptions::new(on_navigate, on_open, on_close)
    }
}

/// The items as the list navigation reads them.
fn list_items(menu: Menu) -> Vec<ListItem> {
    let items = menu.items.read();
    let mut list = Vec::with_capacity(items.len());
    for item in items.iter() {
        let entry = ListItem {
            mark: item.mark.clone(),
            hidden: item.hidden,
            disabled: item.disabled,
        };
        list.push(entry);
    }
    list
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
    let on_match = use_callback(move |index: usize| {
        let is_open = menu.is_open_now();
        if !is_open {
            return;
        }
        menu.highlight(Some(index));
    });
    let on_typing = use_callback(move |typing: bool| {
        let mut held = menu.typing;
        held.set(typing);
    });
    let items = typeahead_entries(menu);
    TypeaheadOptions {
        open: menu.is_open(),
        items,
        active: (menu.active)(),
        selected: None,
        reset_ms: MENU_RESET_MS,
        disabled: (menu.disabled)(),
        on_match,
        on_typing: Some(on_typing),
    }
}

/// The items as the typeahead reads them: an item typing reaches shows.
fn typeahead_entries(menu: Menu) -> Vec<TypeaheadEntry> {
    let items = menu.items.read();
    let labels = menu.labels.read();
    let mut entries = Vec::with_capacity(items.len());
    for item in items.iter() {
        let given = labels.get(&item.mark).cloned();
        let label = given.or_else(|| item.label.clone());
        let entry = TypeaheadEntry {
            label,
            available: !item.hidden,
        };
        entries.push(entry);
    }
    entries
}

/// The dismissal, the focus, the scroll lock and the state a menu keeps
/// as it opens and closes. Returns the focus guards its trigger draws.
fn follow_menu(menu: Menu) -> TriggerFocusGuards {
    let tree = menu.tree;
    let node_id = menu.node.id;
    let is_open = menu.is_open();
    let is_disabled = (menu.disabled)();
    let listens = is_open && !is_disabled;
    let on_dismiss = use_callback(move |dismissal: Dismissal| {
        let close_event = dismissal.event.close_event();
        let closed_with = close_interaction(close_event, None);
        let facts = EventFacts {
            kind: None,
            click_count: None,
            closed_with,
        };
        let request = OpenRequest::close(dismissal.reason, facts);
        menu.set_open(request);
    });
    let mut trigger_ids = Vec::new();
    let trigger_id = (menu.trigger_id)();
    if let Some(trigger_id) = trigger_id.clone() {
        trigger_ids.push(trigger_id);
    }
    let below = tree.positioners_below(node_id);
    trigger_ids.extend(below);
    let has_open_child = tree.has_open_child(node_id);
    use_dismiss(DismissOptions {
        open: listens,
        popup_id: menu.shown_positioner_id(),
        trigger_ids,
        escape_key: !has_open_child,
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    let state = (menu.state)();
    let open_method = (menu.open_method)();
    let wants_lock = locks_scroll(menu.level, is_open, menu.modal, state.reason);
    let is_touch_open = open_method == Some(InteractionType::Touch);
    let locks = wants_lock && !is_touch_open;
    use_scroll_lock(locks);
    let on_focus_out = use_callback(move |()| {
        let request = OpenRequest::close(OpenChangeReason::FocusOut, EventFacts::focus_out());
        menu.set_open(request);
    });
    let is_root = menu.level == MenuLevel::Root;
    let draws_trigger_guards = is_open && is_root;
    let guards = use_trigger_focus_guards(TriggerFocusGuardsOptions {
        open: draws_trigger_guards,
        trigger_id: trigger_id.clone(),
        positioner_id: menu.shown_positioner_id(),
        popup_id: menu.shown_popup_id(),
        on_close: on_focus_out,
    });
    let initial_focus = initial_focus_of(is_root);
    let return_focus = state.reason != Some(OpenChangeReason::TriggerHover);
    let mut trap = FocusTrapOptions {
        open: is_open,
        mounted: menu.transition.is_mounted(),
        popup_id: menu.shown_popup_id(),
        trigger_id: trigger_id.clone(),
        opened_with: open_method,
        closed_with: (menu.closed_with)(),
        initial_focus,
        return_focus,
        restore_focus: RestoreFocus::Tabbable,
        close_on_focus_out: true,
        modal: false,
        on_focus_out: Some(on_focus_out),
        previous_focusable_id: trigger_id,
        ..FocusTrapOptions::new()
    };
    // A root menu lets the Tab key out through its trigger's guards, as
    // Base UI's `MenuPopup` hands them to `FloatingFocusManager`.
    if is_root {
        trap.next_focusable_id = Some(guards.after_id());
        trap.inside_ids = vec![guards.before_id()];
    }
    use_focus_trap(trap);
    // The tree hears each change, as Base UI's positioner emits
    // `menuopenchange`. Effects run once the page has the render, and
    // never on the server.
    let notify = use_reactive((&is_open,), move |(is_open,)| {
        let state = *menu.state.peek();
        let notice = OpenNotice {
            open: is_open,
            node: menu.node,
            reason: state.reason,
        };
        tree.notify(notice);
    });
    use_effect(notify);
    // A closed menu forgets what opened it, and lets the pointer close it
    // again.
    let forget = use_reactive((&is_open,), move |(is_open,)| {
        if is_open {
            return;
        }
        let mut open_method = menu.open_method;
        open_method.set(None);
        let hover_off = !*menu.hover_enabled.peek();
        if hover_off {
            let mut hover_enabled = menu.hover_enabled;
            hover_enabled.set(true);
        }
    });
    use_effect(forget);
    // A menu out of the page waits for the pointer to move again.
    let is_mounted = menu.transition.is_mounted();
    let rest = use_reactive((&is_mounted,), move |(is_mounted,)| {
        if is_mounted {
            return;
        }
        let mut allow_mouse_enter = menu.allow_mouse_enter;
        allow_mouse_enter.set(false);
    });
    use_effect(rest);
    // The items are read from the page each time one joins or leaves.
    use_effect(move || {
        let _changes = (menu.item_changes)();
        menu.read_items();
    });
    guards
}

/// Where the focus goes as a menu opens: a root menu's first item or
/// popup, while a submenu leaves it where it is.
fn initial_focus_of(is_root: bool) -> FocusOnOpen {
    if is_root {
        return FocusOnOpen::FirstTabbable;
    }
    FocusOnOpen::Unchanged
}

/// The interaction of a press: its pointer, or a key when it has none.
pub(crate) fn interaction_of(pointer_type: &str) -> Option<InteractionType> {
    let is_from_key = pointer_type.is_empty();
    if is_from_key {
        return Some(InteractionType::Keyboard);
    }
    InteractionType::of_pointer_type(pointer_type)
}
