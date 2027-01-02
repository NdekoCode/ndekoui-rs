//! The rows of a tree, their keys, their selection, their search and their drag. `ui/tree` gives them
//! a style.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    App, Bounds, ClickEvent, Context, DragMoveEvent, FocusHandle, KeyDownEvent, Keystroke, Pixels,
    Point, Render, Role, Subscription, Window,
};
pub use ndekoui_core::composite::Modifiers;
use ndekoui_core::motion::PageBox;
pub use ndekoui_core::tree::*;
pub use ndekoui_core::tree_features::*;

use crate::control;
use crate::control::use_focus_handle;
use crate::prelude::*;
use crate::probe::probe;
use crate::time::{now_ms, wait_ms};

const DRAG_LINE_RISE: f64 = 1.0;

const DRAG_LINE_REACH: f64 = 8.0;

const WEB_LINK: &str = "http";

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

/// Where the rows and the tree were drawn last, in the window.
#[derive(Clone, Default)]
struct DragBoxes {
    rows: HashMap<String, PageBox>,
    tree: Option<PageBox>,
}

/// What takes the focus once the next draw is done.
#[derive(Clone, Copy, PartialEq, Eq)]
enum NextFocus {
    Row,
    Search,
}

#[derive(Clone, Copy, PartialEq)]
pub struct TreeInstance {
    state: Signal<TreeState>,
    rows: Memo<TreeRows>,
    data: CopyValue<TreeData>,
    handles: CopyValue<HashMap<String, FocusHandle>>,
    anchor: CopyValue<Option<String>>,
    search_input: CopyValue<Option<FocusHandle>>,
    next_focus: Signal<Option<NextFocus>>,
    drag_memo: CopyValue<DragMemo>,
    boxes: CopyValue<DragBoxes>,
}

#[track_caller]
pub fn use_tree<T: 'static>(
    window: &mut Window,
    cx: &mut App,
    config: TreeConfig<T>,
) -> TreeInstance {
    use_tree_with(window, cx, config, TreeFeatures::default())
}

#[track_caller]
pub fn use_tree_with<T: 'static>(
    window: &mut Window,
    cx: &mut App,
    config: TreeConfig<T>,
    features: TreeFeatures,
) -> TreeInstance {
    let initial_state = config.initial_state.clone();
    let data = use_hook(window, cx, || {
        let tree_data = TreeData::from_config(config, features);
        CopyValue::new(tree_data)
    });
    let state = use_signal(window, cx, || initial_state);
    let rows = use_memo(window, cx, move || {
        let current = state.read();
        data.read().rows(&current)
    });
    TreeInstance {
        state,
        rows,
        data,
        handles: use_hook(window, cx, || CopyValue::new(HashMap::new())),
        anchor: use_hook(window, cx, || CopyValue::new(None)),
        search_input: use_hook(window, cx, || CopyValue::new(None)),
        next_focus: use_signal(window, cx, || None),
        drag_memo: use_hook(window, cx, || CopyValue::new(DragMemo::default())),
        boxes: use_hook(window, cx, || CopyValue::new(DragBoxes::default())),
    }
}

/// The name a web page gives to the key, which the hotkeys of the tree are written with.
fn code_of(key: &str) -> String {
    let named = match key {
        "up" => "ArrowUp",
        "down" => "ArrowDown",
        "left" => "ArrowLeft",
        "right" => "ArrowRight",
        "home" => "Home",
        "end" => "End",
        "enter" => "Enter",
        "escape" => "Escape",
        "space" => "Space",
        "tab" => "Tab",
        "delete" => "Delete",
        "backspace" => "Backspace",
        "+" | "=" => "Plus",
        "-" | "_" => "Minus",
        _ => "",
    };
    if !named.is_empty() {
        return named.to_string();
    }
    let upper = key.to_uppercase();
    let mut characters = key.chars();
    let first = characters.next();
    let is_single = characters.next().is_none();
    let is_letter = first.is_some_and(|character| character.is_ascii_alphabetic());
    let is_digit = first.is_some_and(|character| character.is_ascii_digit());
    if is_single && is_letter {
        return format!("Key{upper}");
    }
    if is_single && is_digit {
        return format!("Digit{upper}");
    }
    upper
}

fn typed_text_of(keystroke: &Keystroke) -> String {
    let typed = keystroke.key_char.clone();
    typed.unwrap_or_else(|| keystroke.key.clone())
}

fn press_modifiers(keys: &mut PressedKeys, held: &gpui::Modifiers) {
    let modifiers = [
        (held.control, "ControlLeft"),
        (held.shift, "ShiftLeft"),
        (held.alt, "AltLeft"),
        (held.platform, "MetaLeft"),
    ];
    for (is_held, code) in modifiers {
        if !is_held {
            continue;
        }
        keys.press(KeyInput {
            code,
            key: code,
            is_input_focused: false,
        });
    }
}

fn page_box_of(bounds: Bounds<Pixels>) -> PageBox {
    PageBox {
        left: f64::from(bounds.origin.x),
        top: f64::from(bounds.origin.y),
        width: f64::from(bounds.size.width),
        height: f64::from(bounds.size.height),
    }
}

fn holds_point(row_box: &PageBox, x: f64, y: f64) -> bool {
    let is_right_of_left = x >= row_box.left;
    let is_left_of_right = x < row_box.left + row_box.width;
    let is_below_top = y >= row_box.top;
    let is_above_bottom = y < row_box.top + row_box.height;
    let is_in_width = is_right_of_left && is_left_of_right;
    let is_in_height = is_below_top && is_above_bottom;
    is_in_width && is_in_height
}

/// Where the line that shows the place of a drop stands, counted from the corner of the tree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragLine {
    pub left: f64,
    pub top: f64,
    pub width: f64,
}

impl TreeInstance {
    pub fn items(&self) -> Vec<TreeItemInstance> {
        let tree = *self;
        let rows = self.rows.read();
        let metas = rows.rows();
        let ids = metas.iter().map(|meta| meta.item_id.as_str());
        ids.map(|item_id| TreeItemInstance::new(tree, item_id))
            .collect()
    }

    pub fn state(&self) -> TreeState {
        self.state.get()
    }

    pub fn on_key_down(&self, event: &KeyDownEvent) {
        self.dispatch_key_down(event, self.is_renaming());
    }

    /// Goes in the `on_key_down` of the search field.
    pub fn on_search_key_down(&self, event: &KeyDownEvent) {
        self.dispatch_key_down(event, true);
    }

    fn is_renaming(&self) -> bool {
        self.state.peek().renaming_item.is_some()
    }

    fn dispatch_key_down(&self, event: &KeyDownEvent, is_input_focused: bool) {
        let code = code_of(&event.keystroke.key);
        let input = KeyInput {
            code: &code,
            key: &code,
            is_input_focused,
        };
        let mut keys = PressedKeys::default();
        press_modifiers(&mut keys, &event.keystroke.modifiers);
        let mut press = keys.press(input);
        press.is_new_key = !event.is_held;
        let state = self.state.peek().clone();
        let data = self.data.read();
        let found = find_hotkey(&press, &data.hotkeys, is_input_focused, &state);
        drop(data);
        let Some(spec) = found else {
            return;
        };
        if spec.prevents_default {
            control::prevent_default();
        }
        let typed = typed_text_of(&event.keystroke);
        self.run(spec.name, &typed);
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
        let outcome =
            self.state
                .write()
                .run_feature_hotkey(hotkey, &rows, &*data, &data.root_item_id);
        if outcome.moves_focus {
            self.focus_row();
        }
    }

    fn run_custom(&self, index: usize) {
        let found = self.data.read().hotkey_handlers.get(index).cloned();
        if let Some(handler) = found {
            handler(*self);
        }
    }

    pub fn has_selection(&self) -> bool {
        self.data.read().selection
    }

    pub fn set_selected_items(&self, item_ids: Vec<String>) {
        self.state.write().selected_items = item_ids;
    }

    pub fn set_checked_items(&self, item_ids: Vec<String>) {
        self.state.write().checked_items = item_ids;
    }

    pub fn focused_item(&self) -> Option<TreeItemInstance> {
        let focused = self.focused_id()?;
        Some(TreeItemInstance::new(*self, &focused))
    }

    fn focused_id(&self) -> Option<String> {
        let focused = self.state.peek().focused_item.clone();
        if focused.is_some() {
            return focused;
        }
        let rows = self.rows.peek();
        let first = rows.first()?;
        Some(first.item_id.clone())
    }

    pub fn expand_all(&self) {
        let rows = self.rows.peek().clone();
        let data = self.data.read();
        self.state
            .write()
            .expand_all(&rows, &*data, &data.root_item_id);
    }

    pub fn collapse_all(&self) {
        self.state.write().collapse_all();
    }

    pub fn set_expanded_items(&self, item_ids: Vec<String>) {
        self.state.write().expanded_items = item_ids;
    }

    pub fn has_search(&self) -> bool {
        self.data.read().search
    }

    pub fn search_value(&self) -> String {
        self.state.read().search_value().to_string()
    }

    pub fn search_match_count(&self) -> usize {
        let rows = self.rows.read();
        let state = self.state.read();
        let data = self.data.read();
        let matches = state.search_matches(&rows, &*data);
        matches.len()
    }

    pub fn set_search(&self, search: String) {
        self.apply_search(Some(search));
    }

    fn apply_search(&self, search: Option<String>) {
        let rows = self.rows.peek().clone();
        let data = self.data.read();
        self.state.write().set_search(search, &rows, &*data);
    }

    pub fn close_search(&self) {
        self.state.write().close_search();
        self.focus_row();
    }

    /// The search field takes the focus when a letter typed on a row opens the search.
    pub fn register_search_input(&self, handle: FocusHandle) {
        self.search_input.set(Some(handle));
    }

    fn open_search(&self, key: &str) {
        self.apply_search(Some(key.to_string()));
        let on_open = self.data.read().on_open_search.clone();
        if let Some(on_open) = on_open {
            on_open(*self);
        }
        self.next_focus.set(Some(NextFocus::Search));
    }

    pub fn renaming_value(&self) -> String {
        self.state.read().renaming_value.clone()
    }

    pub fn set_renaming_value(&self, value: String) {
        self.state.write().renaming_value = value;
    }

    pub fn abort_renaming(&self) {
        self.state.write().abort_renaming();
        self.focus_row();
    }

    fn complete_renaming(&self) {
        let renamed = self.state.write().complete_renaming();
        let on_rename = self.data.read().on_rename.clone();
        let call = renamed.zip(on_rename);
        if let Some(((item_id, value), on_rename)) = call {
            let item = TreeItemInstance::new(*self, &item_id);
            on_rename(item, value);
        }
        self.focus_row();
    }

    fn focus_row(&self) {
        self.next_focus.set(Some(NextFocus::Row));
    }

    fn handle_of(&self, item_id: &str) -> Option<FocusHandle> {
        self.handles.peek().get(item_id).cloned()
    }

    /// The handle of the row that has the focus of the tree, or of the first one when it is hidden.
    fn row_handle(&self) -> Option<FocusHandle> {
        let focused = self.focused_id()?;
        let handle = self.handle_of(&focused);
        if handle.is_some() {
            return handle;
        }
        let rows = self.rows.peek().clone();
        self.state.write().focus_first(&rows);
        let first = rows.first()?;
        self.handle_of(&first.item_id)
    }

    fn give_focus(&self, window: &mut Window, cx: &mut App) {
        let next = *self.next_focus.peek();
        let Some(next) = next else {
            return;
        };
        self.next_focus.set(None);
        let handle = match next {
            NextFocus::Row => self.row_handle(),
            NextFocus::Search => self.search_input.get(),
        };
        if let Some(handle) = handle {
            handle.focus(window, cx);
        }
    }

    pub fn item(&self, item_id: &str) -> TreeItemInstance {
        TreeItemInstance::new(*self, item_id)
    }

    pub fn has_drag(&self) -> bool {
        self.data.read().drag.is_some()
    }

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

    fn update_if_changed<R>(&self, change: impl FnOnce(&mut TreeState) -> R) -> R {
        let current = self.state.peek().clone();
        let mut next = current.clone();
        let result = change(&mut next);
        let has_changed = next != current;
        if has_changed {
            self.state.set(next);
        }
        result
    }

    pub fn drag_line(&self) -> Option<DragLine> {
        let state = self.state.read();
        let place = state.drag_target()?.place.as_ref()?;
        let rows = self.rows.read();
        let boxes = self.boxes.peek();
        let tree_box = boxes.tree?;
        let indent = self.with_drag_scene(|scene| scene.indent)?;
        let offset = place.drag_line_level as f64 * indent;
        let (row_box, top) = match rows.at(place.drag_line_index) {
            Some(row) => {
                let row_box = boxes.rows.get(&row.item_id)?;
                (row_box, row_box.top)
            }
            None => {
                let above_index = place.drag_line_index.checked_sub(1)?;
                let above = rows.at(above_index)?;
                let above_box = boxes.rows.get(&above.item_id)?;
                (above_box, above_box.top + above_box.height)
            }
        };
        Some(DragLine {
            left: row_box.left + offset - tree_box.left - DRAG_LINE_REACH,
            top: top - tree_box.top - DRAG_LINE_RISE,
            width: row_box.width - offset + DRAG_LINE_REACH,
        })
    }

    fn row_at(&self, x: f64, y: f64) -> Option<TreeItemInstance> {
        let rows = self.rows.peek();
        let boxes = self.boxes.peek();
        let metas = rows.rows().iter();
        let mut drawn = metas.filter_map(|meta| {
            let row_box = boxes.rows.get(&meta.item_id)?;
            Some((meta, row_box))
        });
        let (meta, _) = drawn.find(|(_, row_box)| holds_point(row_box, x, y))?;
        Some(TreeItemInstance::new(*self, &meta.item_id))
    }

    fn pointer_over(&self, item_id: &str, x: f64, y: f64) -> DragPointer {
        let boxes = self.boxes.peek();
        let Some(row_box) = boxes.rows.get(item_id) else {
            return DragPointer::AWAY;
        };
        DragPointer::over(*row_box, x, y)
    }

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

    fn start_keyboard_drag(&self) {
        self.with_drag_scene(|scene| {
            self.update_if_changed(|state| state.start_keyboard_drag(scene));
        });
        let data = self.data.read();
        let drag = data.drag.as_ref();
        let on_start = drag.and_then(|drag| drag.on_start_keyboard_drag.clone());
        drop(data);
        if let Some(on_start) = on_start {
            on_start();
        }
    }

    fn move_drag(&self, is_up: bool) {
        self.with_drag_scene(|scene| {
            self.update_if_changed(|state| state.move_drag(scene, is_up));
        });
    }

    fn complete_keyboard_drag(&self) {
        let completed = self.with_drag_scene(|scene| {
            self.update_if_changed(|state| state.complete_keyboard_drag(scene))
        });
        let Some(dropped) = completed.flatten() else {
            return;
        };
        self.hand_drop(dropped);
        self.focus_row();
    }

    fn leave_drag(&self) {
        let is_gone = self.state.try_peek().is_err();
        if is_gone {
            return;
        }
        let mut memo = self.drag_memo.get();
        let now = now_ms();
        self.update_if_changed(|state| state.drag_leave(&mut memo, now));
        self.drag_memo.set(memo);
    }

    fn leave_drag_later(&self) {
        let tree = *self;
        spawn(async move {
            wait_ms(DRAG_LEAVE_DELAY_MS).await;
            tree.leave_drag();
        });
    }

    fn on_drag_move(&self, position: Point<Pixels>) {
        let x = f64::from(position.x);
        let y = f64::from(position.y);
        let row = self.row_at(x, y);
        let Some(row) = row else {
            let was_over = self.state.peek().drag_target().is_some();
            if was_over {
                self.leave_drag_later();
            }
            return;
        };
        row.on_drag_over(x, y);
    }

    fn on_drop(&self, position: Point<Pixels>) {
        let x = f64::from(position.x);
        let y = f64::from(position.y);
        let row = self.row_at(x, y);
        if let Some(row) = row {
            row.on_drop(x, y);
            return;
        }
        let mut memo = self.drag_memo.get();
        let state = self.state.peek().clone();
        let dropped = self.with_drag_scene(|scene| state.drop_on_root(&mut memo, scene));
        self.drag_memo.set(memo);
        if let Some(dropped) = dropped.flatten() {
            self.hand_drop(dropped);
        }
    }

    /// Forgets a drag that ended outside the tree.
    fn end_lost_drag(&self, cx: &App) {
        let state = self.state.peek();
        let is_dragging = state.dnd.is_some();
        let is_by_keyboard = state.assistive_dnd_state != AssistiveDndState::None;
        drop(state);
        let is_held = is_by_keyboard || cx.has_active_drag();
        let is_lost = is_dragging && !is_held;
        if is_lost {
            self.update_if_changed(|state| state.dnd = None);
        }
    }

    fn is_folder(&self, item_id: &str) -> bool {
        self.data.read().is_folder(item_id)
    }

    fn name_of(&self, item_id: &str) -> String {
        let data = self.data.read();
        (data.name_of)(item_id)
    }
}

#[derive(Clone, PartialEq)]
pub struct TreeItemInstance {
    tree: TreeInstance,
    id: String,
}

fn modifiers_of(event: &ClickEvent) -> Modifiers {
    let held = event.modifiers();
    Modifiers {
        shift: held.shift,
        control: held.control,
        alt: held.alt,
        meta: held.platform,
    }
}

impl TreeItemInstance {
    fn new(tree: TreeInstance, item_id: &str) -> Self {
        Self {
            tree,
            id: item_id.to_string(),
        }
    }

    pub fn id(&self) -> String {
        self.id.clone()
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
        let child_ids = (tree.data.read().children_of)(&self.id);
        let children = child_ids
            .iter()
            .map(|child_id| TreeItemInstance::new(tree, child_id));
        children.collect()
    }

    pub fn is_selected(&self) -> bool {
        self.tree.state.read().is_selected(&self.id)
    }

    pub fn toggle_select(&self) {
        self.tree.state.write().toggle_select(&self.id);
    }

    pub fn select_up_to(&self, keeps_others: bool) {
        let rows = self.tree.rows.peek().clone();
        let mut anchor = self.tree.anchor.write();
        self.tree
            .state
            .write()
            .select_up_to(&mut anchor, &self.id, keeps_others, &rows);
    }

    pub fn checked_state(&self) -> CheckedState {
        let state = self.tree.state.read();
        let data = self.tree.data.read();
        state.checked_state(&*data, &data.root_item_id, &self.id)
    }

    pub fn toggle_checked_state(&self) {
        let data = self.tree.data.read();
        self.tree.state.write().toggle_checked(
            &*data,
            &data.root_item_id,
            &self.id,
            data.can_check_folders,
        );
    }

    pub fn is_expanded(&self) -> bool {
        self.tree.state.read().is_expanded(&self.id)
    }

    pub fn is_matching_search(&self) -> bool {
        let rows = self.tree.rows.read();
        let state = self.tree.state.read();
        let data = self.tree.data.read();
        state.is_matching_search(&self.id, &rows, &*data)
    }

    pub fn is_renaming(&self) -> bool {
        self.tree.state.read().is_renaming(&self.id)
    }

    pub fn start_renaming(&self) {
        let name = self.name();
        self.tree.state.write().start_renaming(&self.id, name);
    }

    pub fn is_focused(&self) -> bool {
        let Some(meta) = self.meta() else {
            return false;
        };
        self.tree.state.read().is_focused(&meta)
    }

    pub fn meta(&self) -> Option<ItemMeta> {
        let rows = self.tree.rows.read();
        let meta = rows.meta_of(&self.id)?;
        Some(meta.clone())
    }

    pub fn set_focused(&self) {
        self.tree.state.write().set_focused(&self.id);
    }

    pub fn expand(&self) {
        let is_folder = self.is_folder();
        self.tree.state.write().expand(&self.id, is_folder);
    }

    pub fn collapse(&self) {
        let is_folder = self.is_folder();
        self.tree.state.write().collapse(&self.id, is_folder);
    }

    pub fn on_click(&self, event: &ClickEvent) {
        let modifiers = modifiers_of(event);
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
        self.tree
            .state
            .write()
            .click(&self.id, is_folder, modifiers);
    }

    fn click_selection(&self, modifiers: Modifiers) {
        let rows = self.tree.rows.peek().clone();
        let mut anchor = self.tree.anchor.write();
        self.tree
            .state
            .write()
            .click_selection(&mut anchor, &self.id, modifiers, &rows);
    }

    fn on_double_click(&self) {
        let action = self.tree.data.read().on_double_click.clone();
        if let Some(action) = action {
            action(self.clone());
        }
    }

    pub fn is_drag_target(&self) -> bool {
        self.tree.state.read().is_drag_target(&self.id)
    }

    fn on_drag_start(&self) {
        let tree = self.tree;
        let has_selection = tree.has_selection();
        let rows = tree.rows.peek().clone();
        tree.update_if_changed(|state| state.drag_start(&self.id, has_selection, &rows));
    }

    fn on_drag_over(&self, x: f64, y: f64) {
        let tree = self.tree;
        let pointer_of = move |item_id: &str| tree.pointer_over(item_id, x, y);
        let now = now_ms();
        let mut memo = tree.drag_memo.get();
        let over = tree.with_drag_scene(|scene| {
            tree.update_if_changed(|state| {
                state.drag_over(&mut memo, scene, &pointer_of, &self.id, now)
            })
        });
        tree.drag_memo.set(memo);
        let opens_folder = over.is_some_and(|over| over.opens_folder);
        if opens_folder {
            self.open_later();
        }
    }

    fn open_later(&self) {
        let item = self.clone();
        let over = self.tree.drag_memo.peek().last_over.clone();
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

    fn on_drop(&self, x: f64, y: f64) {
        let tree = self.tree;
        let pointer_of = move |item_id: &str| tree.pointer_over(item_id, x, y);
        let mut memo = tree.drag_memo.get();
        let dropped = tree.with_drag_scene(|scene| {
            tree.update_if_changed(|state| state.drop_on(&mut memo, scene, &pointer_of, &self.id))
        });
        tree.drag_memo.set(memo);
        let Some(dropped) = dropped.flatten() else {
            return;
        };
        tree.hand_drop(dropped);
        tree.focus_row();
    }

    pub fn primary_action(&self) {
        let action = self.tree.data.read().on_primary_action.clone();
        if let Some(action) = action {
            action(self.clone());
        }
    }

    /// The handle that takes the focus when the keys reach the row.
    fn register(&self, handle: FocusHandle) {
        self.tree.handles.write().insert(self.id(), handle);
    }

    fn unregister(&self) {
        let handles = self.tree.handles.try_write();
        if let Ok(mut handles) = handles {
            handles.remove(&self.id);
        }
        let boxes = self.tree.boxes.try_write();
        if let Ok(mut boxes) = boxes {
            boxes.rows.remove(&self.id);
        }
    }
}

/// The rows being dragged belong to the tree with this state.
struct RowDrag(TreeInstance);

/// What follows the pointer while a row is dragged.
struct DragGhost(SharedString);

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py(px(6.0))
            .rounded(theme().radius_md)
            .bg(theme().card.opacity(0.9))
            .text_size(px(13.0))
            .text_color(theme().foreground)
            .child(self.0.clone())
    }
}

/// A text field binds Enter and Escape before any listener: while a row is renamed, the tree reads
/// the keys first.
#[track_caller]
fn use_renaming_keys(window: &mut Window, cx: &mut App, tree: TreeInstance, inside: &FocusHandle) {
    let keys = use_hook(window, cx, || CopyValue::new(None::<Subscription>));
    let is_listening = keys.peek().is_some();
    if is_listening {
        return;
    }
    let inside = inside.clone();
    let listening = cx.intercept_keystrokes(move |event, window, cx| {
        let is_ours = tree.is_renaming() && inside.contains_focused(window, cx);
        if !is_ours {
            return;
        }
        let pressed = KeyDownEvent {
            keystroke: event.keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        };
        let asked = control::asked_by(|| tree.on_key_down(&pressed));
        if asked.prevents_default {
            cx.stop_propagation();
        }
    });
    keys.set(Some(listening));
}

control! {
    TreeRoot as "tree" {
        options { tree: TreeInstance }
    }
}

impl RenderOnce for TreeRoot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tree = self.tree.expect("a tree takes the value of use_tree");
        tree.end_lost_drag(cx);
        let has_next_focus = tree.next_focus.get().is_some();
        if has_next_focus {
            window.defer(cx, move |window, cx| tree.give_focus(window, cx));
        }
        let inside = use_focus_handle(window, cx);
        use_renaming_keys(window, cx, tree, &inside);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Tree);
        let place = probe(move |bounds, _, _| {
            tree.boxes.write().tree = Some(page_box_of(bounds));
        });
        attributes
            .draw(cn([Look::new().relative(), self.look]))
            .track_focus(&inside.tab_stop(false))
            .capture_key_down(move |event, window, cx| {
                if tree.is_renaming() {
                    return;
                }
                let asked = control::handle(window, cx, || tree.on_key_down(event));
                if asked.prevents_default {
                    cx.stop_propagation();
                }
            })
            .when(tree.has_drag(), |rows| take_rows(rows, tree))
            .child(place)
            .children(self.children)
    }
}

fn take_rows(rows: Boxed, tree: TreeInstance) -> Boxed {
    rows.on_drag_move(move |event: &DragMoveEvent<RowDrag>, _, cx| {
        let is_own = event.drag(cx).0 == tree;
        if is_own {
            tree.on_drag_move(event.event.position);
        }
    })
    .on_drop(move |drag: &RowDrag, window, _| {
        let is_own = drag.0 == tree;
        if is_own {
            tree.on_drop(window.mouse_position());
        }
    })
}

control! {
    TreeItemRoot as "tree-item" {
        props { element: TreeItemElement = TreeItemElement::default() }
        options { item: TreeItemInstance }
    }
}

/// The outside address of a link row. The router of the app follows the others.
fn web_link_of(element: TreeItemElement) -> Option<String> {
    let TreeItemElement::Link(href) = element else {
        return None;
    };
    let is_outside = href.starts_with(WEB_LINK);
    is_outside.then_some(href)
}

impl RenderOnce for TreeItemRoot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let item = self.item.expect("a tree item takes an item of the tree");
        let tree = item.tree();
        let focus = use_focus_handle(window, cx);
        let focus = self
            .attributes
            .focus_of(window, cx, &focus, item.is_focused());
        item.register(focus.clone());
        let dropped = item.clone();
        use_drop(window, cx, move || dropped.unregister());
        let measured_id = item.id();
        let place = probe(move |bounds, _, _| {
            let row_box = page_box_of(bounds);
            tree.boxes.write().rows.insert(measured_id, row_box);
        });
        let clicked = item.clone();
        let dragged = item.clone();
        let web_link = web_link_of(self.element);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::TreeItem);
        attributes.set_default_label(Some(SharedString::from(item.name())));
        attributes
            .draw(cn([Look::new().relative(), self.look]))
            .aria_selected(item.is_selected())
            .when(item.is_folder(), |row| {
                row.aria_expanded(item.is_expanded())
                    .data("aria-expanded", item.is_expanded())
            })
            .when_some(item.meta(), |row, meta| {
                row.aria_level(meta.level + 1)
                    .aria_position_in_set(meta.pos_in_set + 1)
                    .aria_size_of_set(meta.set_size)
            })
            .track_focus(&focus)
            .on_click(move |event, _, cx| {
                clicked.on_click(event);
                let is_double_click = event.click_count() == 2;
                if is_double_click {
                    clicked.on_double_click();
                }
                if let Some(link) = &web_link {
                    cx.open_url(link);
                }
            })
            .when(tree.has_drag(), |row| {
                row.on_drag(RowDrag(tree), move |_, _, _, cx| {
                    dragged.on_drag_start();
                    let name = SharedString::from(dragged.name());
                    cx.new(|_| DragGhost(name))
                })
            })
            .child(place)
            .children(self.children)
    }
}
