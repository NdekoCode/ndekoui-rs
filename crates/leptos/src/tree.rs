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

use leptos::either::EitherOf3;
use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::html::attribute::custom::custom_attribute;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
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
/// What the container of a tree with drag and drop adds to its style, so
/// the line between rows is drawn inside it.
const RELATIVE: &str = "position:relative";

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
#[derive(Clone, Copy)]
pub struct TreeInstance {
    state: RwSignal<TreeState>,
    rows: Memo<TreeRows>,
    data: StoredValue<TreeData, LocalStorage>,
    elements: StoredValue<HashMap<String, HtmlElement>, LocalStorage>,
    keys: StoredValue<PressedKeys>,
    anchor: StoredValue<Option<String>>,
    search_input: NodeRef<leptos::html::Input>,
    drag_memo: StoredValue<DragMemo>,
    root: NodeRef<leptos::html::Div>,
}

/// headless-tree's `useTree`: a tree of the items `config` reads. Its rows
/// are built while the component is first drawn, so the server render has
/// them.
pub fn use_tree<T: 'static>(config: TreeConfig<T>) -> TreeInstance {
    use_tree_with(config, TreeFeatures::default())
}

/// headless-tree's `useTree` with `features` turned on beside the tree.
pub fn use_tree_with<T: 'static>(config: TreeConfig<T>, features: TreeFeatures) -> TreeInstance {
    let initial_state = config.initial_state.clone();
    let tree_data = TreeData::from_config(config, features);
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
        anchor: StoredValue::new(None),
        search_input: NodeRef::new(),
        drag_memo: StoredValue::new(DragMemo::default()),
        root: NodeRef::new(),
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
        let target = event.target();
        let is_input_focused = is_input(target);
        self.dispatch_key_down(event, is_input_focused);
    }

    /// What the tree does with a `keydown` in its search field, which
    /// takes the tree's hotkeys as headless-tree's search input does.
    pub fn on_search_key_down(&self, event: &KeyboardEvent) {
        self.dispatch_key_down(event, true);
    }

    fn dispatch_key_down(&self, event: &KeyboardEvent, is_input_focused: bool) {
        let code = event.code();
        let key = event.key();
        let input = KeyInput {
            code: &code,
            key: &key,
            is_input_focused,
        };
        let pressed = self.keys.try_update_value(|keys| keys.press(input));
        let Some(press) = pressed else {
            return;
        };
        let Some(state) = self.state.try_get_untracked() else {
            return;
        };
        let found = self
            .data
            .with_value(|data| find_hotkey(&press, &data.hotkeys, is_input_focused, &state));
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
        let rows = self.rows.get_untracked();
        let data = self.data;
        let ran = self.state.try_update(|state| {
            data.with_value(|data| {
                state.run_feature_hotkey(hotkey, &rows, data, &data.root_item_id)
            })
        });
        let Some(outcome) = ran else {
            return;
        };
        if outcome.moves_focus {
            self.update_dom_focus();
        }
    }

    fn run_custom(&self, index: usize) {
        let found = self
            .data
            .with_value(|data| data.hotkey_handlers.get(index).cloned());
        let Some(handler) = found else {
            return;
        };
        handler(*self);
    }

    /// Whether the tree has the selection feature, so its rows tell whether
    /// they are selected.
    pub fn has_selection(&self) -> bool {
        self.data.with_value(|data| data.selection)
    }

    /// Selects exactly `item_ids`: `setSelectedItems`.
    pub fn set_selected_items(&self, item_ids: Vec<String>) {
        self.state.update(|state| state.selected_items = item_ids);
    }

    /// Checks exactly `item_ids`: `setCheckedItems`.
    pub fn set_checked_items(&self, item_ids: Vec<String>) {
        self.state.update(|state| state.checked_items = item_ids);
    }

    /// The item that holds the focus, drawn or not, else the first row:
    /// `getFocusedItem`.
    pub fn focused_item(&self) -> Option<TreeItemInstance> {
        let state = self.state.get_untracked();
        let rows = self.rows.get_untracked();
        let focused = focused_id_of(&state, &rows)?;
        let item = TreeItemInstance::new(*self, &focused);
        Some(item)
    }

    /// Opens every folder the tree draws, with every folder below them:
    /// `expandAll`.
    pub fn expand_all(&self) {
        let rows = self.rows.get_untracked();
        let data = self.data;
        self.state.update(|state| {
            data.with_value(|data| state.expand_all(&rows, data, &data.root_item_id));
        });
    }

    /// Closes every folder: `collapseAll`.
    pub fn collapse_all(&self) {
        self.state.update(TreeState::collapse_all);
    }

    /// Opens exactly `item_ids`: `setExpandedItems`.
    pub fn set_expanded_items(&self, item_ids: Vec<String>) {
        self.state.update(|state| state.expanded_items = item_ids);
    }

    /// Whether the tree has the search feature, so its rows tell whether
    /// they match.
    pub fn has_search(&self) -> bool {
        self.data.with_value(|data| data.search)
    }

    /// The text searched, followed as it changes: `getSearchValue`.
    pub fn search_value(&self) -> String {
        self.state.with(|state| state.search_value().to_string())
    }

    /// How many rows hold the text searched, followed as it changes:
    /// `getSearchMatchingItems().length`.
    pub fn search_match_count(&self) -> usize {
        let rows = self.rows.get();
        let data = self.data;
        self.state.with(|state| {
            let matches = data.with_value(|data| state.search_matches(&rows, data));
            matches.len()
        })
    }

    /// `setSearch`: the text searched becomes `search`, and the first row
    /// that holds it takes the focus. The search field's `onChange`.
    pub fn set_search(&self, search: String) {
        self.apply_search(Some(search));
    }

    fn apply_search(&self, search: Option<String>) {
        let rows = self.rows.get_untracked();
        let data = self.data;
        self.state.update(|state| {
            data.with_value(|data| state.set_search(search, &rows, data));
        });
    }

    /// `closeSearch`: the search closes, and the page's focus goes back to
    /// the focused row. The search field's `onBlur`.
    pub fn close_search(&self) {
        self.state.update(|state| {
            state.close_search();
        });
        self.update_dom_focus();
    }

    /// What the search field's `node_ref` takes, so typing on a row can
    /// give it the page's focus.
    pub fn search_input(&self) -> NodeRef<leptos::html::Input> {
        self.search_input
    }

    /// `openSearch`: the search opens with `key`, the config's
    /// `onOpenSearch` runs, then the search field takes the page's focus.
    fn open_search(&self, key: &str) {
        self.apply_search(Some(key.to_string()));
        let on_open = self.data.with_value(|data| data.on_open_search.clone());
        if let Some(on_open) = on_open {
            on_open(*self);
        }
        let input = self.search_input;
        set_timeout(move || focus_input(input), Duration::ZERO);
    }

    /// The name typed in the rename field, followed as it changes:
    /// `getRenamingValue`.
    pub fn renaming_value(&self) -> String {
        self.state.with(|state| state.renaming_value.clone())
    }

    /// Takes what the rename field holds now: its `onChange`.
    pub fn set_renaming_value(&self, value: String) {
        self.state.update(|state| state.renaming_value = value);
    }

    /// `abortRenaming`: the renaming stops, the name unchanged, and the
    /// page's focus goes back to the focused row. The rename field's
    /// `onBlur`.
    pub fn abort_renaming(&self) {
        self.state.update(|state| {
            state.abort_renaming();
        });
        self.update_dom_focus();
    }

    /// `completeRenaming`: the config's `onRename` takes the row and the
    /// name typed, then the page's focus goes back to the focused row.
    fn complete_renaming(&self) {
        let ended = self.state.try_update(TreeState::complete_renaming);
        let renamed = ended.flatten();
        let on_rename = self.data.with_value(|data| data.on_rename.clone());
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

    /// The row of `item_id`: `getItemInstance`.
    pub fn item(&self, item_id: &str) -> TreeItemInstance {
        TreeItemInstance::new(*self, item_id)
    }

    /// Whether the tree has drag and drop, so its rows drag and tell
    /// whether rows would land in them.
    pub fn has_drag(&self) -> bool {
        self.data.with_value(|data| data.drag.is_some())
    }

    /// The inline style of the line between rows where the rows dragged
    /// would land, followed as the drag moves: `getDragLineStyle`.
    pub fn drag_line_style(&self) -> String {
        let state = self.state.get();
        let tree = *self;
        let box_of = move |item_id: &str| tree.element_box(item_id);
        let root = self.root.get_untracked();
        let tree_box = root.map(|element| box_of_element(&element));
        let style = self.with_drag_scene(|scene| scene.drag_line_style(&state, &box_of, tree_box));
        style.unwrap_or_default()
    }

    /// Runs `read` on the drag rules of a tree with drag and drop.
    fn with_drag_scene<R>(&self, read: impl FnOnce(&DragScene) -> R) -> Option<R> {
        let rows = self.rows.try_get_untracked()?;
        let found = self.data.try_with_value(|data| {
            let drag = data.drag.as_ref()?;
            let scene = DragScene {
                rows: &rows,
                source: data,
                root_item_id: &data.root_item_id,
                can_reorder: drag.can_reorder,
                indent: drag.indent,
            };
            Some(read(&scene))
        });
        found.flatten()
    }

    /// Runs `change` on the state, and tells the page only when it changed,
    /// since a drag reports the same place many times a second.
    fn update_if_changed<R>(&self, change: impl FnOnce(&mut TreeState) -> R) -> Option<R> {
        let current = self.state.try_get_untracked()?;
        let mut next = current.clone();
        let result = change(&mut next);
        let has_changed = next != current;
        if has_changed {
            self.state.set(next);
        }
        Some(result)
    }

    fn element_box(&self, item_id: &str) -> Option<PageBox> {
        let element = self.element_of(item_id)?;
        let row_box = box_of_element(&element);
        Some(row_box)
    }

    /// Where the pointer at `x`, `y` is over the row of `item_id`.
    fn pointer_over(&self, item_id: &str, x: f64, y: f64) -> DragPointer {
        let Some(row_box) = self.element_box(item_id) else {
            return DragPointer::AWAY;
        };
        DragPointer::over(row_box, x, y)
    }

    /// Hands the rows dropped to the config's `onDrop`.
    fn hand_drop(&self, dropped: DroppedRows) {
        let on_drop = self.data.with_value(|data| {
            let drag = data.drag.as_ref()?;
            Some(drag.on_drop.clone())
        });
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
        let on_start = self.data.with_value(|data| {
            let drag = data.drag.as_ref()?;
            drag.on_start_keyboard_drag.clone()
        });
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
        let dropped = completed.flatten().flatten();
        let Some(dropped) = dropped else {
            return;
        };
        self.hand_drop(dropped);
        self.update_dom_focus();
    }

    /// The end of `onDragLeave`'s wait.
    fn leave_drag(&self) {
        let Some(mut memo) = self.drag_memo.try_get_value() else {
            return;
        };
        let now = js_sys::Date::now();
        self.update_if_changed(|state| state.drag_leave(&mut memo, now));
        self.drag_memo.try_update_value(|stored| *stored = memo);
    }

    /// `onDragOver` on the container: rows may drop on it.
    fn on_container_drag_over(&self, event: &ev::DragEvent) {
        if self.has_drag() {
            event.prevent_default();
        }
    }

    /// `onDrop` on the container, outside every row.
    fn on_container_drop(&self, event: &ev::DragEvent) {
        let Some(mut memo) = self.drag_memo.try_get_value() else {
            return;
        };
        let Some(state) = self.state.try_get_untracked() else {
            return;
        };
        let dropped = self.with_drag_scene(|scene| state.drop_on_root(&mut memo, scene));
        self.drag_memo.try_update_value(|stored| *stored = memo);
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

fn focus_input(input: NodeRef<leptos::html::Input>) {
    let element = input.try_get_untracked().flatten();
    if let Some(element) = element {
        let _ = element.focus();
    }
}

/// An element's box on screen.
fn box_of_element(element: &Element) -> PageBox {
    let rect = element.get_bounding_client_rect();
    PageBox {
        left: rect.left(),
        top: rect.top(),
        width: rect.width(),
        height: rect.height(),
    }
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

    /// The tree the row belongs to: `getTree`.
    pub fn tree(&self) -> TreeInstance {
        self.tree
    }

    /// The item's children, drawn or not: `getChildren`.
    pub fn children(&self) -> Vec<TreeItemInstance> {
        let tree = self.tree;
        let child_ids = tree.data.with_value(|data| (data.children_of)(&self.id));
        let children = child_ids
            .iter()
            .map(|child_id| TreeItemInstance::new(tree, child_id));
        children.collect()
    }

    /// Whether the item is selected, followed as it changes: `isSelected`.
    pub fn is_selected(&self) -> bool {
        self.tree.state.with(|state| state.is_selected(&self.id))
    }

    /// Selects the item, or takes it out of the selection: `toggleSelect`.
    pub fn toggle_select(&self) {
        self.tree
            .state
            .update(|state| state.toggle_select(&self.id));
    }

    /// Selects the rows from the selection's anchor to the item, the rows
    /// already selected kept when `keeps_others`: `selectUpTo`.
    pub fn select_up_to(&self, keeps_others: bool) {
        let rows = self.tree.rows.get_untracked();
        let anchor = self.tree.anchor;
        self.tree.state.update(|state| {
            anchor.update_value(|anchor| state.select_up_to(anchor, &self.id, keeps_others, &rows));
        });
    }

    /// The item's checkbox, followed as it changes: `getCheckedState`.
    pub fn checked_state(&self) -> CheckedState {
        let data = self.tree.data;
        self.tree.state.with(|state| {
            data.with_value(|data| state.checked_state(data, &data.root_item_id, &self.id))
        })
    }

    /// Checks the item, or unchecks it when it is checked:
    /// `toggleCheckedState`.
    pub fn toggle_checked_state(&self) {
        let data = self.tree.data;
        self.tree.state.update(|state| {
            data.with_value(|data| {
                state.toggle_checked(data, &data.root_item_id, &self.id, data.can_check_folders);
            });
        });
    }

    /// Whether the item is open, followed as it changes: `isExpanded`.
    pub fn is_expanded(&self) -> bool {
        self.tree.state.with(|state| state.is_expanded(&self.id))
    }

    /// Whether the item's name holds the text searched, followed as it
    /// changes: `isMatchingSearch`.
    pub fn is_matching_search(&self) -> bool {
        let rows = self.tree.rows.get();
        let data = self.tree.data;
        self.tree
            .state
            .with(|state| data.with_value(|data| state.is_matching_search(&self.id, &rows, data)))
    }

    /// Whether the item is being renamed, followed as it changes:
    /// `isRenaming`.
    pub fn is_renaming(&self) -> bool {
        self.tree.state.with(|state| state.is_renaming(&self.id))
    }

    /// Opens the rename field on the item, starting with its name:
    /// `startRenaming`.
    pub fn start_renaming(&self) {
        let name = self.name();
        self.tree
            .state
            .update(|state| state.start_renaming(&self.id, name));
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

    /// What a click on the row does: the selection changes when the tree
    /// selects, then the row takes the focus, runs the tree's primary
    /// action, and a folder opens or closes unless Control, Shift or Meta
    /// is held. A feature's own click runs in their place.
    pub fn on_click(&self, event: &web_sys::MouseEvent) {
        let modifiers = Modifiers {
            shift: event.shift_key(),
            control: event.ctrl_key(),
            alt: event.alt_key(),
            meta: event.meta_key(),
        };
        let own_click = self.tree.data.with_value(|data| data.on_click.clone());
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
        self.tree
            .state
            .update(|state| state.click(&self.id, is_folder, modifiers));
    }

    fn click_selection(&self, modifiers: Modifiers) {
        let rows = self.tree.rows.get_untracked();
        let anchor = self.tree.anchor;
        self.tree.state.update(|state| {
            anchor.update_value(|anchor| state.click_selection(anchor, &self.id, modifiers, &rows));
        });
    }

    fn on_double_click(&self) {
        let action = self
            .tree
            .data
            .with_value(|data| data.on_double_click.clone());
        let Some(action) = action else {
            return;
        };
        action(self.clone());
    }

    /// Whether the rows dragged would land in the item, followed as the
    /// drag moves: `isDragTarget`.
    pub fn is_drag_target(&self) -> bool {
        self.tree.state.with(|state| state.is_drag_target(&self.id))
    }

    /// `onDragStart`: the row starts a drag, with the selected rows when
    /// it is one of them.
    fn on_drag_start(&self) {
        let tree = self.tree;
        if !tree.has_drag() {
            return;
        }
        let has_selection = tree.has_selection();
        let Some(rows) = tree.rows.try_get_untracked() else {
            return;
        };
        tree.update_if_changed(|state| state.drag_start(&self.id, has_selection, &rows));
    }

    /// `onDragOver`: the target follows the pointer, and the drop is let
    /// through where the rows can land.
    fn on_drag_over(&self, event: &ev::DragEvent) {
        let tree = self.tree;
        if !tree.has_drag() {
            return;
        }
        event.stop_propagation();
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        let pointer_of = move |item_id: &str| tree.pointer_over(item_id, x, y);
        let now = js_sys::Date::now();
        let Some(mut memo) = tree.drag_memo.try_get_value() else {
            return;
        };
        let over = tree.with_drag_scene(|scene| {
            tree.update_if_changed(|state| {
                state.drag_over(&mut memo, scene, &pointer_of, &self.id, now)
            })
        });
        tree.drag_memo.try_update_value(|stored| *stored = memo);
        let Some(over) = over.flatten() else {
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
        let memo = self.tree.drag_memo.try_get_value();
        let over = memo.and_then(|memo| memo.last_over);
        let delay = Duration::from_millis(OPEN_ON_DROP_DELAY_MS);
        set_timeout(move || item.open_if_still_over(over), delay);
    }

    fn open_if_still_over(&self, over: Option<(String, Placement)>) {
        let Some(memo) = self.tree.drag_memo.try_get_value() else {
            return;
        };
        let is_same_place = memo.last_over == over;
        let is_still_over = is_same_place && memo.allows_drop;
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
        let delay = Duration::from_millis(DRAG_LEAVE_DELAY_MS);
        set_timeout(move || tree.leave_drag(), delay);
    }

    /// `onDrop`: the rows dragged land through the config's `onDrop`, and
    /// the page's focus goes to the first of them.
    fn on_drop(&self, event: &ev::DragEvent) {
        let tree = self.tree;
        if !tree.has_drag() {
            return;
        }
        event.stop_propagation();
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        let pointer_of = move |item_id: &str| tree.pointer_over(item_id, x, y);
        let Some(mut memo) = tree.drag_memo.try_get_value() else {
            return;
        };
        let dropped = tree.with_drag_scene(|scene| {
            tree.update_if_changed(|state| state.drop_on(&mut memo, scene, &pointer_of, &self.id))
        });
        tree.drag_memo.try_update_value(|stored| *stored = memo);
        let Some(dropped) = dropped.flatten().flatten() else {
            return;
        };
        event.prevent_default();
        tree.hand_drop(dropped);
        tree.update_dom_focus();
    }

    /// Runs the tree's primary action on the item: `primaryAction`.
    pub fn primary_action(&self) {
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
    let has_drag = tree.has_drag();
    let container_style = move || container_style_of(style.get(), has_drag);
    let key_down = move |event: ev::KeyboardEvent| tree.on_key_down(&event);
    let drag_over = move |event: ev::DragEvent| tree.on_container_drag_over(&event);
    let drop_here = move |event: ev::DragEvent| tree.on_container_drop(&event);
    let drag_end = move |_: ev::DragEvent| tree.on_drag_end();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let listeners = PageKeyListeners::attach(tree);
        // Owned by this run of the effect, so the listeners are dropped,
        // which removes them, when the tree goes away.
        StoredValue::new_local(listeners);
    });

    view! {
        <div
            node_ref=tree.root
            role=TREE
            aria-label=label
            class=move || class.get()
            style=container_style
            on:keydown=key_down
            on:dragover=drag_over
            on:drop=drop_here
            on:dragend=drag_end
        >
            {children()}
        </div>
    }
}

/// A row's element, with headless-tree's `getProps`: a `<button>`, or the
/// element `element` names, with the `treeitem` role, its place in the
/// tree, the roving `tabindex` and the click that focuses it and opens or
/// closes a folder. Other attributes reach it through `attr:`.
#[component]
pub fn TreeItemRoot(
    /// The row it draws.
    item: TreeItemInstance,
    /// The element it draws: a `<button>` unless another is given.
    #[prop(optional)]
    element: TreeItemElement,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The inline style of the element.
    #[prop(into, optional)]
    style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let name = {
        let item = item.clone();
        move || item.name()
    };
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
    let selected = {
        let item = item.clone();
        move || bool_text(item.is_selected())
    };
    let click = {
        let item = item.clone();
        move |event: ev::MouseEvent| item.on_click(&event)
    };
    let double_click = {
        let item = item.clone();
        move |_: ev::MouseEvent| item.on_double_click()
    };
    let has_drag = item.tree().has_drag();
    let draggable = has_drag.then_some(TRUE);
    let drag_start = {
        let item = item.clone();
        move |_: ev::DragEvent| item.on_drag_start()
    };
    let drag_enter = move |event: ev::DragEvent| {
        if has_drag {
            event.prevent_default();
        }
    };
    let drag_over = {
        let item = item.clone();
        move |event: ev::DragEvent| item.on_drag_over(&event)
    };
    let drag_leave = {
        let item = item.clone();
        move |_: ev::DragEvent| item.on_drag_leave()
    };
    let drop_here = {
        let item = item.clone();
        move |event: ev::DragEvent| item.on_drop(&event)
    };
    let node = item.node();
    let unregistered = item.clone();
    on_cleanup(move || unregistered.unregister());

    match element {
        TreeItemElement::Button => EitherOf3::A(view! {
            <button
                {..custom_attribute(ARIA_LEVEL, level)}
                node_ref=node
                type=BUTTON
                role=TREE_ITEM
                aria-setsize=set_size
                aria-posinset=pos_in_set
                aria-selected=selected
                aria-label=name
                aria-expanded=expanded
                tabindex=tab_index
                class=move || class.get()
                style=move || style.get()
                draggable=draggable
                on:click=click
                on:dblclick=double_click
                on:dragstart=drag_start
                on:dragenter=drag_enter
                on:dragover=drag_over
                on:dragleave=drag_leave
                on:drop=drop_here
            >
                {children()}
            </button>
        }),
        TreeItemElement::Link(href) => EitherOf3::B(view! {
            <a
                {..custom_attribute(ARIA_LEVEL, level)}
                node_ref=node
                href=href
                role=TREE_ITEM
                aria-setsize=set_size
                aria-posinset=pos_in_set
                aria-selected=selected
                aria-label=name
                aria-expanded=expanded
                tabindex=tab_index
                class=move || class.get()
                style=move || style.get()
                draggable=draggable
                on:click=click
                on:dblclick=double_click
                on:dragstart=drag_start
                on:dragenter=drag_enter
                on:dragover=drag_over
                on:dragleave=drag_leave
                on:drop=drop_here
            >
                {children()}
            </a>
        }),
        TreeItemElement::Div => EitherOf3::C(view! {
            <div
                {..custom_attribute(ARIA_LEVEL, level)}
                node_ref=node
                role=TREE_ITEM
                aria-setsize=set_size
                aria-posinset=pos_in_set
                aria-selected=selected
                aria-label=name
                aria-expanded=expanded
                tabindex=tab_index
                class=move || class.get()
                style=move || style.get()
                draggable=draggable
                on:click=click
                on:dblclick=double_click
                on:dragstart=drag_start
                on:dragenter=drag_enter
                on:dragover=drag_over
                on:dragleave=drag_leave
                on:drop=drop_here
            >
                {children()}
            </div>
        }),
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
