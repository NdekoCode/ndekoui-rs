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
const ARIA_LEVEL: &str = "aria-level";
const BUTTON: &str = "button";
const FALSE: &str = "false";
const TRUE: &str = "true";
const KEY_UP: &str = "keyup";
const FOCUS: &str = "focus";
const RELATIVE: &str = "position:relative";

const DOM_FOCUS_DELAY: Duration = Duration::from_millis(20);

pub type ItemReader<T> = Rc<dyn Fn(&str) -> T>;

pub type ChildrenReader = Rc<dyn Fn(&str) -> Vec<String>>;

pub struct TreeDataLoader<T> {
    pub get_item: ItemReader<T>,
    pub get_children: ChildrenReader,
}

pub struct TreeConfig<T> {
    pub initial_state: TreeState,
    pub root_item_id: String,
    pub get_item_name: Rc<dyn Fn(&T) -> String>,
    pub is_item_folder: Rc<dyn Fn(&T) -> bool>,
    pub data_loader: TreeDataLoader<T>,
    pub on_primary_action: Option<Rc<dyn Fn(TreeItemInstance)>>,
}

pub struct CustomHotkey {
    pub hotkey: &'static str,
    pub handler: Rc<dyn Fn(TreeInstance)>,
}

pub type ItemClick = Rc<dyn Fn(TreeItemInstance, Modifiers)>;

pub type ItemAction = Rc<dyn Fn(TreeItemInstance)>;

#[derive(Default)]
pub struct TreeFeatures {
    pub selection: bool,
    pub expand_all: bool,
    pub can_check_folders: bool,
    pub hotkeys: Vec<CustomHotkey>,
    pub on_click: Option<ItemClick>,
    pub on_double_click: Option<ItemAction>,
    pub search: bool,
    pub on_open_search: Option<Rc<dyn Fn(TreeInstance)>>,
    pub renaming: bool,
    pub on_rename: Option<Rc<dyn Fn(TreeItemInstance, String)>>,
    pub drag_and_drop: Option<DragAndDrop>,
}

pub struct DragAndDrop {
    pub can_reorder: bool,
    pub indent: f64,
    pub on_drop: Rc<dyn Fn(Vec<TreeItemInstance>, DragTarget)>,
    pub on_start_keyboard_drag: Option<Rc<dyn Fn()>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum TreeItemElement {
    #[default]
    Button,
    Link(String),
    Div,
}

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

pub fn use_tree<T: 'static>(config: TreeConfig<T>) -> TreeInstance {
    use_tree_with(config, TreeFeatures::default())
}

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
    pub fn items(&self) -> Vec<TreeItemInstance> {
        let tree = *self;
        self.rows.with(|rows| {
            let metas = rows.rows();
            let ids = metas.iter().map(|meta| meta.item_id.as_str());
            ids.map(|item_id| TreeItemInstance::new(tree, item_id))
                .collect()
        })
    }

    pub fn state(&self) -> TreeState {
        self.state.get()
    }

    pub fn on_key_down(&self, event: &KeyboardEvent) {
        let target = event.target();
        let is_input_focused = is_input(target);
        self.dispatch_key_down(event, is_input_focused);
    }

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

    pub fn on_key_up(&self, event: &KeyboardEvent) {
        let code = event.code();
        let key = event.key();
        self.keys.try_update_value(|keys| keys.key_up(&code, &key));
    }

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

    pub fn has_selection(&self) -> bool {
        self.data.with_value(|data| data.selection)
    }

    pub fn set_selected_items(&self, item_ids: Vec<String>) {
        self.state.update(|state| state.selected_items = item_ids);
    }

    pub fn set_checked_items(&self, item_ids: Vec<String>) {
        self.state.update(|state| state.checked_items = item_ids);
    }

    pub fn focused_item(&self) -> Option<TreeItemInstance> {
        let state = self.state.get_untracked();
        let rows = self.rows.get_untracked();
        let focused = focused_id_of(&state, &rows)?;
        let item = TreeItemInstance::new(*self, &focused);
        Some(item)
    }

    pub fn expand_all(&self) {
        let rows = self.rows.get_untracked();
        let data = self.data;
        self.state.update(|state| {
            data.with_value(|data| state.expand_all(&rows, data, &data.root_item_id));
        });
    }

    pub fn collapse_all(&self) {
        self.state.update(TreeState::collapse_all);
    }

    pub fn set_expanded_items(&self, item_ids: Vec<String>) {
        self.state.update(|state| state.expanded_items = item_ids);
    }

    pub fn has_search(&self) -> bool {
        self.data.with_value(|data| data.search)
    }

    pub fn search_value(&self) -> String {
        self.state.with(|state| state.search_value().to_string())
    }

    pub fn search_match_count(&self) -> usize {
        let rows = self.rows.get();
        let data = self.data;
        self.state.with(|state| {
            let matches = data.with_value(|data| state.search_matches(&rows, data));
            matches.len()
        })
    }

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

    pub fn close_search(&self) {
        self.state.update(|state| {
            state.close_search();
        });
        self.update_dom_focus();
    }

    pub fn search_input(&self) -> NodeRef<leptos::html::Input> {
        self.search_input
    }

    fn open_search(&self, key: &str) {
        self.apply_search(Some(key.to_string()));
        let on_open = self.data.with_value(|data| data.on_open_search.clone());
        if let Some(on_open) = on_open {
            on_open(*self);
        }
        let input = self.search_input;
        set_timeout(move || focus_input(input), Duration::ZERO);
    }

    pub fn renaming_value(&self) -> String {
        self.state.with(|state| state.renaming_value.clone())
    }

    pub fn set_renaming_value(&self, value: String) {
        self.state.update(|state| state.renaming_value = value);
    }

    pub fn abort_renaming(&self) {
        self.state.update(|state| {
            state.abort_renaming();
        });
        self.update_dom_focus();
    }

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

    pub fn item(&self, item_id: &str) -> TreeItemInstance {
        TreeItemInstance::new(*self, item_id)
    }

    pub fn has_drag(&self) -> bool {
        self.data.with_value(|data| data.drag.is_some())
    }

    pub fn drag_line_style(&self) -> String {
        let state = self.state.get();
        let tree = *self;
        let box_of = move |item_id: &str| tree.element_box(item_id);
        let root = self.root.get_untracked();
        let tree_box = root.map(|element| box_of_element(&element));
        let style = self.with_drag_scene(|scene| scene.drag_line_style(&state, &box_of, tree_box));
        style.unwrap_or_default()
    }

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

    fn pointer_over(&self, item_id: &str, x: f64, y: f64) -> DragPointer {
        let Some(row_box) = self.element_box(item_id) else {
            return DragPointer::AWAY;
        };
        DragPointer::over(row_box, x, y)
    }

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

    fn move_drag(&self, is_up: bool) {
        self.with_drag_scene(|scene| self.update_if_changed(|state| state.move_drag(scene, is_up)));
    }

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

    fn leave_drag(&self) {
        let Some(mut memo) = self.drag_memo.try_get_value() else {
            return;
        };
        let now = js_sys::Date::now();
        self.update_if_changed(|state| state.drag_leave(&mut memo, now));
        self.drag_memo.try_update_value(|stored| *stored = memo);
    }

    fn on_container_drag_over(&self, event: &ev::DragEvent) {
        if self.has_drag() {
            event.prevent_default();
        }
    }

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

fn box_of_element(element: &Element) -> PageBox {
    let rect = element.get_bounding_client_rect();
    PageBox {
        left: rect.left(),
        top: rect.top(),
        width: rect.width(),
        height: rect.height(),
    }
}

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

    pub fn id(&self) -> String {
        self.id.to_string()
    }

    pub fn name(&self) -> String {
        self.tree.name_of(&self.id)
    }

    pub fn is_folder(&self) -> bool {
        self.tree.is_folder(&self.id)
    }

    pub fn tree(&self) -> TreeInstance {
        self.tree
    }

    pub fn children(&self) -> Vec<TreeItemInstance> {
        let tree = self.tree;
        let child_ids = tree.data.with_value(|data| (data.children_of)(&self.id));
        let children = child_ids
            .iter()
            .map(|child_id| TreeItemInstance::new(tree, child_id));
        children.collect()
    }

    pub fn is_selected(&self) -> bool {
        self.tree.state.with(|state| state.is_selected(&self.id))
    }

    pub fn toggle_select(&self) {
        self.tree
            .state
            .update(|state| state.toggle_select(&self.id));
    }

    pub fn select_up_to(&self, keeps_others: bool) {
        let rows = self.tree.rows.get_untracked();
        let anchor = self.tree.anchor;
        self.tree.state.update(|state| {
            anchor.update_value(|anchor| state.select_up_to(anchor, &self.id, keeps_others, &rows));
        });
    }

    pub fn checked_state(&self) -> CheckedState {
        let data = self.tree.data;
        self.tree.state.with(|state| {
            data.with_value(|data| state.checked_state(data, &data.root_item_id, &self.id))
        })
    }

    pub fn toggle_checked_state(&self) {
        let data = self.tree.data;
        self.tree.state.update(|state| {
            data.with_value(|data| {
                state.toggle_checked(data, &data.root_item_id, &self.id, data.can_check_folders);
            });
        });
    }

    pub fn is_expanded(&self) -> bool {
        self.tree.state.with(|state| state.is_expanded(&self.id))
    }

    pub fn is_matching_search(&self) -> bool {
        let rows = self.tree.rows.get();
        let data = self.tree.data;
        self.tree
            .state
            .with(|state| data.with_value(|data| state.is_matching_search(&self.id, &rows, data)))
    }

    pub fn is_renaming(&self) -> bool {
        self.tree.state.with(|state| state.is_renaming(&self.id))
    }

    pub fn start_renaming(&self) {
        let name = self.name();
        self.tree
            .state
            .update(|state| state.start_renaming(&self.id, name));
    }

    pub fn is_focused(&self) -> bool {
        let state = self.tree.state;
        let Some(meta) = self.meta() else {
            return false;
        };
        state.with(|state| state.is_focused(&meta))
    }

    pub fn meta(&self) -> Option<ItemMeta> {
        self.tree.rows.with(|rows| rows.meta_of(&self.id).cloned())
    }

    pub fn set_focused(&self) {
        self.tree.state.update(|state| state.set_focused(&self.id));
    }

    pub fn expand(&self) {
        let is_folder = self.is_folder();
        self.tree
            .state
            .update(|state| state.expand(&self.id, is_folder));
    }

    pub fn collapse(&self) {
        let is_folder = self.is_folder();
        self.tree
            .state
            .update(|state| state.collapse(&self.id, is_folder));
    }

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

    pub fn is_drag_target(&self) -> bool {
        self.tree.state.with(|state| state.is_drag_target(&self.id))
    }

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

    fn on_drag_leave(&self) {
        let tree = self.tree;
        if !tree.has_drag() {
            return;
        }
        let delay = Duration::from_millis(DRAG_LEAVE_DELAY_MS);
        set_timeout(move || tree.leave_drag(), delay);
    }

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

#[component]
pub fn TreeRoot(
    tree: TreeInstance,
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let label = move || aria_label.get().unwrap_or_default();
    let has_drag = tree.has_drag();
    let container_style = move || container_style_of(style.get(), has_drag);
    let key_down = move |event: ev::KeyboardEvent| tree.on_key_down(&event);
    let drag_over = move |event: ev::DragEvent| tree.on_container_drag_over(&event);
    let drop_here = move |event: ev::DragEvent| tree.on_container_drop(&event);
    let drag_end = move |_: ev::DragEvent| tree.on_drag_end();
    Effect::new(move |_| {
        let listeners = PageKeyListeners::attach(tree);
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

#[component]
pub fn TreeItemRoot(
    item: TreeItemInstance,
    #[prop(optional)] element: TreeItemElement,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] style: MaybeProp<String>,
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

fn expanded_value(is_folder: bool, is_expanded: bool) -> Option<&'static str> {
    if !is_folder {
        return None;
    }
    if is_expanded {
        return Some(TRUE);
    }
    Some(FALSE)
}
