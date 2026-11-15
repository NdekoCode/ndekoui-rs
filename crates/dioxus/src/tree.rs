//! The headless tree: headless-tree's `useTree`, with its synchronous data
//! loader and its core hotkeys, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::tree::{TreeItemRoot, TreeRoot, use_tree};
//!
//! let tree = use_tree(config);
//! rsx! {
//!     TreeRoot { tree, aria_label: "Files",
//!         for item in tree.items() {
//!             TreeItemRoot { key: "{item.id()}", item: item.clone(), "{item.name()}" }
//!         }
//!     }
//! }
//! ```
//!
//! The tree moves the page's focus through each row's `MountedData`, and
//! follows the keys released anywhere on the page through a page script, so
//! it behaves the same on web, desktop and mobile.

use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_core::composite::{Modifiers, item_tab_index};
pub use ndekoui_core::tree::{ItemMeta, TreeState};
use ndekoui_core::tree::{KeyInput, PressedKeys, TreeHotkey, TreeRows, TreeSource, is_folder};
use serde::Deserialize;

use crate::time::wait_ms;

const TREE: &str = "tree";
const TREE_ITEM: &str = "treeitem";
const BUTTON: &str = "button";
const FALSE: &str = "false";
const TRUE: &str = "true";

/// How long headless-tree's `updateDomFocus` waits before it moves the
/// page's focus, in milliseconds: a timer, then the first tick of a 20 ms
/// poll.
const DOM_FOCUS_DELAY_MS: u64 = 20;

/// Sends each key released anywhere on the page, and the window's return of
/// the focus, until Rust sends anything, then stops listening.
const FOLLOW_PAGE_KEYS: &str = r#"
const onKeyUp = (event) => {
  dioxus.send({ code: event.code, key: event.key, reset: false });
};
const onFocus = () => {
  dioxus.send({ code: "", key: "", reset: true });
};
document.addEventListener("keyup", onKeyUp);
window.addEventListener("focus", onFocus);
await dioxus.recv();
document.removeEventListener("keyup", onKeyUp);
window.removeEventListener("focus", onFocus);
"#;

/// What the page script sends: a key released, or the window's focus.
#[derive(Deserialize)]
struct PageKey {
    code: String,
    key: String,
    reset: bool,
}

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
#[derive(Clone, Copy, PartialEq)]
pub struct TreeInstance {
    state: Signal<TreeState>,
    rows: Memo<TreeRows>,
    data: CopyValue<TreeData>,
    elements: CopyValue<HashMap<String, Rc<MountedData>>>,
    keys: CopyValue<PressedKeys>,
}

/// headless-tree's `useTree`: a tree of the items `config` reads, taken
/// when the component is first drawn. Its rows are built during that first
/// render, so the server render has them.
pub fn use_tree<T: 'static>(config: TreeConfig<T>) -> TreeInstance {
    let initial_state = config.initial_state.clone();
    let data = use_hook(move || {
        let tree_data = TreeData::from_config(config);
        CopyValue::new(tree_data)
    });
    let state = use_signal(move || initial_state);
    let rows = use_memo(move || {
        let current = state.read();
        data.read().rows(&current)
    });
    let elements = use_hook(|| CopyValue::new(HashMap::new()));
    let keys = use_hook(|| CopyValue::new(PressedKeys::default()));
    TreeInstance {
        state,
        rows,
        data,
        elements,
        keys,
    }
}

impl TreeInstance {
    /// The rows the tree draws, in order, followed as folders open and
    /// close: `getItems`.
    pub fn items(&self) -> Vec<TreeItemInstance> {
        let tree = *self;
        let rows = self.rows.read();
        let metas = rows.rows();
        let ids = metas.iter().map(|meta| meta.item_id.as_str());
        ids.map(|item_id| TreeItemInstance::new(tree, item_id))
            .collect()
    }

    /// The tree's state, followed as it changes: `getState`.
    pub fn state(&self) -> TreeState {
        self.state.cloned()
    }

    /// What the tree does with a `keydown` from inside it. Dioxus does not
    /// say which element the event comes from, so the tree reads it as
    /// coming from a row, never from an `<input>`.
    pub fn on_key_down(&self, event: &KeyboardEvent) {
        let code = event.code().to_string();
        let key = event.key().to_string();
        let input = KeyInput {
            code: &code,
            key: &key,
            is_input_focused: false,
        };
        let mut keys = self.keys;
        let found = keys.write().key_down(input);
        let Some(hotkey) = found else {
            return;
        };
        if hotkey.prevents_default() {
            event.prevent_default();
        }
        self.run(hotkey);
    }

    fn on_page_key(&self, page_key: PageKey) {
        let mut keys = self.keys;
        let Ok(mut held) = keys.try_write() else {
            return;
        };
        if page_key.reset {
            held.clear();
            return;
        }
        held.key_up(&page_key.code, &page_key.key);
    }

    fn run(&self, hotkey: TreeHotkey) {
        let rows = self.rows.peek().clone();
        let data = self.data;
        let is_folder = move |item_id: &str| data.read().is_folder(item_id);
        let mut state = self.state;
        let outcome = state.write().run_hotkey(hotkey, &rows, &is_folder);
        if outcome.moves_focus {
            self.update_dom_focus();
        }
    }

    /// Moves the page's focus to the focused row's element after a short
    /// wait, or to the first row when that one has none: `updateDomFocus`.
    fn update_dom_focus(&self) {
        let tree = *self;
        spawn(async move {
            wait_ms(DOM_FOCUS_DELAY_MS).await;
            tree.focus_element().await;
        });
    }

    async fn focus_element(&self) {
        let Ok(state) = self.state.try_peek() else {
            return;
        };
        let state = state.clone();
        let Ok(rows) = self.rows.try_peek() else {
            return;
        };
        let rows = rows.clone();
        let focused = focused_id_of(&state, &rows);
        let element = focused.and_then(|item_id| self.element_of(&item_id));
        if let Some(element) = element {
            let _ = element.set_focus(true).await;
            return;
        }
        let mut tree_state = self.state;
        if let Ok(mut writable) = tree_state.try_write() {
            writable.focus_first(&rows);
        }
        let first = rows.first();
        let first_element = first.and_then(|meta| self.element_of(&meta.item_id));
        if let Some(element) = first_element {
            let _ = element.set_focus(true).await;
        }
    }

    fn element_of(&self, item_id: &str) -> Option<Rc<MountedData>> {
        let elements = self.elements.try_read().ok()?;
        let element = elements.get(item_id)?;
        Some(element.clone())
    }

    fn is_folder(&self, item_id: &str) -> bool {
        self.data.read().is_folder(item_id)
    }

    fn name_of(&self, item_id: &str) -> String {
        let data = self.data.read();
        (data.name_of)(item_id)
    }
}

fn focused_id_of(state: &TreeState, rows: &TreeRows) -> Option<String> {
    if let Some(focused) = &state.focused_item {
        return Some(focused.clone());
    }
    let first = rows.first()?;
    Some(first.item_id.clone())
}

/// One row of a tree: headless-tree's `ItemInstance`.
#[derive(Clone, PartialEq)]
pub struct TreeItemInstance {
    tree: TreeInstance,
    id: String,
}

impl TreeItemInstance {
    fn new(tree: TreeInstance, item_id: &str) -> Self {
        Self {
            tree,
            id: item_id.to_string(),
        }
    }

    /// The item's id: `getId`.
    pub fn id(&self) -> String {
        self.id.clone()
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
        let state = self.tree.state.read();
        state.is_expanded(&self.id)
    }

    /// Whether the item holds the tree's focus, followed as it changes:
    /// `isFocused`.
    pub fn is_focused(&self) -> bool {
        let Some(meta) = self.meta() else {
            return false;
        };
        let state = self.tree.state.read();
        state.is_focused(&meta)
    }

    /// Where the row sits, followed as it changes: `getItemMeta`. It is
    /// `None` once the row is no longer drawn.
    pub fn meta(&self) -> Option<ItemMeta> {
        let rows = self.tree.rows.read();
        let meta = rows.meta_of(&self.id)?;
        Some(meta.clone())
    }

    /// Gives the item the tree's focus: `setFocused`.
    pub fn set_focused(&self) {
        let mut state = self.tree.state;
        state.write().set_focused(&self.id);
    }

    /// Opens the item, when it is a folder: `expand`.
    pub fn expand(&self) {
        let is_folder = self.is_folder();
        let mut state = self.tree.state;
        state.write().expand(&self.id, is_folder);
    }

    /// Closes the item, when it is a folder: `collapse`.
    pub fn collapse(&self) {
        let is_folder = self.is_folder();
        let mut state = self.tree.state;
        state.write().collapse(&self.id, is_folder);
    }

    /// What a click on the row does: it takes the focus, runs the tree's
    /// primary action, and a folder opens or closes unless Control, Shift
    /// or Meta is held.
    pub fn on_click(&self, event: &MouseEvent) {
        self.set_focused();
        self.run_primary_action();
        let held = event.modifiers();
        let modifiers = Modifiers {
            shift: held.shift(),
            control: held.ctrl(),
            alt: held.alt(),
            meta: held.meta(),
        };
        let is_folder = self.is_folder();
        let mut state = self.tree.state;
        state.write().click(&self.id, is_folder, modifiers);
    }

    fn run_primary_action(&self) {
        let action = self.tree.data.read().on_primary_action.clone();
        let Some(action) = action else {
            return;
        };
        action(self.clone());
    }

    /// Keeps the row's element, so the tree can move the page's focus to
    /// it. The row's `onmounted` hands it over.
    pub fn register(&self, element: Rc<MountedData>) {
        let mut elements = self.tree.elements;
        elements.write().insert(self.id.clone(), element);
    }

    /// Forgets the row's element, once the row is no longer drawn.
    pub fn unregister(&self) {
        let mut elements = self.tree.elements;
        let Ok(mut writable) = elements.try_write() else {
            return;
        };
        writable.remove(&self.id);
    }
}

/// The tree's container, with headless-tree's `getContainerProps`: the
/// `tree` role, its label, and the tree's hotkeys on every key pressed
/// inside it. Other attributes reach it through `attributes`.
#[component]
pub fn TreeRoot(
    /// The tree it draws.
    tree: TreeInstance,
    /// `aria-label`, empty when none is given, as headless-tree writes it.
    #[props(into)]
    aria_label: Option<String>,
    /// The classes of the container.
    #[props(into)]
    class: Option<String>,
    /// The inline style of the container.
    #[props(into)]
    style: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let label = aria_label.unwrap_or_default();
    let mut script = use_signal(|| None::<document::Eval>);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let is_open = script.peek().is_some();
        if is_open {
            return;
        }
        let page = document::eval(FOLLOW_PAGE_KEYS);
        script.set(Some(page));
        spawn(follow_page_keys(tree, page));
    });
    use_drop(move || {
        let Ok(page) = script.try_peek() else {
            return;
        };
        let Some(page) = *page else {
            return;
        };
        let _ = page.send(true);
    });

    rsx! {
        div {
            role: TREE,
            "aria-label": label,
            class,
            style,
            onkeydown: move |event| tree.on_key_down(&event),
            ..attributes,
            {children}
        }
    }
}

/// Reads the page script's keys for as long as the tree lives.
async fn follow_page_keys(tree: TreeInstance, mut page: document::Eval) {
    loop {
        let received = page.recv::<PageKey>().await;
        match received {
            Ok(page_key) => tree.on_page_key(page_key),
            Err(document::EvalError::Finished | document::EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// A row's element, with headless-tree's `getProps`: a `<button>` with the
/// `treeitem` role, its place in the tree, the roving `tabindex` and the
/// click that focuses it and opens or closes a folder. Other attributes
/// reach it through `attributes`.
#[component]
pub fn TreeItemRoot(
    /// The row it draws.
    item: TreeItemInstance,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    /// The inline style of the element.
    #[props(into)]
    style: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let name = item.name();
    let is_folder = item.is_folder();
    let meta = item.meta();
    let set_size = meta.as_ref().map(|meta| meta.set_size);
    let pos_in_set = meta.as_ref().map(|meta| meta.pos_in_set + 1);
    let level = meta.as_ref().map(|meta| meta.level + 1);
    let is_expanded = item.is_expanded();
    let expanded = expanded_value(is_folder, is_expanded);
    let is_focused = item.is_focused();
    let tab_index = item_tab_index(is_focused);
    let clicked = item.clone();
    let mounted = item.clone();
    let dropped = item.clone();
    use_drop(move || dropped.unregister());

    rsx! {
        button {
            r#type: BUTTON,
            role: TREE_ITEM,
            "aria-setsize": set_size,
            "aria-posinset": pos_in_set,
            "aria-selected": FALSE,
            "aria-label": name,
            "aria-level": level,
            "aria-expanded": expanded,
            tabindex: tab_index,
            class,
            style,
            onclick: move |event| clicked.on_click(&event),
            onmounted: move |event| mounted.register(event.data()),
            ..attributes,
            {children}
        }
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
