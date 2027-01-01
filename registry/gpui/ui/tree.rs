#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    Bounds, ClickEvent, Context, DragMoveEvent, FocusHandle, KeyDownEvent, Keystroke, Pixels,
    Point, Render, Role, canvas,
};
use ndekoui_gpui::control::Attributes;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::motion::PageBox;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::theme;
use ndekoui_gpui::time::{now_ms, wait_ms};
pub use ndekoui_gpui::tree::{
    AssistiveDndState, CheckedState, DragPlace, DragTarget, ItemMeta, Modifiers, TreeState,
};
use ndekoui_gpui::tree::{
    DRAG_LEAVE_DELAY_MS, DragMemo, DragPointer, DragScene, DroppedRows, FeatureHotkey, FeatureSet,
    HotkeySpec, KeyInput, OPEN_ON_DROP_DELAY_MS, Placement, PressedKeys, TreeRows, TreeSource,
    find_hotkey, hotkeys_of, is_folder,
};

const DEFAULT_INDENT: f64 = 20.0;

const ITEM_GROUP: &str = "tree-item";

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
ndekoui_gpui::default_new!(Tree);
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
ndekoui_gpui::default_new!(TreeItem);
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
ndekoui_gpui::default_new!(TreeItemLabel);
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
ndekoui_gpui::default_new!(TreeDragLine);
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

#[derive(Clone, Copy)]
struct LineBox {
    left: f64,
    top: f64,
    width: f64,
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

    pub fn on_key_down(&self, event: &KeyDownEvent, cx: &mut App) {
        let is_renaming = self.state.peek().renaming_item.is_some();
        self.dispatch_key_down(event, is_renaming, cx);
    }

    pub fn on_search_key_down(&self, event: &KeyDownEvent, cx: &mut App) {
        self.dispatch_key_down(event, true, cx);
    }

    fn dispatch_key_down(&self, event: &KeyDownEvent, is_input_focused: bool, cx: &mut App) {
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
            cx.stop_propagation();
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

    /// Where the drag line stands, counted from the corner of the tree.
    fn drag_line(&self) -> Option<LineBox> {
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
        Some(LineBox {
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

#[derive(Clone)]
struct TreeContext {
    indent: f64,
    tree: Option<TreeInstance>,
    current_item: Option<TreeItemInstance>,
}

fn label_look(item: &TreeItemInstance) -> Look {
    let tree = item.tree();
    let wash = theme().foreground.opacity(0.05);
    let halo = theme().ring.opacity(0.25);
    let mut look = Look::new()
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(theme().radius_md)
        .px_2()
        .py(px(6.0))
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(wash))
        .group_focus_visible(ITEM_GROUP, move |look| look.ring(px(3.0), halo))
        .svg_look(|look| look.flex_shrink_0())
        .svg_default(|look| look.size_4());
    if !item.is_folder() {
        look = look.pl(px(30.0));
    }
    let is_selected = tree.has_selection() && item.is_selected();
    if is_selected {
        let tint = theme().primary.opacity(0.08);
        look = look
            .bg(tint)
            .text_color(theme().foreground)
            .hover(move |look| look.bg(tint));
    }
    let is_drag_target = tree.has_drag() && item.is_drag_target();
    if is_drag_target {
        look = look.bg(theme().primary.opacity(0.1));
    }
    let is_matching = tree.has_search() && item.is_matching_search();
    if is_matching {
        let tint = theme().warning.opacity(0.15);
        look = look.bg(tint).hover(move |look| look.bg(tint));
    }
    look
}

fn chevron_look(is_expanded: bool) -> Look {
    let look = Look::new()
        .size_4()
        .text_color(theme().muted_foreground)
        .transition(Moves::MOVE, 200, Curve::OutStrong);
    if is_expanded {
        return look.rotate(0.0);
    }
    look.rotate(-90.0)
}

pub struct Tree {
    key: Key,
    tree: Option<TreeInstance>,
    indent: f64,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(Tree);
ndekoui_gpui::attributes!(Tree);

impl Tree {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tree: None,
            indent: DEFAULT_INDENT,
            look: Look::new(),
            attributes: Attributes::new("tree"),
            children: Vec::new(),
        }
    }

    pub fn tree(mut self, tree: TreeInstance) -> Self {
        self.tree = Some(tree);
        self
    }

    pub fn indent(mut self, indent: f64) -> Self {
        self.indent = indent;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Tree {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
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

impl RenderOnce for Tree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tree = self.tree.expect("a tree takes the value of use_tree");
        tree.end_lost_drag(cx);
        let has_next_focus = tree.next_focus.get().is_some();
        if has_next_focus {
            window.defer(cx, move |window, cx| tree.give_focus(window, cx));
        }
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Tree);
        let context = TreeContext {
            indent: self.indent,
            tree: Some(tree),
            current_item: None,
        };
        let has_drag = tree.has_drag();
        let probe = canvas(
            move |bounds, _, _| tree.boxes.write().tree = Some(page_box_of(bounds)),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let look = Look::new()
            .relative()
            .flex()
            .flex_col()
            .var("tree-indent", px(self.indent as f32));
        let rows = attributes
            .draw(cn([look, self.look]))
            .capture_key_down(move |event, _, cx| tree.on_key_down(event, cx))
            .when(has_drag, |rows| {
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
            })
            .child(probe)
            .children(self.children);
        provide(context, rows)
    }
}

pub struct TreeItem {
    key: Key,
    item: Option<TreeItemInstance>,
    element: TreeItemElement,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(TreeItem);
ndekoui_gpui::attributes!(TreeItem);

impl TreeItem {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            item: None,
            element: TreeItemElement::default(),
            look: Look::new(),
            attributes: Attributes::new("tree-item"),
            children: Vec::new(),
        }
    }

    pub fn item(mut self, item: TreeItemInstance) -> Self {
        self.item = Some(item);
        self
    }

    pub fn element(mut self, element: TreeItemElement) -> Self {
        self.element = element;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for TreeItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TreeItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let item = self.item.expect("a tree item takes an item of the tree");
        let tree = item.tree();
        let around = try_use_context::<TreeContext>(window, cx);
        let indent = around.map_or(DEFAULT_INDENT, |context| context.indent);
        let context = TreeContext {
            indent,
            tree: Some(tree),
            current_item: Some(item.clone()),
        };
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let is_focused = item.is_focused();
        let focus = focus.read(cx).clone().tab_index(0).tab_stop(is_focused);
        tree.handles.write().insert(item.id.clone(), focus.clone());
        let dropped = item.clone();
        use_drop(window, cx, move || dropped.unregister());
        let meta = item.meta();
        let level = meta.as_ref().map(|meta| meta.level).unwrap_or_default();
        let is_folder = item.is_folder();
        let is_expanded = item.is_expanded();
        let measured_id = item.id.clone();
        let probe = canvas(
            move |bounds, _, _| {
                let row_box = page_box_of(bounds);
                tree.boxes.write().rows.insert(measured_id, row_box);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let clicked = item.clone();
        let href = match self.element {
            TreeItemElement::Link(href) => Some(href),
            TreeItemElement::Button | TreeItemElement::Div => None,
        };
        let web_link = href.filter(|href| href.starts_with(WEB_LINK));
        let has_drag = tree.has_drag();
        let dragged = item.clone();
        let padding = level as f64 * indent;
        let look = Look::new()
            .relative()
            .group(ITEM_GROUP)
            .pl(px(padding as f32))
            .select_none()
            .var("tree-padding", px(padding as f32))
            .not_last(|look| look.pb(px(2.0)));
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::TreeItem);
        attributes.set_default_label(Some(SharedString::from(item.name())));
        let row = attributes
            .draw(cn([look, self.look]))
            .aria_selected(item.is_selected())
            .when(is_folder, |row| row.aria_expanded(is_expanded))
            .when_some(meta, |row, meta| {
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
            .when(has_drag, |row| {
                row.on_drag(RowDrag(tree), move |_, _, _, cx| {
                    dragged.on_drag_start();
                    let name = SharedString::from(dragged.name());
                    cx.new(|_| DragGhost(name))
                })
            })
            .data("focus=true", is_focused)
            .data("folder=true", is_folder)
            .data("selected=true", tree.has_selection() && item.is_selected())
            .data("drag-target=true", tree.has_drag() && item.is_drag_target())
            .data(
                "search-match=true",
                tree.has_search() && item.is_matching_search(),
            )
            .child(probe)
            .children(self.children);
        provide(context, row)
    }
}

pub struct TreeItemLabel {
    key: Key,
    item: Option<TreeItemInstance>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(TreeItemLabel);

impl TreeItemLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            item: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn item(mut self, item: impl Into<Option<TreeItemInstance>>) -> Self {
        self.item = item.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for TreeItemLabel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TreeItemLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let around = try_use_context::<TreeContext>(window, cx);
        let context_item = around.and_then(|context| context.current_item);
        let shown_item = self.item.or(context_item);
        let Some(item) = shown_item else {
            return div().into_any_element();
        };
        let chevron = item
            .is_folder()
            .then(|| ChevronDownIcon::new().look(chevron_look(item.is_expanded())));
        let has_children = !self.children.is_empty();
        let name = (!has_children).then(|| item.name());
        div()
            .look(cn([label_look(&item), self.look]))
            .data("slot=tree-item-label", true)
            .children(chevron)
            .children(self.children)
            .children(name)
            .into_any_element()
    }
}

pub struct TreeDragLine {
    key: Key,
    look: Look,
}

component!(TreeDragLine);

impl TreeDragLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for TreeDragLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let around = try_use_context::<TreeContext>(window, cx);
        let tree = around.and_then(|context| context.tree);
        let line = tree.and_then(|tree| tree.drag_line());
        let Some(line) = line else {
            return div().into_any_element();
        };
        let look = Look::new()
            .absolute()
            .left(px(line.left as f32))
            .top(px(line.top as f32))
            .w(px(line.width as f32))
            .h(px(2.0))
            .bg(theme().primary);
        let knob = div()
            .absolute()
            .top(px(-3.0))
            .left_0()
            .size_2()
            .rounded_full()
            .border_2()
            .border_color(theme().primary)
            .bg(theme().background);
        div()
            .look(cn([look, self.look]))
            .child(knob)
            .into_any_element()
    }
}
