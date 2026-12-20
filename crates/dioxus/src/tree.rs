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
pub use ndekoui_core::composite::Modifiers;
use ndekoui_core::composite::item_tab_index;
use ndekoui_core::motion::PageBox;
pub use ndekoui_core::tree::{ItemMeta, TreeState};
use ndekoui_core::tree::{KeyInput, PressedKeys, TreeRows, TreeSource, is_folder};
pub use ndekoui_core::tree_features::{AssistiveDndState, CheckedState, DragPlace, DragTarget};
use ndekoui_core::tree_features::{
    DRAG_LEAVE_DELAY_MS, DragMemo, DragPointer, DragScene, DroppedRows, FeatureHotkey, FeatureSet,
    HotkeySpec, OPEN_ON_DROP_DELAY_MS, Placement, find_hotkey, hotkeys_of,
};
use serde::Deserialize;

use crate::time::{now_ms, wait_ms};

const TREE: &str = "tree";
const TREE_ITEM: &str = "treeitem";
const BUTTON: &str = "button";
const FALSE: &str = "false";
const TRUE: &str = "true";
/// What the container of a tree with drag and drop adds to its style, so
/// the line between rows is drawn inside it.
const RELATIVE: &str = "position:relative";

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

/// A hotkey of the tree's config: an entry of `hotkeys` in `useTree`'s
/// config.
pub struct CustomHotkey {
    /// The keys, joined by `+`, as headless-tree writes them.
    pub hotkey: &'static str,
    /// What the hotkey does.
    pub handler: Rc<dyn Fn(TreeInstance)>,
}

/// What a click on a row does in place of headless-tree's own, as a
/// feature whose `getProps` sets `onClick`.
pub type ItemClick = Rc<dyn Fn(TreeItemInstance, Modifiers)>;

/// What a row does on a gesture the tree leaves free, such as a double
/// click.
pub type ItemAction = Rc<dyn Fn(TreeItemInstance)>;

/// The features a tree turns on beside the tree itself, with their config.
#[derive(Default)]
pub struct TreeFeatures {
    /// headless-tree's `selectionFeature`: a click and its hotkeys select
    /// rows, and each row tells whether it is selected.
    pub selection: bool,
    /// headless-tree's `expandAllFeature`: its hotkeys open or close the
    /// selected folders with every folder below them.
    pub expand_all: bool,
    /// `canCheckFolders` of the checkboxes feature: a folder is checked
    /// itself, beside the items below it.
    pub can_check_folders: bool,
    /// The config's own hotkeys, tried after the features' ones: `hotkeys`.
    pub hotkeys: Vec<CustomHotkey>,
    /// A click on a row, in place of the tree's and the selection's.
    pub on_click: Option<ItemClick>,
    /// A double click on a row.
    pub on_double_click: Option<ItemAction>,
    /// headless-tree's `searchFeature`: typing on a row opens a search,
    /// and each row tells whether its name holds the text searched.
    pub search: bool,
    /// Runs with the tree when typing on a row opens the search:
    /// `onOpenSearch`.
    pub on_open_search: Option<Rc<dyn Fn(TreeInstance)>>,
    /// headless-tree's `renamingFeature`: F2 renames the focused row.
    pub renaming: bool,
    /// Takes a row and the name typed for it, once Enter ends the
    /// renaming: `onRename`.
    pub on_rename: Option<Rc<dyn Fn(TreeItemInstance, String)>>,
    /// headless-tree's `dragAndDropFeature` with its
    /// `keyboardDragAndDropFeature`, and their config.
    pub drag_and_drop: Option<DragAndDrop>,
}

/// The config of drag and drop: rows drag with the pointer, or with
/// Control+Shift+D, then the arrows, Enter to drop and Escape to cancel.
pub struct DragAndDrop {
    /// `canReorder`: rows land between other rows, not only inside
    /// folders.
    pub can_reorder: bool,
    /// `indent`: how far right a level moves a row, in pixels, as the tree
    /// draws it.
    pub indent: f64,
    /// `onDrop`: the rows dragged, in order, and where they land.
    pub on_drop: Rc<dyn Fn(Vec<TreeItemInstance>, DragTarget)>,
    /// `onStartKeyboardDrag`: runs when a drag from the keyboard starts.
    pub on_start_keyboard_drag: Option<Rc<dyn Fn()>>,
}

/// The boxes a drag reads: Dioxus measures an element only in a task, so
/// the rows are measured as a drag starts and as the pointer moves over
/// them, and a `dragover` reads the last boxes.
#[derive(Clone, Default)]
struct DragBoxes {
    rows: HashMap<String, PageBox>,
    tree: Option<PageBox>,
}

/// The element a row draws: a `<button>`, unless `render` gives another.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum TreeItemElement {
    /// A `<button type="button">`.
    #[default]
    Button,
    /// An `<a>` to this `href`.
    Link(String),
    /// A plain `<div>`, as a row whose name is being typed.
    Div,
}

/// The config without its item type: what the tree reads of its data, and
/// its features.
struct TreeData {
    root_item_id: String,
    name_of: Rc<dyn Fn(&str) -> String>,
    folder_of: Rc<dyn Fn(&str) -> bool>,
    children_of: ChildrenReader,
    on_primary_action: Option<Rc<dyn Fn(TreeItemInstance)>>,
    selection: bool,
    can_check_folders: bool,
    hotkeys: Vec<HotkeySpec>,
    hotkey_handlers: Vec<Rc<dyn Fn(TreeInstance)>>,
    on_click: Option<ItemClick>,
    on_double_click: Option<ItemAction>,
    search: bool,
    on_open_search: Option<Rc<dyn Fn(TreeInstance)>>,
    on_rename: Option<Rc<dyn Fn(TreeItemInstance, String)>>,
    drag: Option<DragAndDrop>,
}

impl TreeSource for TreeData {
    fn children_of(&self, item_id: &str) -> Vec<String> {
        (self.children_of)(item_id)
    }

    fn is_item_folder(&self, item_id: &str) -> bool {
        (self.folder_of)(item_id)
    }

    fn name_of(&self, item_id: &str) -> String {
        (self.name_of)(item_id)
    }
}

impl TreeData {
    fn from_config<T: 'static>(config: TreeConfig<T>, features: TreeFeatures) -> Self {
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
        let feature_set = FeatureSet {
            selection: features.selection,
            expand_all: features.expand_all,
            search: features.search,
            renaming: features.renaming,
            drag_and_drop: features.drag_and_drop.is_some(),
        };
        let custom = features.hotkeys.iter().map(|custom| custom.hotkey);
        let custom_keys: Vec<&'static str> = custom.collect();
        let hotkeys = hotkeys_of(feature_set, &custom_keys);
        let handlers = features.hotkeys.into_iter().map(|custom| custom.handler);
        Self {
            root_item_id: config.root_item_id,
            name_of: Rc::new(name_of),
            folder_of: Rc::new(folder_of),
            children_of: config.data_loader.get_children,
            on_primary_action: config.on_primary_action,
            selection: features.selection,
            can_check_folders: features.can_check_folders,
            hotkeys,
            hotkey_handlers: handlers.collect(),
            on_click: features.on_click,
            on_double_click: features.on_double_click,
            search: features.search,
            on_open_search: features.on_open_search,
            on_rename: features.on_rename,
            drag: features.drag_and_drop,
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
    anchor: CopyValue<Option<String>>,
    search_input: CopyValue<Option<Rc<MountedData>>>,
    drag_memo: CopyValue<DragMemo>,
    boxes: Signal<DragBoxes>,
    root: CopyValue<Option<Rc<MountedData>>>,
}

/// headless-tree's `useTree`: a tree of the items `config` reads, taken
/// when the component is first drawn. Its rows are built during that first
/// render, so the server render has them.
pub fn use_tree<T: 'static>(config: TreeConfig<T>) -> TreeInstance {
    use_tree_with(config, TreeFeatures::default())
}

/// headless-tree's `useTree` with `features` turned on beside the tree,
/// both taken when the component is first drawn.
pub fn use_tree_with<T: 'static>(config: TreeConfig<T>, features: TreeFeatures) -> TreeInstance {
    let initial_state = config.initial_state.clone();
    let data = use_hook(move || {
        let tree_data = TreeData::from_config(config, features);
        CopyValue::new(tree_data)
    });
    let state = use_signal(move || initial_state);
    let rows = use_memo(move || {
        let current = state.read();
        data.read().rows(&current)
    });
    let elements = use_hook(|| CopyValue::new(HashMap::new()));
    let keys = use_hook(|| CopyValue::new(PressedKeys::default()));
    let anchor = use_hook(|| CopyValue::new(None));
    let search_input = use_hook(|| CopyValue::new(None));
    let drag_memo = use_hook(|| CopyValue::new(DragMemo::default()));
    let boxes = use_signal(DragBoxes::default);
    let root = use_hook(|| CopyValue::new(None));
    TreeInstance {
        state,
        rows,
        data,
        elements,
        keys,
        anchor,
        search_input,
        drag_memo,
        boxes,
        root,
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
    /// coming from the rename field while a row is renamed, and from a row
    /// otherwise.
    pub fn on_key_down(&self, event: &KeyboardEvent) {
        let is_renaming = self.state.peek().renaming_item.is_some();
        self.dispatch_key_down(event, is_renaming);
    }

    /// What the tree does with a `keydown` in its search field, which
    /// takes the tree's hotkeys as headless-tree's search input does.
    pub fn on_search_key_down(&self, event: &KeyboardEvent) {
        self.dispatch_key_down(event, true);
    }

    fn dispatch_key_down(&self, event: &KeyboardEvent, is_input_focused: bool) {
        let code = event.code().to_string();
        let key = event.key().to_string();
        let input = KeyInput {
            code: &code,
            key: &key,
            is_input_focused,
        };
        let mut keys = self.keys;
        let press = keys.write().press(input);
        let state = self.state.peek().clone();
        let data = self.data.read();
        let found = find_hotkey(&press, &data.hotkeys, is_input_focused, &state);
        drop(data);
        let Some(spec) = found else {
            return;
        };
        if spec.prevents_default {
            event.prevent_default();
        }
        let opens_search = spec.name == FeatureHotkey::OpenSearch;
        let completes_drag = spec.name == FeatureHotkey::CompleteDrag;
        let keeps_event = opens_search || completes_drag;
        if keeps_event {
            event.stop_propagation();
        }
        self.run(spec.name, &key);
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

    fn run(&self, hotkey: FeatureHotkey, key: &str) {
        match hotkey {
            FeatureHotkey::Custom(index) => self.run_custom(index),
            FeatureHotkey::OpenSearch => self.open_search(key),
            FeatureHotkey::CompleteRenaming => self.complete_renaming(),
            FeatureHotkey::StartDrag => self.start_keyboard_drag(),
            FeatureHotkey::DragUp => self.move_drag(true),
            FeatureHotkey::DragDown => self.move_drag(false),
            FeatureHotkey::CompleteDrag => self.complete_keyboard_drag(),
            _ => self.run_feature(hotkey),
        }
    }

    fn run_feature(&self, hotkey: FeatureHotkey) {
        let rows = self.rows.peek().clone();
        let data = self.data.read();
        let mut state = self.state;
        let outcome = state
            .write()
            .run_feature_hotkey(hotkey, &rows, &*data, &data.root_item_id);
        if outcome.moves_focus {
            self.update_dom_focus();
        }
    }

    fn run_custom(&self, index: usize) {
        let found = self.data.read().hotkey_handlers.get(index).cloned();
        let Some(handler) = found else {
            return;
        };
        handler(*self);
    }

    /// Whether the tree has the selection feature, so its rows tell whether
    /// they are selected.
    pub fn has_selection(&self) -> bool {
        self.data.read().selection
    }

    /// Selects exactly `item_ids`: `setSelectedItems`.
    pub fn set_selected_items(&self, item_ids: Vec<String>) {
        let mut state = self.state;
        state.write().selected_items = item_ids;
    }

    /// Checks exactly `item_ids`: `setCheckedItems`.
    pub fn set_checked_items(&self, item_ids: Vec<String>) {
        let mut state = self.state;
        state.write().checked_items = item_ids;
    }

    /// The item that holds the focus, drawn or not, else the first row:
    /// `getFocusedItem`.
    pub fn focused_item(&self) -> Option<TreeItemInstance> {
        let state = self.state.peek().clone();
        let rows = self.rows.peek().clone();
        let focused = focused_id_of(&state, &rows)?;
        let item = TreeItemInstance::new(*self, &focused);
        Some(item)
    }

    /// Opens every folder the tree draws, with every folder below them:
    /// `expandAll`.
    pub fn expand_all(&self) {
        let rows = self.rows.peek().clone();
        let data = self.data.read();
        let mut state = self.state;
        state.write().expand_all(&rows, &*data, &data.root_item_id);
    }

    /// Closes every folder: `collapseAll`.
    pub fn collapse_all(&self) {
        let mut state = self.state;
        state.write().collapse_all();
    }

    /// Opens exactly `item_ids`: `setExpandedItems`.
    pub fn set_expanded_items(&self, item_ids: Vec<String>) {
        let mut state = self.state;
        state.write().expanded_items = item_ids;
    }

    /// Whether the tree has the search feature, so its rows tell whether
    /// they match.
    pub fn has_search(&self) -> bool {
        self.data.read().search
    }

    /// The text searched, followed as it changes: `getSearchValue`.
    pub fn search_value(&self) -> String {
        let state = self.state.read();
        state.search_value().to_string()
    }

    /// How many rows hold the text searched, followed as it changes:
    /// `getSearchMatchingItems().length`.
    pub fn search_match_count(&self) -> usize {
        let rows = self.rows.read();
        let state = self.state.read();
        let data = self.data.read();
        let matches = state.search_matches(&rows, &*data);
        matches.len()
    }

    /// `setSearch`: the text searched becomes `search`, and the first row
    /// that holds it takes the focus. The search field's `onChange`.
    pub fn set_search(&self, search: String) {
        self.apply_search(Some(search));
    }

    fn apply_search(&self, search: Option<String>) {
        let rows = self.rows.peek().clone();
        let data = self.data.read();
        let mut state = self.state;
        state.write().set_search(search, &rows, &*data);
    }

    /// `closeSearch`: the search closes, and the page's focus goes back to
    /// the focused row. The search field's `onblur`.
    pub fn close_search(&self) {
        let mut state = self.state;
        state.write().close_search();
        self.update_dom_focus();
    }

    /// Keeps the search field's element, so typing on a row can give it
    /// the page's focus. The field's `onmounted` hands it over.
    pub fn register_search_input(&self, element: Rc<MountedData>) {
        let mut search_input = self.search_input;
        search_input.set(Some(element));
    }

    /// `openSearch`: the search opens with `key`, the config's
    /// `onOpenSearch` runs, then the search field takes the page's focus.
    fn open_search(&self, key: &str) {
        self.apply_search(Some(key.to_string()));
        let on_open = self.data.read().on_open_search.clone();
        if let Some(on_open) = on_open {
            on_open(*self);
        }
        let input = self.search_input.cloned();
        let Some(input) = input else {
            return;
        };
        spawn(async move {
            wait_ms(0).await;
            let _ = input.set_focus(true).await;
        });
    }

    /// The name typed in the rename field, followed as it changes:
    /// `getRenamingValue`.
    pub fn renaming_value(&self) -> String {
        let state = self.state.read();
        state.renaming_value.clone()
    }

    /// Takes what the rename field holds now: its `onChange`.
    pub fn set_renaming_value(&self, value: String) {
        let mut state = self.state;
        state.write().renaming_value = value;
    }

    /// `abortRenaming`: the renaming stops, the name unchanged, and the
    /// page's focus goes back to the focused row. The rename field's
    /// `onblur`.
    pub fn abort_renaming(&self) {
        let mut state = self.state;
        state.write().abort_renaming();
        self.update_dom_focus();
    }

    /// `completeRenaming`: the config's `onRename` takes the row and the
    /// name typed, then the page's focus goes back to the focused row.
    fn complete_renaming(&self) {
        let mut state = self.state;
        let renamed = state.write().complete_renaming();
        let on_rename = self.data.read().on_rename.clone();
        let call = renamed.zip(on_rename);
        if let Some(((item_id, value), on_rename)) = call {
            let item = TreeItemInstance::new(*self, &item_id);
            on_rename(item, value);
        }
        self.update_dom_focus();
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

    /// The row of `item_id`: `getItemInstance`.
    pub fn item(&self, item_id: &str) -> TreeItemInstance {
        TreeItemInstance::new(*self, item_id)
    }

    /// Whether the tree has drag and drop, so its rows drag and tell
    /// whether rows would land in them.
    pub fn has_drag(&self) -> bool {
        self.data.read().drag.is_some()
    }

    /// The inline style of the line between rows where the rows dragged
    /// would land, followed as the drag moves: `getDragLineStyle`.
    pub fn drag_line_style(&self) -> String {
        let state = self.state.read().clone();
        let boxes = self.boxes.read().clone();
        let box_of = |item_id: &str| boxes.rows.get(item_id).copied();
        let style =
            self.with_drag_scene(|scene| scene.drag_line_style(&state, &box_of, boxes.tree));
        style.unwrap_or_default()
    }

    /// Runs `read` on the drag rules of a tree with drag and drop.
    fn with_drag_scene<R>(&self, read: impl FnOnce(&DragScene) -> R) -> Option<R> {
        let rows = self.rows.peek().clone();
        let data = self.data.read();
        let drag = data.drag.as_ref()?;
        let scene = DragScene {
            rows: &rows,
            source: &*data,
            root_item_id: &data.root_item_id,
            can_reorder: drag.can_reorder,
            indent: drag.indent,
        };
        let result = read(&scene);
        Some(result)
    }

    /// Runs `change` on the state, and tells the page only when it changed,
    /// since a drag reports the same place many times a second.
    fn update_if_changed<R>(&self, change: impl FnOnce(&mut TreeState) -> R) -> R {
        let current = self.state.peek().clone();
        let mut next = current.clone();
        let result = change(&mut next);
        let has_changed = next != current;
        if has_changed {
            let mut state = self.state;
            state.set(next);
        }
        result
    }

    /// Keeps the container's element, measured for the line between rows.
    fn register_root(&self, element: Rc<MountedData>) {
        let mut root = self.root;
        root.set(Some(element));
    }

    /// Measures every row and the tree, as a drag starts.
    fn measure_all(&self) {
        let elements = self.elements.peek().clone();
        let root = self.root.peek().clone();
        let mut boxes = self.boxes;
        spawn(async move {
            let mut measured = DragBoxes::default();
            for (item_id, element) in elements {
                let row_box = measured_box(Some(element)).await;
                if let Some(row_box) = row_box {
                    measured.rows.insert(item_id, row_box);
                }
            }
            measured.tree = measured_box(root).await;
            let Ok(mut written) = boxes.try_write() else {
                return;
            };
            *written = measured;
        });
    }

    /// Measures the row of `item_id` and the tree again, as the pointer
    /// moves over the row.
    fn measure_row(&self, item_id: &str) {
        let element = self.element_of(item_id);
        let root = self.root.peek().clone();
        let mut boxes = self.boxes;
        let item_id = item_id.to_string();
        spawn(async move {
            let row_box = measured_box(element).await;
            let tree_box = measured_box(root).await;
            let Ok(mut written) = boxes.try_write() else {
                return;
            };
            if let Some(row_box) = row_box {
                written.rows.insert(item_id, row_box);
            }
            if tree_box.is_some() {
                written.tree = tree_box;
            }
        });
    }

    /// Where the pointer at `x`, `y` is over the row of `item_id`, from the
    /// row's last box.
    fn pointer_over(&self, item_id: &str, x: f64, y: f64) -> DragPointer {
        let boxes = self.boxes.peek();
        let Some(row_box) = boxes.rows.get(item_id) else {
            return DragPointer::AWAY;
        };
        DragPointer::over(*row_box, x, y)
    }

    /// Hands the rows dropped to the config's `onDrop`.
    fn hand_drop(&self, dropped: DroppedRows) {
        let data = self.data.read();
        let on_drop = data.drag.as_ref().map(|drag| drag.on_drop.clone());
        drop(data);
        let Some(on_drop) = on_drop else {
            return;
        };
        let tree = *self;
        let items = dropped
            .item_ids
            .iter()
            .map(|item_id| TreeItemInstance::new(tree, item_id));
        on_drop(items.collect(), dropped.target);
    }

    /// `startDrag`, then the config's `onStartKeyboardDrag`.
    fn start_keyboard_drag(&self) {
        self.with_drag_scene(|scene| {
            self.update_if_changed(|state| state.start_keyboard_drag(scene))
        });
        self.measure_all();
        let data = self.data.read();
        let drag = data.drag.as_ref();
        let on_start = drag.and_then(|drag| drag.on_start_keyboard_drag.clone());
        drop(data);
        if let Some(on_start) = on_start {
            on_start();
        }
    }

    /// `dragUp` and `dragDown`.
    fn move_drag(&self, is_up: bool) {
        self.with_drag_scene(|scene| self.update_if_changed(|state| state.move_drag(scene, is_up)));
    }

    /// `completeDrag`: the rows land through the config's `onDrop`, then
    /// the page's focus goes to the first of them.
    fn complete_keyboard_drag(&self) {
        let completed = self.with_drag_scene(|scene| {
            self.update_if_changed(|state| state.complete_keyboard_drag(scene))
        });
        let Some(dropped) = completed.flatten() else {
            return;
        };
        self.hand_drop(dropped);
        self.update_dom_focus();
    }

    /// The end of `onDragLeave`'s wait.
    fn leave_drag(&self) {
        let is_gone = self.state.try_peek().is_err();
        if is_gone {
            return;
        }
        let mut memo = self.drag_memo.peek().clone();
        let now = now_ms();
        self.update_if_changed(|state| state.drag_leave(&mut memo, now));
        let mut stored = self.drag_memo;
        stored.set(memo);
    }

    /// `onDragOver` on the container: rows may drop on it.
    fn on_container_drag_over(&self, event: &DragEvent) {
        if self.has_drag() {
            event.prevent_default();
        }
    }

    /// `onDrop` on the container, outside every row.
    fn on_container_drop(&self, event: &DragEvent) {
        let mut memo = self.drag_memo.peek().clone();
        let state = self.state.peek().clone();
        let dropped = self.with_drag_scene(|scene| state.drop_on_root(&mut memo, scene));
        let mut stored = self.drag_memo;
        stored.set(memo);
        let Some(dropped) = dropped.flatten() else {
            return;
        };
        event.prevent_default();
        self.hand_drop(dropped);
    }

    /// A `dragend` from a row: the drag is over, dropped or not, as
    /// headless-tree's window listener ends it.
    fn on_drag_end(&self) {
        self.update_if_changed(|state| state.dnd = None);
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

/// An element's box on screen, when the renderer can give it.
async fn measured_box(element: Option<Rc<MountedData>>) -> Option<PageBox> {
    let element = element?;
    let rect = element.get_client_rect().await;
    let rect = rect.ok()?;
    let element_box = PageBox {
        left: rect.min_x(),
        top: rect.min_y(),
        width: rect.width(),
        height: rect.height(),
    };
    Some(element_box)
}

/// The container's style: `position:relative` joins it for a tree with
/// drag and drop, as headless-tree's `getContainerProps` adds it.
fn container_style_of(style: Option<String>, has_drag: bool) -> Option<String> {
    if !has_drag {
        return style;
    }
    let Some(style) = style else {
        return Some(RELATIVE.to_string());
    };
    Some(format!("{style};{RELATIVE}"))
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

    /// The tree the row belongs to: `getTree`.
    pub fn tree(&self) -> TreeInstance {
        self.tree
    }

    /// The item's children, drawn or not: `getChildren`.
    pub fn children(&self) -> Vec<TreeItemInstance> {
        let tree = self.tree;
        let child_ids = (tree.data.read().children_of)(&self.id);
        let children = child_ids
            .iter()
            .map(|child_id| TreeItemInstance::new(tree, child_id));
        children.collect()
    }

    /// Whether the item is selected, followed as it changes: `isSelected`.
    pub fn is_selected(&self) -> bool {
        let state = self.tree.state.read();
        state.is_selected(&self.id)
    }

    /// Selects the item, or takes it out of the selection: `toggleSelect`.
    pub fn toggle_select(&self) {
        let mut state = self.tree.state;
        state.write().toggle_select(&self.id);
    }

    /// Selects the rows from the selection's anchor to the item, the rows
    /// already selected kept when `keeps_others`: `selectUpTo`.
    pub fn select_up_to(&self, keeps_others: bool) {
        let rows = self.tree.rows.peek().clone();
        let mut anchor = self.tree.anchor;
        let mut state = self.tree.state;
        state
            .write()
            .select_up_to(&mut anchor.write(), &self.id, keeps_others, &rows);
    }

    /// The item's checkbox, followed as it changes: `getCheckedState`.
    pub fn checked_state(&self) -> CheckedState {
        let state = self.tree.state.read();
        let data = self.tree.data.read();
        state.checked_state(&*data, &data.root_item_id, &self.id)
    }

    /// Checks the item, or unchecks it when it is checked:
    /// `toggleCheckedState`.
    pub fn toggle_checked_state(&self) {
        let data = self.tree.data.read();
        let mut state = self.tree.state;
        state
            .write()
            .toggle_checked(&*data, &data.root_item_id, &self.id, data.can_check_folders);
    }

    /// Whether the item is open, followed as it changes: `isExpanded`.
    pub fn is_expanded(&self) -> bool {
        let state = self.tree.state.read();
        state.is_expanded(&self.id)
    }

    /// Whether the item's name holds the text searched, followed as it
    /// changes: `isMatchingSearch`.
    pub fn is_matching_search(&self) -> bool {
        let rows = self.tree.rows.read();
        let state = self.tree.state.read();
        let data = self.tree.data.read();
        state.is_matching_search(&self.id, &rows, &*data)
    }

    /// Whether the item is being renamed, followed as it changes:
    /// `isRenaming`.
    pub fn is_renaming(&self) -> bool {
        let state = self.tree.state.read();
        state.is_renaming(&self.id)
    }

    /// Opens the rename field on the item, starting with its name:
    /// `startRenaming`.
    pub fn start_renaming(&self) {
        let name = self.name();
        let mut state = self.tree.state;
        state.write().start_renaming(&self.id, name);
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

    /// What a click on the row does: the selection changes when the tree
    /// selects, then the row takes the focus, runs the tree's primary
    /// action, and a folder opens or closes unless Control, Shift or Meta
    /// is held. A feature's own click runs in their place.
    pub fn on_click(&self, event: &MouseEvent) {
        let held = event.modifiers();
        let modifiers = Modifiers {
            shift: held.shift(),
            control: held.ctrl(),
            alt: held.alt(),
            meta: held.meta(),
        };
        let own_click = self.tree.data.read().on_click.clone();
        if let Some(click) = own_click {
            click(self.clone(), modifiers);
            return;
        }
        let has_selection = self.tree.has_selection();
        if has_selection {
            self.click_selection(modifiers);
        }
        self.set_focused();
        self.primary_action();
        let is_folder = self.is_folder();
        let mut state = self.tree.state;
        state.write().click(&self.id, is_folder, modifiers);
    }

    fn click_selection(&self, modifiers: Modifiers) {
        let rows = self.tree.rows.peek().clone();
        let mut anchor = self.tree.anchor;
        let mut state = self.tree.state;
        state
            .write()
            .click_selection(&mut anchor.write(), &self.id, modifiers, &rows);
    }

    fn on_double_click(&self) {
        let action = self.tree.data.read().on_double_click.clone();
        let Some(action) = action else {
            return;
        };
        action(self.clone());
    }

    /// Whether the rows dragged would land in the item, followed as the
    /// drag moves: `isDragTarget`.
    pub fn is_drag_target(&self) -> bool {
        let state = self.tree.state.read();
        state.is_drag_target(&self.id)
    }

    /// `onDragStart`: the row starts a drag, with the selected rows when
    /// it is one of them.
    fn on_drag_start(&self) {
        let tree = self.tree;
        if !tree.has_drag() {
            return;
        }
        let has_selection = tree.has_selection();
        let rows = tree.rows.peek().clone();
        tree.update_if_changed(|state| state.drag_start(&self.id, has_selection, &rows));
        tree.measure_all();
    }

    /// `onDragOver`: the target follows the pointer, and the drop is let
    /// through where the rows can land.
    fn on_drag_over(&self, event: &DragEvent) {
        let tree = self.tree;
        if !tree.has_drag() {
            return;
        }
        event.stop_propagation();
        let point = event.client_coordinates();
        let x = point.x;
        let y = point.y;
        let pointer_of = move |item_id: &str| tree.pointer_over(item_id, x, y);
        let now = now_ms();
        let mut memo = tree.drag_memo.peek().clone();
        let over = tree.with_drag_scene(|scene| {
            tree.update_if_changed(|state| {
                state.drag_over(&mut memo, scene, &pointer_of, &self.id, now)
            })
        });
        let mut stored = tree.drag_memo;
        stored.set(memo);
        tree.measure_row(&self.id);
        let Some(over) = over else {
            return;
        };
        if over.prevents_default {
            event.prevent_default();
        }
        if over.opens_folder {
            self.open_later();
        }
    }

    /// Opens the folder once the pointer has stayed on it.
    fn open_later(&self) {
        let item = self.clone();
        let memo = self.tree.drag_memo.peek();
        let over = memo.last_over.clone();
        spawn(async move {
            wait_ms(OPEN_ON_DROP_DELAY_MS).await;
            item.open_if_still_over(over);
        });
    }

    fn open_if_still_over(&self, over: Option<(String, Placement)>) {
        let Ok(memo) = self.tree.drag_memo.try_peek() else {
            return;
        };
        let is_same_place = memo.last_over == over;
        let is_still_over = is_same_place && memo.allows_drop;
        drop(memo);
        if is_still_over {
            self.expand();
        }
    }

    /// `onDragLeave`: the target goes after a short wait, unless the
    /// pointer reaches another row meanwhile.
    fn on_drag_leave(&self) {
        let tree = self.tree;
        if !tree.has_drag() {
            return;
        }
        spawn(async move {
            wait_ms(DRAG_LEAVE_DELAY_MS).await;
            tree.leave_drag();
        });
    }

    /// `onDrop`: the rows dragged land through the config's `onDrop`, and
    /// the page's focus goes to the first of them.
    fn on_drop(&self, event: &DragEvent) {
        let tree = self.tree;
        if !tree.has_drag() {
            return;
        }
        event.stop_propagation();
        let point = event.client_coordinates();
        let x = point.x;
        let y = point.y;
        let pointer_of = move |item_id: &str| tree.pointer_over(item_id, x, y);
        let mut memo = tree.drag_memo.peek().clone();
        let dropped = tree.with_drag_scene(|scene| {
            tree.update_if_changed(|state| state.drop_on(&mut memo, scene, &pointer_of, &self.id))
        });
        let mut stored = tree.drag_memo;
        stored.set(memo);
        let Some(dropped) = dropped.flatten() else {
            return;
        };
        event.prevent_default();
        tree.hand_drop(dropped);
        tree.update_dom_focus();
    }

    /// Runs the tree's primary action on the item: `primaryAction`.
    pub fn primary_action(&self) {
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
    let has_drag = tree.has_drag();
    let container_style = container_style_of(style, has_drag);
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
            style: container_style,
            onkeydown: move |event| tree.on_key_down(&event),
            ondragover: move |event| tree.on_container_drag_over(&event),
            ondrop: move |event| tree.on_container_drop(&event),
            ondragend: move |_| tree.on_drag_end(),
            onmounted: move |event| tree.register_root(event.data()),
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

/// A row's element, with headless-tree's `getProps`: a `<button>`, or the
/// element `element` names, with the `treeitem` role, its place in the
/// tree, the roving `tabindex` and the click that focuses it and opens or
/// closes a folder. Other attributes reach it through `attributes`.
#[component]
pub fn TreeItemRoot(
    /// The row it draws.
    item: TreeItemInstance,
    /// The element it draws: a `<button>` unless another is given.
    #[props(default)]
    element: TreeItemElement,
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
    let is_selected = item.is_selected();
    let selected = bool_text(is_selected);
    let clicked = item.clone();
    let double_clicked = item.clone();
    let mounted = item.clone();
    let has_drag = item.tree().has_drag();
    let draggable = has_drag.then_some(TRUE);
    let drag_started = item.clone();
    let dragged_over = item.clone();
    let drag_left = item.clone();
    let dropped_on = item.clone();
    let dropped = item.clone();
    use_drop(move || dropped.unregister());

    match element {
        TreeItemElement::Button => rsx! {
            button {
                r#type: BUTTON,
                role: TREE_ITEM,
                "aria-setsize": set_size,
                "aria-posinset": pos_in_set,
                "aria-selected": selected,
                "aria-label": name,
                "aria-level": level,
                "aria-expanded": expanded,
                tabindex: tab_index,
                class,
                style,
                draggable,
                onclick: move |event| clicked.on_click(&event),
                ondoubleclick: move |_| double_clicked.on_double_click(),
                onmounted: move |event| mounted.register(event.data()),
                ondragstart: move |_| drag_started.on_drag_start(),
                ondragenter: move |event: DragEvent| {
                    if has_drag {
                        event.prevent_default();
                    }
                },
                ondragover: move |event| dragged_over.on_drag_over(&event),
                ondragleave: move |_| drag_left.on_drag_leave(),
                ondrop: move |event| dropped_on.on_drop(&event),
                ..attributes,
                {children}
            }
        },
        TreeItemElement::Link(href) => rsx! {
            a {
                href,
                role: TREE_ITEM,
                "aria-setsize": set_size,
                "aria-posinset": pos_in_set,
                "aria-selected": selected,
                "aria-label": name,
                "aria-level": level,
                "aria-expanded": expanded,
                tabindex: tab_index,
                class,
                style,
                draggable,
                onclick: move |event| clicked.on_click(&event),
                ondoubleclick: move |_| double_clicked.on_double_click(),
                onmounted: move |event| mounted.register(event.data()),
                ondragstart: move |_| drag_started.on_drag_start(),
                ondragenter: move |event: DragEvent| {
                    if has_drag {
                        event.prevent_default();
                    }
                },
                ondragover: move |event| dragged_over.on_drag_over(&event),
                ondragleave: move |_| drag_left.on_drag_leave(),
                ondrop: move |event| dropped_on.on_drop(&event),
                ..attributes,
                {children}
            }
        },
        TreeItemElement::Div => rsx! {
            div {
                role: TREE_ITEM,
                "aria-setsize": set_size,
                "aria-posinset": pos_in_set,
                "aria-selected": selected,
                "aria-label": name,
                "aria-level": level,
                "aria-expanded": expanded,
                tabindex: tab_index,
                class,
                style,
                draggable,
                onclick: move |event| clicked.on_click(&event),
                ondoubleclick: move |_| double_clicked.on_double_click(),
                onmounted: move |event| mounted.register(event.data()),
                ondragstart: move |_| drag_started.on_drag_start(),
                ondragenter: move |event: DragEvent| {
                    if has_drag {
                        event.prevent_default();
                    }
                },
                ondragover: move |event| dragged_over.on_drag_over(&event),
                ondragleave: move |_| drag_left.on_drag_leave(),
                ondrop: move |event| dropped_on.on_drop(&event),
                ..attributes,
                {children}
            }
        },
    }
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return TRUE;
    }
    FALSE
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
