use crate::composite::Modifiers;
use crate::motion::PageBox;
use crate::tree::{
    ItemMeta, KeyPress, TreeHotkey, TreeOutcome, TreeRows, TreeSource, TreeState, is_folder,
};

const TREE_HOTKEYS: [TreeHotkey; 6] = [
    TreeHotkey::FocusNextItem,
    TreeHotkey::FocusPreviousItem,
    TreeHotkey::ExpandOrDown,
    TreeHotkey::CollapseOrUp,
    TreeHotkey::FocusFirstItem,
    TreeHotkey::FocusLastItem,
];

const SELECTION_HOTKEYS: [HotkeySpec; 4] = [
    HotkeySpec::new(FeatureHotkey::ToggleSelectedItem, "Control+Space").preventing_default(),
    HotkeySpec::new(FeatureHotkey::SelectUpwards, "Shift+ArrowUp"),
    HotkeySpec::new(FeatureHotkey::SelectDownwards, "Shift+ArrowDown"),
    HotkeySpec::new(FeatureHotkey::SelectAll, "Control+KeyA").preventing_default(),
];

const EXPAND_ALL_HOTKEYS: [HotkeySpec; 2] = [
    HotkeySpec::new(FeatureHotkey::ExpandSelected, "Control+Shift+Plus"),
    HotkeySpec::new(FeatureHotkey::CollapseSelected, "Control+Shift+Minus"),
];

const SEARCH_HOTKEYS: [HotkeySpec; 5] = [
    HotkeySpec::new(FeatureHotkey::OpenSearch, "LetterOrNumber").preventing_default(),
    HotkeySpec::new(FeatureHotkey::CloseSearch, "Escape").allowing_input(),
    HotkeySpec::new(FeatureHotkey::SubmitSearch, "Enter").allowing_input(),
    HotkeySpec::new(FeatureHotkey::NextSearchItem, "ArrowDown")
        .allowing_input()
        .repeating(),
    HotkeySpec::new(FeatureHotkey::PreviousSearchItem, "ArrowUp")
        .allowing_input()
        .repeating(),
];

const RENAMING_HOTKEYS: [HotkeySpec; 3] = [
    HotkeySpec::new(FeatureHotkey::RenameItem, "F2"),
    HotkeySpec::new(FeatureHotkey::AbortRenaming, "Escape").allowing_input(),
    HotkeySpec::new(FeatureHotkey::CompleteRenaming, "Enter").allowing_input(),
];

const DRAG_HOTKEYS: [HotkeySpec; 5] = [
    HotkeySpec::new(FeatureHotkey::StartDrag, "Control+Shift+KeyD").preventing_default(),
    HotkeySpec::new(FeatureHotkey::DragUp, "ArrowUp").preventing_default(),
    HotkeySpec::new(FeatureHotkey::DragDown, "ArrowDown").preventing_default(),
    HotkeySpec::new(FeatureHotkey::CancelDrag, "Escape"),
    HotkeySpec::new(FeatureHotkey::CompleteDrag, "Enter").preventing_default(),
];

const REORDER_AREA: f64 = 0.3;

const HALF: f64 = 0.5;

pub const OPEN_ON_DROP_DELAY_MS: u64 = 800;

pub const DRAG_LEAVE_DELAY_MS: u64 = 100;

const DRAG_LINE_TOP_OFFSET: f64 = -1.0;

const DRAG_LINE_LEFT_OFFSET: f64 = -8.0;

const DRAG_LINE_HIDDEN: &str = "display:none";

const KEY_PREFIX: &str = "key";

const LETTER_PREFIX: &str = "Key";

const DIGIT_PREFIX: &str = "Digit";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FeatureSet {
    pub selection: bool,
    pub expand_all: bool,
    pub search: bool,
    pub renaming: bool,
    pub drag_and_drop: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeatureHotkey {
    Tree(TreeHotkey),
    ToggleSelectedItem,
    SelectUpwards,
    SelectDownwards,
    SelectAll,
    ExpandSelected,
    CollapseSelected,
    OpenSearch,
    CloseSearch,
    SubmitSearch,
    NextSearchItem,
    PreviousSearchItem,
    RenameItem,
    AbortRenaming,
    CompleteRenaming,
    StartDrag,
    DragUp,
    DragDown,
    CancelDrag,
    CompleteDrag,
    Custom(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HotkeySpec {
    pub name: FeatureHotkey,
    pub hotkey: &'static str,
    pub can_repeat: bool,
    pub prevents_default: bool,
    pub allows_input: bool,
}

impl HotkeySpec {
    pub const fn new(name: FeatureHotkey, hotkey: &'static str) -> Self {
        Self {
            name,
            hotkey,
            can_repeat: false,
            prevents_default: false,
            allows_input: false,
        }
    }

    const fn preventing_default(self) -> Self {
        Self {
            prevents_default: true,
            ..self
        }
    }

    const fn allowing_input(self) -> Self {
        Self {
            allows_input: true,
            ..self
        }
    }

    const fn repeating(self) -> Self {
        Self {
            can_repeat: true,
            ..self
        }
    }

    fn of_tree(hotkey: TreeHotkey) -> Self {
        Self {
            name: FeatureHotkey::Tree(hotkey),
            hotkey: hotkey.hotkey(),
            can_repeat: hotkey.can_repeat(),
            prevents_default: hotkey.prevents_default(),
            allows_input: false,
        }
    }
}

pub fn hotkeys_of(features: FeatureSet, custom: &[&'static str]) -> Vec<HotkeySpec> {
    let mut hotkeys: Vec<HotkeySpec> = TREE_HOTKEYS.into_iter().map(HotkeySpec::of_tree).collect();
    if features.selection {
        hotkeys.extend(SELECTION_HOTKEYS);
    }
    if features.expand_all {
        hotkeys.extend(EXPAND_ALL_HOTKEYS);
    }
    if features.search {
        hotkeys.extend(SEARCH_HOTKEYS);
    }
    if features.renaming {
        hotkeys.extend(RENAMING_HOTKEYS);
    }
    if features.drag_and_drop {
        hotkeys.extend(DRAG_HOTKEYS);
    }
    for (index, hotkey) in custom.iter().copied().enumerate() {
        let name = FeatureHotkey::Custom(index);
        let spec = HotkeySpec::new(name, hotkey);
        hotkeys.push(spec);
    }
    hotkeys
}

pub fn find_hotkey(
    press: &KeyPress,
    hotkeys: &[HotkeySpec],
    is_input_focused: bool,
    state: &TreeState,
) -> Option<HotkeySpec> {
    let found = hotkeys.iter().find(|spec| {
        let is_pressed = matches_keys(&press.held, spec.hotkey);
        is_pressed && spec.name.is_enabled(state)
    });
    let spec = found?;
    let is_blocked_input = is_input_focused && !spec.allows_input;
    if is_blocked_input {
        return None;
    }
    let is_blocked_repeat = !spec.can_repeat && !press.is_new_key;
    if is_blocked_repeat {
        return None;
    }
    Some(*spec)
}

impl FeatureHotkey {
    fn is_enabled(self, state: &TreeState) -> bool {
        let is_search_open = state.is_search_open();
        let is_renaming = state.renaming_item.is_some();
        let is_dragging = state.dnd.is_some();
        let moves_focus = !is_search_open && !is_dragging;
        match self {
            Self::Tree(TreeHotkey::FocusNextItem) => moves_focus,
            Self::Tree(TreeHotkey::FocusPreviousItem) => moves_focus,
            Self::OpenSearch => !is_search_open,
            Self::CloseSearch => is_search_open,
            Self::SubmitSearch => is_search_open,
            Self::NextSearchItem => is_search_open,
            Self::PreviousSearchItem => is_search_open,
            Self::AbortRenaming => is_renaming,
            Self::CompleteRenaming => is_renaming,
            Self::StartDrag => !is_dragging,
            Self::DragUp => is_dragging,
            Self::DragDown => is_dragging,
            Self::CancelDrag => is_dragging,
            Self::CompleteDrag => is_dragging,
            _ => true,
        }
    }
}

fn matches_keys(held: &[String], hotkey: &str) -> bool {
    let lowered = hotkey.to_lowercase();
    let supposed: Vec<&str> = lowered.split('+').collect();
    let is_same_count = held.len() == supposed.len();
    if !is_same_count {
        return false;
    }
    supposed.iter().all(|key| is_key_held(held, key))
}

fn is_key_held(held: &[String], key: &str) -> bool {
    if let Some(class) = KeyClass::of_name(key) {
        return held.iter().any(|pressed| class.contains(pressed));
    }
    let letter_code = format!("{KEY_PREFIX}{key}");
    held.iter().any(|pressed| {
        let lowered = pressed.to_lowercase();
        let is_key = lowered == key;
        let is_letter_code = lowered == letter_code;
        is_key || is_letter_code
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyClass {
    Letter,
    LetterOrNumber,
    Plus,
    Minus,
    Control,
    Shift,
    MetaOrControl,
    Enter,
}

impl KeyClass {
    fn of_name(name: &str) -> Option<Self> {
        match name {
            "letter" => Some(Self::Letter),
            "letterornumber" => Some(Self::LetterOrNumber),
            "plus" => Some(Self::Plus),
            "minus" => Some(Self::Minus),
            "control" => Some(Self::Control),
            "shift" => Some(Self::Shift),
            "metaorcontrol" => Some(Self::MetaOrControl),
            "enter" => Some(Self::Enter),
            _ => None,
        }
    }

    fn contains(self, code: &str) -> bool {
        match self {
            Self::Letter => is_letter_code(code),
            Self::LetterOrNumber => is_letter_or_number_code(code),
            Self::Plus => matches!(code, "NumpadAdd" | "Plus"),
            Self::Minus => matches!(code, "NumpadSubtract" | "Minus"),
            Self::Control => matches!(code, "ControlLeft" | "ControlRight"),
            Self::Shift => matches!(code, "ShiftLeft" | "ShiftRight"),
            Self::MetaOrControl => {
                matches!(
                    code,
                    "MetaLeft" | "MetaRight" | "ControlLeft" | "ControlRight"
                )
            }
            Self::Enter => matches!(code, "Enter" | "NumpadEnter"),
        }
    }
}

fn is_letter_code(code: &str) -> bool {
    let Some(rest) = code.strip_prefix(LETTER_PREFIX) else {
        return false;
    };
    let mut chars = rest.chars();
    let first = chars.next();
    let is_single = chars.next().is_none();
    let is_capital = first.is_some_and(|letter| letter.is_ascii_uppercase());
    is_capital && is_single
}

fn is_digit_code(code: &str) -> bool {
    let Some(rest) = code.strip_prefix(DIGIT_PREFIX) else {
        return false;
    };
    let mut chars = rest.chars();
    let first = chars.next();
    let is_single = chars.next().is_none();
    let is_digit = first.is_some_and(|digit| digit.is_ascii_digit());
    is_digit && is_single
}

fn is_letter_or_number_code(code: &str) -> bool {
    let is_letter = is_letter_code(code);
    is_letter || is_digit_code(code)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckedState {
    Checked,
    Unchecked,
    Indeterminate,
}

pub fn loaded_descendants(
    source: &dyn TreeSource,
    item_id: &str,
    includes_folders: bool,
) -> Vec<String> {
    let is_item_folder = source.is_item_folder(item_id);
    if !is_item_folder {
        return vec![item_id.to_string()];
    }
    let mut descendants = Vec::new();
    if includes_folders {
        descendants.push(item_id.to_string());
    }
    for child_id in source.children_of(item_id) {
        let below = loaded_descendants(source, &child_id, includes_folders);
        descendants.extend(below);
    }
    descendants
}

fn is_search_match(search: &str, name: &str) -> bool {
    if search.is_empty() {
        return false;
    }
    let lowered_name = name.to_lowercase();
    let lowered_search = search.to_lowercase();
    lowered_name.contains(&lowered_search)
}

#[derive(Clone, Copy)]
enum Step {
    Above,
    Below,
}

fn focused_id_of(state: &TreeState, rows: &TreeRows) -> Option<String> {
    if let Some(focused) = &state.focused_item {
        return Some(focused.clone());
    }
    let first = rows.first()?;
    Some(first.item_id.clone())
}

fn stepped_index_of(index: Option<usize>, step: Step) -> Option<usize> {
    match (step, index) {
        (Step::Above, Some(index)) => index.checked_sub(1),
        (Step::Above, None) => None,
        (Step::Below, Some(index)) => Some(index + 1),
        (Step::Below, None) => Some(0),
    }
}

fn sliced_ids(rows: &TreeRows, start: i64, end: i64) -> Vec<String> {
    let count = rows.len() as i64;
    let first = start_of_slice(start, count);
    let last = end.min(count);
    let mut ids = Vec::new();
    let mut index = first;
    while index < last {
        if let Some(meta) = rows.at(index as usize) {
            ids.push(meta.item_id.clone());
        }
        index += 1;
    }
    ids
}

fn start_of_slice(start: i64, count: i64) -> i64 {
    if start < 0 {
        let from_end = count + start;
        return from_end.max(0);
    }
    start
}

fn next_match_of(matches: &[String], rows: &TreeRows, from: i64, step: Step) -> Option<String> {
    if let Step::Below = step {
        let below = matches
            .iter()
            .find(|item_id| row_index_of(rows, item_id) > from);
        return below.cloned();
    }
    let mut upwards = matches.iter().rev();
    let above = upwards.find(|item_id| row_index_of(rows, item_id) < from);
    above.cloned()
}

fn row_ids_of(rows: &TreeRows) -> Vec<String> {
    let metas = rows.rows();
    metas.iter().map(|meta| meta.item_id.clone()).collect()
}

fn row_index_of(rows: &TreeRows, item_id: &str) -> i64 {
    let Some(meta) = rows.meta_of(item_id) else {
        return -1;
    };
    meta.index as i64
}

impl TreeState {
    pub fn is_selected(&self, item_id: &str) -> bool {
        self.selected_items.iter().any(|id| id == item_id)
    }

    pub fn select(&mut self, item_id: &str) {
        let is_selected = self.is_selected(item_id);
        if is_selected {
            return;
        }
        self.selected_items.push(item_id.to_string());
    }

    pub fn deselect(&mut self, item_id: &str) {
        self.selected_items.retain(|id| id != item_id);
    }

    pub fn toggle_select(&mut self, item_id: &str) {
        let is_selected = self.is_selected(item_id);
        if is_selected {
            self.deselect(item_id);
            return;
        }
        self.select(item_id);
    }

    pub fn select_up_to(
        &mut self,
        anchor: &mut Option<String>,
        item_id: &str,
        keeps_others: bool,
        rows: &TreeRows,
    ) {
        let Some(anchor_id) = anchor.clone() else {
            *anchor = Some(item_id.to_string());
            self.selected_items = vec![item_id.to_string()];
            return;
        };
        let index_a = row_index_of(rows, item_id);
        let index_b = row_index_of(rows, &anchor_id);
        let start = index_a.min(index_b);
        let end = index_a.max(index_b);
        let picked = sliced_ids(rows, start, end + 1);
        if !keeps_others {
            self.selected_items = picked;
            return;
        }
        for picked_id in picked {
            self.select(&picked_id);
        }
    }

    pub fn click_selection(
        &mut self,
        anchor: &mut Option<String>,
        item_id: &str,
        modifiers: Modifiers,
        rows: &TreeRows,
    ) {
        self.apply_click(anchor, item_id, modifiers, rows);
        if !modifiers.shift {
            *anchor = Some(item_id.to_string());
        }
    }

    fn apply_click(
        &mut self,
        anchor: &mut Option<String>,
        item_id: &str,
        modifiers: Modifiers,
        rows: &TreeRows,
    ) {
        let keeps_others = modifiers.control || modifiers.meta;
        if modifiers.shift {
            self.select_up_to(anchor, item_id, keeps_others, rows);
            return;
        }
        if keeps_others {
            self.toggle_select(item_id);
            return;
        }
        self.selected_items = vec![item_id.to_string()];
    }

    pub fn run_feature_hotkey(
        &mut self,
        hotkey: FeatureHotkey,
        rows: &TreeRows,
        source: &dyn TreeSource,
        root_item_id: &str,
    ) -> TreeOutcome {
        let folder_of = |item_id: &str| is_folder(source, root_item_id, item_id);
        match hotkey {
            FeatureHotkey::Tree(tree_hotkey) => self.run_hotkey(tree_hotkey, rows, &folder_of),
            FeatureHotkey::ToggleSelectedItem => self.toggle_focused(rows),
            FeatureHotkey::SelectUpwards => self.select_step(rows, Step::Above),
            FeatureHotkey::SelectDownwards => self.select_step(rows, Step::Below),
            FeatureHotkey::SelectAll => self.select_all(rows),
            FeatureHotkey::ExpandSelected => self.expand_selected(source, root_item_id),
            FeatureHotkey::CollapseSelected => self.collapse_selected(source, root_item_id),
            FeatureHotkey::CloseSearch => self.close_search(),
            FeatureHotkey::SubmitSearch => self.submit_search(rows),
            FeatureHotkey::NextSearchItem => self.step_search(rows, source, Step::Below),
            FeatureHotkey::PreviousSearchItem => self.step_search(rows, source, Step::Above),
            FeatureHotkey::RenameItem => self.rename_focused(rows, source),
            FeatureHotkey::AbortRenaming => self.abort_renaming(),
            FeatureHotkey::OpenSearch => TreeOutcome::default(),
            FeatureHotkey::CompleteRenaming => TreeOutcome::default(),
            FeatureHotkey::CancelDrag => self.stop_keyboard_drag(),
            FeatureHotkey::StartDrag => TreeOutcome::default(),
            FeatureHotkey::DragUp => TreeOutcome::default(),
            FeatureHotkey::DragDown => TreeOutcome::default(),
            FeatureHotkey::CompleteDrag => TreeOutcome::default(),
            FeatureHotkey::Custom(_) => TreeOutcome::default(),
        }
    }

    pub fn is_search_open(&self) -> bool {
        self.search.is_some()
    }

    pub fn search_value(&self) -> &str {
        self.search.as_deref().unwrap_or_default()
    }

    pub fn search_matches(&self, rows: &TreeRows, source: &dyn TreeSource) -> Vec<String> {
        let search = self.search_value();
        let metas = rows.rows();
        let matching = metas.iter().filter(|meta| {
            let name = source.name_of(&meta.item_id);
            is_search_match(search, &name)
        });
        matching.map(|meta| meta.item_id.clone()).collect()
    }

    pub fn is_matching_search(
        &self,
        item_id: &str,
        rows: &TreeRows,
        source: &dyn TreeSource,
    ) -> bool {
        let is_drawn = rows.meta_of(item_id).is_some();
        if !is_drawn {
            return false;
        }
        let name = source.name_of(item_id);
        is_search_match(self.search_value(), &name)
    }

    pub fn set_search(&mut self, search: Option<String>, rows: &TreeRows, source: &dyn TreeSource) {
        self.search = search;
        let matches = self.search_matches(rows, source);
        if let Some(first) = matches.first() {
            self.set_focused(first);
        }
    }

    pub fn close_search(&mut self) -> TreeOutcome {
        self.search = None;
        TreeOutcome { moves_focus: true }
    }

    fn submit_search(&mut self, rows: &TreeRows) -> TreeOutcome {
        let outcome = self.close_search();
        if let Some(focused) = focused_id_of(self, rows) {
            self.selected_items = vec![focused];
        }
        outcome
    }

    fn step_search(&mut self, rows: &TreeRows, source: &dyn TreeSource, step: Step) -> TreeOutcome {
        let matches = self.search_matches(rows, source);
        let focused = focused_id_of(self, rows);
        let focused_index = focused.map(|item_id| row_index_of(rows, &item_id));
        let from = focused_index.unwrap_or(-1);
        let found = next_match_of(&matches, rows, from, step);
        if let Some(item_id) = found {
            self.set_focused(&item_id);
        }
        TreeOutcome::default()
    }

    pub fn is_renaming(&self, item_id: &str) -> bool {
        self.renaming_item.as_deref() == Some(item_id)
    }

    pub fn start_renaming(&mut self, item_id: &str, name: String) {
        self.renaming_item = Some(item_id.to_string());
        self.renaming_value = name;
    }

    pub fn abort_renaming(&mut self) -> TreeOutcome {
        self.renaming_item = None;
        TreeOutcome { moves_focus: true }
    }

    pub fn complete_renaming(&mut self) -> Option<(String, String)> {
        let item_id = self.renaming_item.take()?;
        let value = self.renaming_value.clone();
        Some((item_id, value))
    }

    fn rename_focused(&mut self, rows: &TreeRows, source: &dyn TreeSource) -> TreeOutcome {
        if let Some(focused) = focused_id_of(self, rows) {
            let name = source.name_of(&focused);
            self.start_renaming(&focused, name);
        }
        TreeOutcome::default()
    }

    fn toggle_focused(&mut self, rows: &TreeRows) -> TreeOutcome {
        if let Some(focused) = focused_id_of(self, rows) {
            self.toggle_select(&focused);
        }
        TreeOutcome::default()
    }

    fn select_step(&mut self, rows: &TreeRows, step: Step) -> TreeOutcome {
        let Some(focused) = focused_id_of(self, rows) else {
            return TreeOutcome::default();
        };
        let index = rows.meta_of(&focused).map(|meta| meta.index);
        let next_index = stepped_index_of(index, step);
        let next = next_index.and_then(|next_index| rows.at(next_index));
        let Some(next) = next else {
            return TreeOutcome::default();
        };
        let next_id = next.item_id.clone();
        let is_focused_selected = self.is_selected(&focused);
        let is_next_selected = self.is_selected(&next_id);
        let shrinks = is_focused_selected && is_next_selected;
        if shrinks {
            self.deselect(&focused);
        } else {
            self.select(&next_id);
        }
        self.set_focused(&next_id);
        TreeOutcome { moves_focus: true }
    }

    fn select_all(&mut self, rows: &TreeRows) -> TreeOutcome {
        self.selected_items = row_ids_of(rows);
        TreeOutcome::default()
    }

    fn expand_selected(&mut self, source: &dyn TreeSource, root_item_id: &str) -> TreeOutcome {
        let selected = self.selected_items.clone();
        for item_id in selected {
            self.expand_all_from(source, root_item_id, &item_id);
        }
        TreeOutcome::default()
    }

    fn collapse_selected(&mut self, source: &dyn TreeSource, root_item_id: &str) -> TreeOutcome {
        let selected = self.selected_items.clone();
        for item_id in selected {
            self.collapse_all_from(source, root_item_id, &item_id);
        }
        TreeOutcome::default()
    }

    pub fn expand_all(&mut self, rows: &TreeRows, source: &dyn TreeSource, root_item_id: &str) {
        let ids = row_ids_of(rows);
        for item_id in ids {
            self.expand_all_from(source, root_item_id, &item_id);
        }
    }

    pub fn collapse_all(&mut self) {
        self.expanded_items.clear();
    }

    fn expand_all_from(&mut self, source: &dyn TreeSource, root_item_id: &str, item_id: &str) {
        let is_item_folder = is_folder(source, root_item_id, item_id);
        if !is_item_folder {
            return;
        }
        self.expand(item_id, is_item_folder);
        for child_id in source.children_of(item_id) {
            self.expand_all_from(source, root_item_id, &child_id);
        }
    }

    fn collapse_all_from(&mut self, source: &dyn TreeSource, root_item_id: &str, item_id: &str) {
        let is_open = self.is_expanded(item_id);
        if !is_open {
            return;
        }
        for child_id in source.children_of(item_id) {
            self.collapse_all_from(source, root_item_id, &child_id);
        }
        let is_item_folder = is_folder(source, root_item_id, item_id);
        self.collapse(item_id, is_item_folder);
    }

    pub fn checked_state(
        &self,
        source: &dyn TreeSource,
        root_item_id: &str,
        item_id: &str,
    ) -> CheckedState {
        let is_checked = self.checked_items.iter().any(|id| id == item_id);
        if is_checked {
            return CheckedState::Checked;
        }
        let is_item_folder = is_folder(source, root_item_id, item_id);
        if !is_item_folder {
            return CheckedState::Unchecked;
        }
        let leaves = loaded_descendants(source, item_id, false);
        if leaves.is_empty() {
            return CheckedState::Unchecked;
        }
        let checked_count = leaves.iter().filter(|leaf| self.is_checked(leaf)).count();
        let is_every_leaf = checked_count == leaves.len();
        if is_every_leaf {
            return CheckedState::Checked;
        }
        let is_some_leaf = checked_count > 0;
        if is_some_leaf {
            return CheckedState::Indeterminate;
        }
        CheckedState::Unchecked
    }

    fn is_checked(&self, item_id: &str) -> bool {
        self.checked_items.iter().any(|id| id == item_id)
    }

    pub fn toggle_checked(
        &mut self,
        source: &dyn TreeSource,
        root_item_id: &str,
        item_id: &str,
        can_check_folders: bool,
    ) {
        let state = self.checked_state(source, root_item_id, item_id);
        let is_item_folder = is_folder(source, root_item_id, item_id);
        let is_checked = state == CheckedState::Checked;
        if is_checked {
            self.set_unchecked(source, item_id, is_item_folder, can_check_folders);
            return;
        }
        self.set_checked(source, item_id, is_item_folder, can_check_folders);
    }

    fn set_checked(
        &mut self,
        source: &dyn TreeSource,
        item_id: &str,
        is_item_folder: bool,
        can_check_folders: bool,
    ) {
        if is_item_folder {
            let descendants = loaded_descendants(source, item_id, can_check_folders);
            self.checked_items.extend(descendants);
            return;
        }
        self.checked_items.push(item_id.to_string());
    }

    fn set_unchecked(
        &mut self,
        source: &dyn TreeSource,
        item_id: &str,
        is_item_folder: bool,
        can_check_folders: bool,
    ) {
        if is_item_folder {
            let descendants = loaded_descendants(source, item_id, can_check_folders);
            self.checked_items.retain(|id| {
                let is_below = descendants.contains(id);
                let is_item = id == item_id;
                !is_below && !is_item
            });
            return;
        }
        self.checked_items.retain(|id| id != item_id);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DragTarget {
    pub item_id: String,
    pub place: Option<DragPlace>,
}

impl DragTarget {
    fn inside(item_id: &str) -> Self {
        Self {
            item_id: item_id.to_string(),
            place: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DragPlace {
    pub child_index: usize,
    pub insertion_index: usize,
    pub drag_line_index: usize,
    pub drag_line_level: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DndState {
    pub dragged_items: Vec<String>,
    pub dragging_over_item: Option<String>,
    pub drag_target: Option<DragTarget>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssistiveDndState {
    #[default]
    None,
    Started,
    Dragging,
    Completed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DroppedRows {
    pub item_ids: Vec<String>,
    pub target: DragTarget,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragPointer {
    pub top_share: f64,
    pub left: f64,
}

impl DragPointer {
    pub const AWAY: Self = Self {
        top_share: HALF,
        left: 0.0,
    };

    pub fn over(row_box: PageBox, x: f64, y: f64) -> Self {
        let from_top = y - row_box.top;
        let top_share = from_top / row_box.height;
        let left = x - row_box.left;
        Self { top_share, left }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    ReorderAbove,
    ReorderBelow,
    MakeChild,
    Reparent(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DropCategory {
    Item,
    ExpandedFolder,
    LastInGroup,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DragMemo {
    pub last_over: Option<(String, Placement)>,
    pub allows_drop: bool,
    pub entered_at: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DragOver {
    pub prevents_default: bool,
    pub opens_folder: bool,
}

#[derive(Clone, Copy)]
pub struct DragScene<'a> {
    pub rows: &'a TreeRows,
    pub source: &'a dyn TreeSource,
    pub root_item_id: &'a str,
    pub can_reorder: bool,
    pub indent: f64,
}

struct DragLine {
    top: f64,
    left: f64,
    width: f64,
}

impl DragScene<'_> {
    fn parent_id_of(&self, item_id: &str) -> Option<String> {
        let meta = self.rows.meta_of(item_id)?;
        Some(meta.parent_id.clone())
    }

    fn is_inside(&self, item_id: &str, ancestor_id: &str) -> bool {
        let mut parent = self.parent_id_of(item_id);
        while let Some(parent_id) = parent {
            if parent_id == ancestor_id {
                return true;
            }
            parent = self.parent_id_of(&parent_id);
        }
        false
    }

    pub fn can_drop(&self, target: &DragTarget, dragged: &[String]) -> bool {
        let takes_rows = is_folder(self.source, self.root_item_id, &target.item_id);
        if !takes_rows {
            return false;
        }
        let lands_in_dragged = dragged.iter().any(|dragged_id| {
            let is_itself = *dragged_id == target.item_id;
            is_itself || self.is_inside(&target.item_id, dragged_id)
        });
        !lands_in_dragged
    }

    fn drop_category(&self, item_id: &str, state: &TreeState) -> DropCategory {
        let Some(meta) = self.rows.meta_of(item_id) else {
            return DropCategory::Item;
        };
        if state.is_expanded(item_id) {
            return DropCategory::ExpandedFolder;
        }
        let is_last = meta.pos_in_set + 1 == meta.set_size;
        if is_last {
            return DropCategory::LastInGroup;
        }
        DropCategory::Item
    }

    pub fn placement(
        &self,
        pointer: DragPointer,
        item_id: &str,
        state: &TreeState,
        can_make_child: bool,
    ) -> Placement {
        let inside = inside_placement_of(can_make_child);
        if !self.can_reorder {
            return inside;
        }
        let reorder_area = reorder_area_of(can_make_child);
        let is_at_top = pointer.top_share < reorder_area;
        let category = self.drop_category(item_id, state);
        if category == DropCategory::ExpandedFolder {
            return placement_at_open_folder(is_at_top, inside);
        }
        let is_last = category == DropCategory::LastInGroup;
        let mut left_of_last = None;
        if is_last {
            left_of_last = self.placement_left_of_last(pointer, item_id);
        }
        if let Some(placement) = left_of_last {
            return placement;
        }
        if is_at_top {
            return Placement::ReorderAbove;
        }
        let bottom_edge = 1.0 - reorder_area;
        let is_at_bottom = pointer.top_share > bottom_edge;
        if is_at_bottom {
            return Placement::ReorderBelow;
        }
        inside
    }

    fn placement_left_of_last(&self, pointer: DragPointer, item_id: &str) -> Option<Placement> {
        let meta = self.rows.meta_of(item_id)?;
        let level = meta.level as f64;
        let column = level * self.indent;
        let is_left_of_column = pointer.left < column;
        if !is_left_of_column {
            return None;
        }
        if pointer.top_share < HALF {
            return Some(Placement::ReorderAbove);
        }
        let below = self.rows.at(meta.index + 1);
        let min_level = below.map_or(0, |row| row.level);
        let columns = pointer.left / self.indent;
        let whole_columns = columns.floor();
        let pointed_columns = whole_columns.max(0.0);
        let pointed_level = pointed_columns as usize;
        let reparent_level = pointed_level.max(min_level);
        Some(Placement::Reparent(reparent_level))
    }

    fn insertion_index(&self, parent_id: &str, child_index: usize, dragged: &[String]) -> usize {
        let children = self.source.children_of(parent_id);
        let before = children.iter().take(child_index);
        let dragged_before = before
            .filter(|child_id| dragged.contains(*child_id))
            .count();
        child_index - dragged_before
    }

    fn ordered_target(
        &self,
        parent_id: &str,
        child_index: usize,
        line_index: usize,
        line_level: usize,
        dragged: &[String],
    ) -> DragTarget {
        let insertion_index = self.insertion_index(parent_id, child_index, dragged);
        let place = DragPlace {
            child_index,
            insertion_index,
            drag_line_index: line_index,
            drag_line_level: line_level,
        };
        DragTarget {
            item_id: parent_id.to_string(),
            place: Some(place),
        }
    }

    pub fn drag_target(
        &self,
        pointer_of: &dyn Fn(&str) -> DragPointer,
        item_id: &str,
        state: &TreeState,
    ) -> DragTarget {
        self.drag_target_with(pointer_of, item_id, state, self.can_reorder)
    }

    fn drag_target_with(
        &self,
        pointer_of: &dyn Fn(&str) -> DragPointer,
        item_id: &str,
        state: &TreeState,
        can_reorder: bool,
    ) -> DragTarget {
        let dragged = state.dragged_items();
        let item_target = DragTarget::inside(item_id);
        let Some(meta) = self.rows.meta_of(item_id) else {
            return item_target;
        };
        let parent_target = DragTarget::inside(&meta.parent_id);
        let can_become_sibling = self.can_drop(&parent_target, dragged);
        let can_make_child = self.can_drop(&item_target, dragged);
        let pointer = pointer_of(item_id);
        let placement = self.placement(pointer, item_id, state, can_make_child);
        let is_inside = placement == Placement::MakeChild;
        let is_unordered = !can_reorder;
        let lands_beside = !is_inside;
        if is_unordered && can_become_sibling && lands_beside {
            return self.parent_target_of(item_target, parent_target, dragged);
        }
        if is_inside {
            return item_target;
        }
        if !can_become_sibling {
            return self.drag_target_with(pointer_of, &meta.parent_id, state, false);
        }
        if let Placement::Reparent(level) = placement {
            return self.reparent_target(meta, level, dragged);
        }
        let below = below_offset_of(placement);
        let child_index = meta.pos_in_set + below;
        let line_index = meta.index + below;
        self.ordered_target(
            &meta.parent_id,
            child_index,
            line_index,
            meta.level,
            dragged,
        )
    }

    fn parent_target_of(
        &self,
        item_target: DragTarget,
        parent_target: DragTarget,
        dragged: &[String],
    ) -> DragTarget {
        let is_already_inside = dragged
            .iter()
            .any(|dragged_id| self.is_inside(dragged_id, &parent_target.item_id));
        if is_already_inside {
            return item_target;
        }
        parent_target
    }

    fn reparent_target(&self, meta: &ItemMeta, level: usize, dragged: &[String]) -> DragTarget {
        let line_index = meta.index + 1;
        let Some(above) = self.ancestor_at(meta, level) else {
            return DragTarget::inside(&meta.parent_id);
        };
        let child_index = above.pos_in_set + 1;
        self.ordered_target(&above.parent_id, child_index, line_index, level, dragged)
    }

    fn ancestor_at<'m>(&'m self, meta: &'m ItemMeta, level: usize) -> Option<&'m ItemMeta> {
        let mut current = meta;
        while current.level > level {
            current = self.rows.meta_of(&current.parent_id)?;
        }
        Some(current)
    }

    fn next_drag_target(
        &self,
        target: &DragTarget,
        is_up: bool,
        state: &TreeState,
    ) -> Option<DragTarget> {
        let Some(place) = target.place else {
            return self.next_after_row(&target.item_id, is_up, state);
        };
        let has_parent = self.rows.meta_of(&target.item_id).is_some();
        let above_index = place.drag_line_index.checked_sub(1);
        let targeted = above_index.and_then(|index| self.rows.at(index));
        let reparented =
            targeted.and_then(|row| self.reparent_step(row, place, is_up, has_parent, state));
        if reparented.is_some() {
            return reparented;
        }
        let next_index = next_line_row_of(place.drag_line_index, is_up)?;
        let row = self.rows.at(next_index)?;
        let row_target = DragTarget::inside(&row.item_id);
        Some(row_target)
    }

    fn reparent_step(
        &self,
        targeted: &ItemMeta,
        place: DragPlace,
        is_up: bool,
        has_parent: bool,
        state: &TreeState,
    ) -> Option<DragTarget> {
        let category = self.drop_category(&targeted.item_id, state);
        if category != DropCategory::LastInGroup {
            return None;
        }
        let dragged = state.dragged_items();
        let level = place.drag_line_level;
        let goes_in = is_up && level < targeted.level;
        if goes_in {
            let target = self.reparent_target(targeted, level + 1, dragged);
            return Some(target);
        }
        let below = self.rows.at(targeted.index + 1);
        let min_level = below.map_or(0, |row| row.level);
        let is_down = !is_up;
        let can_go_out = level > min_level;
        let goes_out = is_down && can_go_out && has_parent;
        if goes_out {
            let target = self.reparent_target(targeted, level - 1, dragged);
            return Some(target);
        }
        None
    }

    fn next_after_row(&self, item_id: &str, is_up: bool, state: &TreeState) -> Option<DragTarget> {
        let dragged = state.dragged_items();
        let meta = self.rows.meta_of(item_id)?;
        let direction = usize::from(!is_up);
        let line_index = meta.index + direction;
        let category = self.drop_category(item_id, state);
        let enters_folder = category == DropCategory::ExpandedFolder && !is_up;
        if enters_folder {
            let first_child = self.ordered_target(item_id, 0, line_index, meta.level + 1, dragged);
            return Some(first_child);
        }
        let child_index = meta.pos_in_set + direction;
        let beside = self.ordered_target(
            &meta.parent_id,
            child_index,
            line_index,
            meta.level,
            dragged,
        );
        Some(beside)
    }

    fn next_valid_target(
        &self,
        from: DragTarget,
        is_up: bool,
        state: &TreeState,
    ) -> Option<DragTarget> {
        let dragged = state.dragged_items();
        let mut previous = from;
        loop {
            let next = self.next_drag_target(&previous, is_up, state)?;
            let is_between_rows = next.place.is_some();
            let is_refused_order = !self.can_reorder && is_between_rows;
            let lands = !is_refused_order && self.can_drop(&next, dragged);
            if lands {
                return Some(next);
            }
            previous = next;
        }
    }

    fn drag_line(
        &self,
        place: DragPlace,
        box_of: &dyn Fn(&str) -> Option<PageBox>,
        tree_box: PageBox,
    ) -> Option<DragLine> {
        let level = place.drag_line_level as f64;
        let indent_offset = level * self.indent;
        if let Some(row) = self.rows.at(place.drag_line_index) {
            let row_box = box_of(&row.item_id)?;
            let line = line_at(row_box.top, row_box, tree_box, indent_offset);
            return Some(line);
        }
        let above_index = place.drag_line_index.checked_sub(1)?;
        let above = self.rows.at(above_index)?;
        let above_box = box_of(&above.item_id)?;
        let bottom = above_box.top + above_box.height;
        let line = line_at(bottom, above_box, tree_box, indent_offset);
        Some(line)
    }

    pub fn drag_line_style(
        &self,
        state: &TreeState,
        box_of: &dyn Fn(&str) -> Option<PageBox>,
        tree_box: Option<PageBox>,
    ) -> String {
        let place = state.drag_target().and_then(|target| target.place);
        let line = place.zip(tree_box);
        let drawn = line.and_then(|(place, tree_box)| self.drag_line(place, box_of, tree_box));
        let Some(line) = drawn else {
            return DRAG_LINE_HIDDEN.to_string();
        };
        let top = line.top + DRAG_LINE_TOP_OFFSET;
        let left = line.left + DRAG_LINE_LEFT_OFFSET;
        let width = line.width - DRAG_LINE_LEFT_OFFSET;
        format!("position:absolute;top:{top}px;left:{left}px;width:{width}px;pointer-events:none")
    }
}

fn inside_placement_of(can_make_child: bool) -> Placement {
    if can_make_child {
        return Placement::MakeChild;
    }
    Placement::ReorderBelow
}

fn reorder_area_of(can_make_child: bool) -> f64 {
    if can_make_child {
        return REORDER_AREA;
    }
    HALF
}

fn placement_at_open_folder(is_at_top: bool, inside: Placement) -> Placement {
    if is_at_top {
        return Placement::ReorderAbove;
    }
    inside
}

fn below_offset_of(placement: Placement) -> usize {
    if placement == Placement::ReorderAbove {
        return 0;
    }
    1
}

fn next_line_row_of(drag_line_index: usize, is_up: bool) -> Option<usize> {
    if is_up {
        return drag_line_index.checked_sub(1);
    }
    Some(drag_line_index)
}

fn line_at(top: f64, row_box: PageBox, tree_box: PageBox, indent_offset: f64) -> DragLine {
    let row_left = row_box.left + indent_offset;
    DragLine {
        top: top - tree_box.top,
        left: row_left - tree_box.left,
        width: row_box.width - indent_offset,
    }
}

impl TreeState {
    pub fn dragged_items(&self) -> &[String] {
        let Some(dnd) = &self.dnd else {
            return &[];
        };
        &dnd.dragged_items
    }

    pub fn drag_target(&self) -> Option<&DragTarget> {
        let dnd = self.dnd.as_ref()?;
        dnd.drag_target.as_ref()
    }

    pub fn is_drag_target(&self, item_id: &str) -> bool {
        let target = self.drag_target();
        target.is_some_and(|target| target.item_id == item_id)
    }

    pub fn drag_start(&mut self, item_id: &str, has_selection: bool, rows: &TreeRows) {
        let focused = focused_id_of(self, rows);
        let mut dragged = self.picked_items(has_selection, focused.clone());
        let is_picked = dragged.iter().any(|picked_id| picked_id == item_id);
        if !is_picked {
            dragged = vec![item_id.to_string()];
        }
        let overwrites_selection = !is_picked && has_selection;
        if overwrites_selection {
            self.selected_items = dragged.clone();
        }
        self.dnd = Some(DndState {
            dragged_items: dragged,
            dragging_over_item: focused,
            drag_target: None,
        });
    }

    fn picked_items(&self, has_selection: bool, focused: Option<String>) -> Vec<String> {
        if has_selection {
            return self.selected_items.clone();
        }
        focused.into_iter().collect()
    }

    pub fn drag_over(
        &mut self,
        memo: &mut DragMemo,
        scene: &DragScene,
        pointer_of: &dyn Fn(&str) -> DragPointer,
        item_id: &str,
        now: f64,
    ) -> DragOver {
        let pointer = pointer_of(item_id);
        let placement = scene.placement(pointer, item_id, self, true);
        let over = Some((item_id.to_string(), placement));
        let is_same_place = memo.last_over == over;
        if is_same_place {
            return DragOver {
                prevents_default: memo.allows_drop,
                opens_folder: false,
            };
        }
        memo.last_over = over;
        memo.entered_at = now;
        let opens_folder = self.opens_on_hover(scene, item_id, placement);
        let target = scene.drag_target(pointer_of, item_id, self);
        let dragged = self.dragged_items();
        let has_dragged = !dragged.is_empty();
        let can_land = has_dragged && scene.can_drop(&target, dragged);
        memo.allows_drop = can_land;
        if !can_land {
            return DragOver {
                prevents_default: false,
                opens_folder,
            };
        }
        if let Some(dnd) = self.dnd.as_mut() {
            dnd.drag_target = Some(target);
            dnd.dragging_over_item = Some(item_id.to_string());
        }
        DragOver {
            prevents_default: true,
            opens_folder,
        }
    }

    fn opens_on_hover(&self, scene: &DragScene, item_id: &str, placement: Placement) -> bool {
        let is_item_folder = is_folder(scene.source, scene.root_item_id, item_id);
        let is_closed = !self.is_expanded(item_id);
        let lands_inside = placement == Placement::MakeChild;
        is_item_folder && is_closed && lands_inside
    }

    pub fn drag_leave(&mut self, memo: &mut DragMemo, now: f64) {
        let delay = DRAG_LEAVE_DELAY_MS as f64;
        let waited_until = memo.entered_at + delay;
        let is_recent = waited_until >= now;
        if is_recent {
            return;
        }
        memo.last_over = None;
        let Some(dnd) = self.dnd.as_mut() else {
            return;
        };
        dnd.dragging_over_item = None;
        dnd.drag_target = None;
    }

    pub fn drop_on(
        &mut self,
        memo: &mut DragMemo,
        scene: &DragScene,
        pointer_of: &dyn Fn(&str) -> DragPointer,
        item_id: &str,
    ) -> Option<DroppedRows> {
        let target = scene.drag_target(pointer_of, item_id, self);
        let dragged = self.dragged_items().to_vec();
        let has_dragged = !dragged.is_empty();
        let is_valid = has_dragged && scene.can_drop(&target, &dragged);
        self.dnd = Some(DndState::default());
        if !is_valid {
            return None;
        }
        memo.last_over = None;
        if let Some(first) = dragged.first() {
            self.set_focused(first);
        }
        self.dnd = None;
        Some(DroppedRows {
            item_ids: dragged,
            target,
        })
    }

    pub fn drop_on_root(&self, memo: &mut DragMemo, scene: &DragScene) -> Option<DroppedRows> {
        let target = DragTarget::inside(scene.root_item_id);
        let dragged = self.dragged_items().to_vec();
        let has_dragged = !dragged.is_empty();
        let is_valid = has_dragged && scene.can_drop(&target, &dragged);
        if !is_valid {
            return None;
        }
        memo.last_over = None;
        Some(DroppedRows {
            item_ids: dragged,
            target,
        })
    }

    pub fn start_keyboard_drag(&mut self, scene: &DragScene) {
        let focused = focused_id_of(self, scene.rows);
        let mut dragged = self.selected_items.clone();
        if let Some(focused_id) = &focused {
            let is_dragged = dragged.contains(focused_id);
            if !is_dragged {
                dragged.push(focused_id.clone());
            }
        }
        self.dnd = Some(DndState {
            dragged_items: dragged,
            ..DndState::default()
        });
        let Some(focused_id) = focused else {
            return;
        };
        let from = DragTarget::inside(&focused_id);
        let Some(target) = scene.next_valid_target(from, false, self) else {
            return;
        };
        if let Some(dnd) = self.dnd.as_mut() {
            dnd.drag_target = Some(target);
        }
        self.assistive_dnd_state = AssistiveDndState::Started;
    }

    pub fn move_drag(&mut self, scene: &DragScene, is_up: bool) {
        let current = self.drag_target().cloned();
        let Some(from) = current else {
            return;
        };
        let Some(target) = scene.next_valid_target(from, is_up, self) else {
            return;
        };
        let lands_inside = target.place.is_none();
        let target_id = target.item_id.clone();
        if let Some(dnd) = self.dnd.as_mut() {
            dnd.drag_target = Some(target);
        }
        self.assistive_dnd_state = AssistiveDndState::Dragging;
        if lands_inside {
            self.set_focused(&target_id);
        }
    }

    pub fn complete_keyboard_drag(&mut self, scene: &DragScene) -> Option<DroppedRows> {
        let target = self.drag_target().cloned()?;
        let dragged = self.dragged_items().to_vec();
        let can_land = scene.can_drop(&target, &dragged);
        if !can_land {
            return None;
        }
        self.dnd = None;
        if let Some(first) = dragged.first() {
            self.set_focused(first);
        }
        self.assistive_dnd_state = AssistiveDndState::Completed;
        Some(DroppedRows {
            item_ids: dragged,
            target,
        })
    }

    pub fn stop_keyboard_drag(&mut self) -> TreeOutcome {
        self.dnd = None;
        self.assistive_dnd_state = AssistiveDndState::None;
        TreeOutcome::default()
    }
}
