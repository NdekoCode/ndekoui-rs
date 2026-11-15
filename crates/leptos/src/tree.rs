//! The headless tree: headless-tree's `useTree`, with its synchronous data
//! loader and its core hotkeys, for Leptos.
//!
//! ```ignore
//! use ndekoui_leptos::tree::{TreeItemRoot, TreeRoot, use_tree};
//!
//! let tree = use_tree(config);
//! view! {
//!     <TreeRoot tree=tree aria_label="Files">
//!         <For each=move || tree.items() key=|item| item.id() let:item>
//!             <TreeItemRoot item=item.clone()>{item.name()}</TreeItemRoot>
//!         </For>
//!     </TreeRoot>
//! }
//! ```

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::html::attribute::custom::custom_attribute;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use ndekoui_core::composite::{Modifiers, item_tab_index};
pub use ndekoui_core::tree::{ItemMeta, TreeState};
use ndekoui_core::tree::{KeyInput, PressedKeys, TreeHotkey, TreeRows, TreeSource, is_folder};
use web_sys::{Document, Element, Event, HtmlElement, HtmlInputElement, KeyboardEvent, Window};

const TREE: &str = "tree";
const TREE_ITEM: &str = "treeitem";
/// Leptos has no typed `aria-level`, so the row writes it by name.
const ARIA_LEVEL: &str = "aria-level";
const BUTTON: &str = "button";
const FALSE: &str = "false";
const TRUE: &str = "true";
const KEY_UP: &str = "keyup";
const FOCUS: &str = "focus";

/// How long headless-tree's `updateDomFocus` waits before it moves the
/// page's focus: a timer, then the first tick of a 20 ms poll.
const DOM_FOCUS_DELAY: Duration = Duration::from_millis(20);

/// Reads an item's data: `getItem`.
pub type ItemReader<T> = Rc<dyn Fn(&str) -> T>;

/// Reads an item's children: `getChildren`.
pub type ChildrenReader = Rc<dyn Fn(&str) -> Vec<String>>;

/// headless-tree's `dataLoader`, for the synchronous data loader.
pub struct TreeDataLoader<T> {
    /// The data of an item, by its id.
    pub get_item: ItemReader<T>,
    /// The ids of an item's children, in order.
    pub get_children: ChildrenReader,
}

/// What `useTree` takes, as ndekoui's trees give it.
pub struct TreeConfig<T> {
    /// The state the tree starts with: `initialState`.
    pub initial_state: TreeState,
    /// The item every row descends from, never drawn: `rootItemId`.
    pub root_item_id: String,
    /// The name of an item, its label and its `aria-label`: `getItemName`.
    pub get_item_name: Rc<dyn Fn(&T) -> String>,
    /// Whether an item is a folder: `isItemFolder`.
    pub is_item_folder: Rc<dyn Fn(&T) -> bool>,
    /// Where the items come from: `dataLoader`.
    pub data_loader: TreeDataLoader<T>,
    /// Runs when a row is clicked, before a folder opens or closes:
    /// `onPrimaryAction`.
    pub on_primary_action: Option<Rc<dyn Fn(TreeItemInstance)>>,
}

/// The config without its item type: what the tree reads of its data.
struct TreeData {
    root_item_id: String,
    name_of: Rc<dyn Fn(&str) -> String>,
    folder_of: Rc<dyn Fn(&str) -> bool>,
    children_of: ChildrenReader,
    on_primary_action: Option<Rc<dyn Fn(TreeItemInstance)>>,
}

impl TreeSource for TreeData {
    fn children_of(&self, item_id: &str) -> Vec<String> {
        (self.children_of)(item_id)
    }

    fn is_item_folder(&self, item_id: &str) -> bool {
        (self.folder_of)(item_id)
    }
}

impl TreeData {
    fn from_config<T: 'static>(config: TreeConfig<T>) -> Self {
        let get_item = config.data_loader.get_item;
        let get_name = config.get_item_name;
        let name_reader = get_item.clone();
        let name_of = move |item_id: &str| {
            let item = name_reader(item_id);
            get_name(&item)
        };
        let get_folder = config.is_item_folder;
        let folder_of = move |item_id: &str| {
            let item = get_item(item_id);
            get_folder(&item)
        };
        Self {
            root_item_id: config.root_item_id,
            name_of: Rc::new(name_of),
            folder_of: Rc::new(folder_of),
            children_of: config.data_loader.get_children,
            on_primary_action: config.on_primary_action,
        }
    }

    fn is_folder(&self, item_id: &str) -> bool {
        is_folder(self, &self.root_item_id, item_id)
    }

    fn rows(&self, state: &TreeState) -> TreeRows {
        TreeRows::build(self, &self.root_item_id, &state.expanded_items)
    }
}

/// A tree: its state, the rows it draws, and the elements of those rows.
/// It is `Copy`, so the parts and the rows share it.
#[derive(Clone, Copy)]
pub struct TreeInstance {
    state: RwSignal<TreeState>,
    rows: Memo<TreeRows>,
    data: StoredValue<TreeData, LocalStorage>,
    elements: StoredValue<HashMap<String, HtmlElement>, LocalStorage>,
    keys: StoredValue<PressedKeys>,
}

/// headless-tree's `useTree`: a tree of the items `config` reads. Its rows
/// are built while the component is first drawn, so the server render has
/// them.
pub fn use_tree<T: 'static>(config: TreeConfig<T>) -> TreeInstance {
    let initial_state = config.initial_state.clone();
    let tree_data = TreeData::from_config(config);
    let data = StoredValue::new_local(tree_data);
    let state = RwSignal::new(initial_state);
    let rows = Memo::new(move |_| {
        let current = state.get();
        data.with_value(|data| data.rows(&current))
    });
    TreeInstance {
        state,
        rows,
        data,
        elements: StoredValue::new_local(HashMap::new()),
        keys: StoredValue::new(PressedKeys::default()),
    }
}

impl TreeInstance {
    /// The rows the tree draws, in order, followed as folders open and
    /// close: `getItems`.
    pub fn items(&self) -> Vec<TreeItemInstance> {
        let tree = *self;
        self.rows.with(|rows| {
            let metas = rows.rows();
            let ids = metas.iter().map(|meta| meta.item_id.as_str());
            ids.map(|item_id| TreeItemInstance::new(tree, item_id))
                .collect()
        })
    }

    /// The tree's state, followed as it changes: `getState`.
    pub fn state(&self) -> TreeState {
        self.state.get()
    }

    /// What the tree does with a `keydown` from inside it.
    pub fn on_key_down(&self, event: &KeyboardEvent) {
        let code = event.code();
        let key = event.key();
        let target = event.target();
        let is_input_focused = is_input(target);
        let input = KeyInput {
            code: &code,
            key: &key,
            is_input_focused,
        };
        let found = self.keys.try_update_value(|keys| keys.key_down(input));
        let Some(Some(hotkey)) = found else {
            return;
        };
        if hotkey.prevents_default() {
            event.prevent_default();
        }
        self.run(hotkey);
    }

    /// Notes a `keyup` anywhere on the page.
    pub fn on_key_up(&self, event: &KeyboardEvent) {
        let code = event.code();
        let key = event.key();
        self.keys.try_update_value(|keys| keys.key_up(&code, &key));
    }

    /// Forgets the keys held, as when the window gets the focus back.
    pub fn reset_keys(&self) {
        self.keys.try_update_value(PressedKeys::clear);
    }

    fn run(&self, hotkey: TreeHotkey) {
        let rows = self.rows.get_untracked();
        let data = self.data;
        let is_folder = move |item_id: &str| data.with_value(|data| data.is_folder(item_id));
        let ran = self
            .state
            .try_update(|state| state.run_hotkey(hotkey, &rows, &is_folder));
        let Some(outcome) = ran else {
            return;
        };
        if outcome.moves_focus {
            self.update_dom_focus();
        }
    }

    /// Moves the page's focus to the focused row's element after a short
    /// wait, or to the first row when that one has none: `updateDomFocus`.
    fn update_dom_focus(&self) {
        let tree = *self;
        set_timeout(move || tree.focus_element(), DOM_FOCUS_DELAY);
    }

    fn focus_element(&self) {
        let Some(state) = self.state.try_get_untracked() else {
            return;
        };
        let Some(rows) = self.rows.try_get_untracked() else {
            return;
        };
        let focused = focused_id_of(&state, &rows);
        let element = focused.and_then(|item_id| self.element_of(&item_id));
        if let Some(element) = element {
            let _ = element.focus();
            return;
        }
        self.state.try_update(|state| state.focus_first(&rows));
        let first = rows.first();
        let first_element = first.and_then(|meta| self.element_of(&meta.item_id));
        if let Some(element) = first_element {
            let _ = element.focus();
        }
    }

    fn element_of(&self, item_id: &str) -> Option<HtmlElement> {
        let found = self
            .elements
            .try_with_value(|elements| elements.get(item_id).cloned());
        found.flatten()
    }

    fn is_folder(&self, item_id: &str) -> bool {
        self.data.with_value(|data| data.is_folder(item_id))
    }

    fn name_of(&self, item_id: &str) -> String {
        self.data.with_value(|data| (data.name_of)(item_id))
    }
}

fn is_input(target: Option<web_sys::EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    target.dyn_ref::<HtmlInputElement>().is_some()
}

fn focused_id_of(state: &TreeState, rows: &TreeRows) -> Option<String> {
    if let Some(focused) = &state.focused_item {
        return Some(focused.clone());
    }
    let first = rows.first()?;
    Some(first.item_id.clone())
}

/// One row of a tree: headless-tree's `ItemInstance`.
#[derive(Clone)]
pub struct TreeItemInstance {
    tree: TreeInstance,
    id: Arc<str>,
}

impl TreeItemInstance {
    fn new(tree: TreeInstance, item_id: &str) -> Self {
        Self {
            tree,
            id: Arc::from(item_id),
        }
    }

    /// The item's id: `getId`.
    pub fn id(&self) -> String {
        self.id.to_string()
    }

    /// The item's name: `getItemName`.
    pub fn name(&self) -> String {
        self.tree.name_of(&self.id)
    }

    /// Whether the item is a folder: `isFolder`.
    pub fn is_folder(&self) -> bool {
        self.tree.is_folder(&self.id)
    }

    /// Whether the item is open, followed as it changes: `isExpanded`.
    pub fn is_expanded(&self) -> bool {
        self.tree.state.with(|state| state.is_expanded(&self.id))
    }

    /// Whether the item holds the tree's focus, followed as it changes:
    /// `isFocused`.
    pub fn is_focused(&self) -> bool {
        let state = self.tree.state;
        let Some(meta) = self.meta() else {
            return false;
        };
        state.with(|state| state.is_focused(&meta))
    }

    /// Where the row sits, followed as it changes: `getItemMeta`. It is
    /// `None` once the row is no longer drawn.
    pub fn meta(&self) -> Option<ItemMeta> {
        self.tree.rows.with(|rows| rows.meta_of(&self.id).cloned())
    }

    /// Gives the item the tree's focus: `setFocused`.
    pub fn set_focused(&self) {
        self.tree.state.update(|state| state.set_focused(&self.id));
    }

    /// Opens the item, when it is a folder: `expand`.
    pub fn expand(&self) {
        let is_folder = self.is_folder();
        self.tree
            .state
            .update(|state| state.expand(&self.id, is_folder));
    }

    /// Closes the item, when it is a folder: `collapse`.
    pub fn collapse(&self) {
        let is_folder = self.is_folder();
        self.tree
            .state
            .update(|state| state.collapse(&self.id, is_folder));
    }

    /// What a click on the row does: it takes the focus, runs the tree's
    /// primary action, and a folder opens or closes unless Control, Shift
    /// or Meta is held.
    pub fn on_click(&self, event: &web_sys::MouseEvent) {
        self.set_focused();
        self.run_primary_action();
        let modifiers = Modifiers {
            shift: event.shift_key(),
            control: event.ctrl_key(),
            alt: event.alt_key(),
            meta: event.meta_key(),
        };
        let is_folder = self.is_folder();
        self.tree
            .state
            .update(|state| state.click(&self.id, is_folder, modifiers));
    }

    fn run_primary_action(&self) {
        let action = self
            .tree
            .data
            .with_value(|data| data.on_primary_action.clone());
        let Some(action) = action else {
            return;
        };
        action(self.clone());
    }

    /// What the row's element takes as its `node_ref`, so the tree can move
    /// the page's focus to it.
    pub fn node(&self) -> TreeItemNode {
        TreeItemNode { item: self.clone() }
    }

    fn register(&self, element: HtmlElement) {
        let item_id = self.id();
        self.tree.elements.update_value(|elements| {
            elements.insert(item_id, element);
        });
    }

    fn unregister(&self) {
        let item_id = self.id.clone();
        self.tree.elements.try_update_value(|elements| {
            elements.remove(item_id.as_ref());
        });
    }
}

/// What a row's `node_ref` takes.
#[derive(Clone)]
pub struct TreeItemNode {
    item: TreeItemInstance,
}

impl<E: ElementType> NodeRefContainer<E> for TreeItemNode {
    fn load(self, element: &Element) {
        let html = element.dyn_ref::<HtmlElement>();
        let Some(html) = html else {
            return;
        };
        self.item.register(html.clone());
    }
}

/// The page's listeners a tree keeps while it is drawn: a `keyup` on the
/// document, since a key can be released after the focus has left the
/// tree, and the window's `focus`, which forgets the keys held. Dropping it
/// removes them.
struct PageKeyListeners {
    document: Document,
    window: Window,
    on_key_up: Closure<dyn FnMut(Event)>,
    on_focus: Closure<dyn FnMut(Event)>,
}

impl PageKeyListeners {
    fn attach(tree: TreeInstance) -> Option<Self> {
        let window = web_sys::window()?;
        let document = window.document()?;
        let on_key_up = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let Some(keyboard) = event.dyn_ref::<KeyboardEvent>() else {
                return;
            };
            tree.on_key_up(keyboard);
        });
        let on_focus = Closure::<dyn FnMut(Event)>::new(move |_: Event| {
            tree.reset_keys();
        });
        let key_up_callback = on_key_up.as_ref().unchecked_ref();
        let _ = document.add_event_listener_with_callback(KEY_UP, key_up_callback);
        let focus_callback = on_focus.as_ref().unchecked_ref();
        let _ = window.add_event_listener_with_callback(FOCUS, focus_callback);
        let listeners = Self {
            document,
            window,
            on_key_up,
            on_focus,
        };
        Some(listeners)
    }
}

impl Drop for PageKeyListeners {
    fn drop(&mut self) {
        let key_up_callback = self.on_key_up.as_ref().unchecked_ref();
        let _ = self
            .document
            .remove_event_listener_with_callback(KEY_UP, key_up_callback);
        let focus_callback = self.on_focus.as_ref().unchecked_ref();
        let _ = self
            .window
            .remove_event_listener_with_callback(FOCUS, focus_callback);
    }
}

/// The tree's container, with headless-tree's `getContainerProps`: the
/// `tree` role, its label, and the tree's hotkeys on every key pressed
/// inside it. Other attributes reach it through `attr:`.
#[component]
pub fn TreeRoot(
    /// The tree it draws.
    tree: TreeInstance,
    /// `aria-label`, empty when none is given, as headless-tree writes it.
    #[prop(into, optional)]
    aria_label: MaybeProp<String>,
    /// The classes of the container.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The inline style of the container.
    #[prop(into, optional)]
    style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let label = move || aria_label.get().unwrap_or_default();
    let key_down = move |event: ev::KeyboardEvent| tree.on_key_down(&event);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let listeners = PageKeyListeners::attach(tree);
        // Owned by this run of the effect, so the listeners are dropped,
        // which removes them, when the tree goes away.
        StoredValue::new_local(listeners);
    });

    view! {
        <div
            role=TREE
            aria-label=label
            class=move || class.get()
            style=move || style.get()
            on:keydown=key_down
        >
            {children()}
        </div>
    }
}

/// A row's element, with headless-tree's `getProps`: a `<button>` with the
/// `treeitem` role, its place in the tree, the roving `tabindex` and the
/// click that focuses it and opens or closes a folder. Other attributes
/// reach it through `attr:`.
#[component]
pub fn TreeItemRoot(
    /// The row it draws.
    item: TreeItemInstance,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The inline style of the element.
    #[prop(into, optional)]
    style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let name = item.name();
    let is_folder = item.is_folder();
    let set_size = {
        let item = item.clone();
        move || item.meta().map(|meta| meta.set_size)
    };
    let pos_in_set = {
        let item = item.clone();
        move || item.meta().map(|meta| meta.pos_in_set + 1)
    };
    let level = {
        let item = item.clone();
        move || item.meta().map(|meta| meta.level + 1)
    };
    let expanded = {
        let item = item.clone();
        move || expanded_value(is_folder, item.is_expanded())
    };
    let tab_index = {
        let item = item.clone();
        move || item_tab_index(item.is_focused())
    };
    let click = {
        let item = item.clone();
        move |event: ev::MouseEvent| item.on_click(&event)
    };
    let node = item.node();
    let unregistered = item.clone();
    on_cleanup(move || unregistered.unregister());

    view! {
        <button
            {..custom_attribute(ARIA_LEVEL, level)}
            node_ref=node
            type=BUTTON
            role=TREE_ITEM
            aria-setsize=set_size
            aria-posinset=pos_in_set
            aria-selected=FALSE
            aria-label=name
            aria-expanded=expanded
            tabindex=tab_index
            class=move || class.get()
            style=move || style.get()
            on:click=click
        >
            {children()}
        </button>
    }
}

/// `aria-expanded`, on a folder only.
fn expanded_value(is_folder: bool, is_expanded: bool) -> Option<&'static str> {
    if !is_folder {
        return None;
    }
    if is_expanded {
        return Some(TRUE);
    }
    Some(FALSE)
}
