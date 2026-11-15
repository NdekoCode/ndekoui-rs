//! The rows, the open folders and the hotkeys of the headless tree, as
//! headless-tree 1.8.0 behaves with the synchronous data loader and the core
//! hotkeys, on the file tree of ndekoui's tree demo.

use ndekoui_core::tree::{
    ItemMeta, KeyInput, PressedKeys, TreeHotkey, TreeRows, TreeSource, TreeState, is_folder,
};

const ROOT: &str = "website";

/// The demo's files: each item with its children.
const FILES: [(&str, &[&str]); 11] = [
    ("website", &["app", "components", "public"]),
    ("app", &["pricing", "layout", "page"]),
    ("pricing", &["pricing-page"]),
    ("pricing-page", &[]),
    ("layout", &[]),
    ("page", &[]),
    ("components", &["hero", "footer"]),
    ("hero", &[]),
    ("footer", &[]),
    ("public", &["logo"]),
    ("logo", &[]),
];

struct Files;

impl TreeSource for Files {
    fn children_of(&self, item_id: &str) -> Vec<String> {
        let found = FILES.iter().find(|(id, _)| *id == item_id);
        let Some((_, children)) = found else {
            return Vec::new();
        };
        children.iter().map(|child| child.to_string()).collect()
    }

    fn is_item_folder(&self, item_id: &str) -> bool {
        let children = self.children_of(item_id);
        !children.is_empty()
    }
}

/// A tree whose folder `a` holds itself.
struct Looping;

impl TreeSource for Looping {
    fn children_of(&self, item_id: &str) -> Vec<String> {
        let is_root = item_id == "root";
        if is_root {
            return vec!["a".to_string()];
        }
        vec!["a".to_string(), "b".to_string()]
    }

    fn is_item_folder(&self, item_id: &str) -> bool {
        item_id == "a"
    }
}

fn rows_of(state: &TreeState) -> TreeRows {
    TreeRows::build(&Files, ROOT, &state.expanded_items)
}

fn ids_of(rows: &TreeRows) -> Vec<&str> {
    rows.rows()
        .iter()
        .map(|meta| meta.item_id.as_str())
        .collect()
}

fn folder(item_id: &str) -> bool {
    is_folder(&Files, ROOT, item_id)
}

fn demo_state() -> TreeState {
    TreeState::with_expanded(&["app", "pricing"])
}

fn press(code: &str) -> KeyInput<'_> {
    KeyInput {
        code,
        key: code,
        is_input_focused: false,
    }
}

#[test]
fn the_rows_follow_the_open_folders() {
    let rows = rows_of(&demo_state());

    let expected = [
        "app",
        "pricing",
        "pricing-page",
        "layout",
        "page",
        "components",
        "public",
    ];
    assert_eq!(ids_of(&rows), expected);
}

#[test]
fn each_row_knows_its_place() {
    let rows = rows_of(&demo_state());

    let pricing_page = rows.meta_of("pricing-page").expect("drawn");
    let expected = ItemMeta {
        item_id: "pricing-page".to_string(),
        parent_id: "pricing".to_string(),
        level: 2,
        index: 2,
        set_size: 1,
        pos_in_set: 0,
    };
    assert_eq!(pricing_page, &expected);
    let public = rows.meta_of("public").expect("drawn");
    assert_eq!(public.parent_id, ROOT);
    assert_eq!(public.level, 0);
    assert_eq!(public.set_size, 3);
    assert_eq!(public.pos_in_set, 2);
    assert_eq!(public.index, 6);
}

#[test]
fn a_closed_folder_hides_its_children() {
    let state = TreeState::with_expanded(&["pricing"]);
    let rows = rows_of(&state);

    assert_eq!(ids_of(&rows), ["app", "components", "public"]);
    assert!(rows.meta_of("pricing-page").is_none());
}

#[test]
fn a_circular_reference_is_skipped() {
    let expanded = vec!["a".to_string()];
    let rows = TreeRows::build(&Looping, "root", &expanded);

    assert_eq!(ids_of(&rows), ["a", "b"]);
}

#[test]
fn the_root_is_a_folder() {
    assert!(folder(ROOT));
    assert!(folder("app"));
    assert!(!folder("layout"));
}

#[test]
fn a_file_neither_opens_nor_closes() {
    let mut state = demo_state();

    state.expand("layout", false);
    state.collapse("app", false);
    assert_eq!(state.expanded_items, ["app", "pricing"]);
}

#[test]
fn each_key_names_its_hotkey() {
    let mut keys = PressedKeys::default();
    let names = [
        ("ArrowDown", TreeHotkey::FocusNextItem),
        ("ArrowUp", TreeHotkey::FocusPreviousItem),
        ("ArrowRight", TreeHotkey::ExpandOrDown),
        ("ArrowLeft", TreeHotkey::CollapseOrUp),
        ("Home", TreeHotkey::FocusFirstItem),
        ("End", TreeHotkey::FocusLastItem),
    ];

    for (code, hotkey) in names {
        let found = keys.key_down(press(code));
        assert_eq!(found, Some(hotkey));
        keys.key_up(code, code);
    }
    assert!(keys.keys().is_empty());
}

#[test]
fn only_the_vertical_arrows_stop_the_scroll() {
    assert!(TreeHotkey::FocusNextItem.prevents_default());
    assert!(TreeHotkey::FocusPreviousItem.prevents_default());
    assert!(!TreeHotkey::ExpandOrDown.prevents_default());
    assert!(!TreeHotkey::CollapseOrUp.prevents_default());
    assert!(!TreeHotkey::FocusFirstItem.prevents_default());
    assert!(!TreeHotkey::FocusLastItem.prevents_default());
}

#[test]
fn other_keys_are_silent() {
    let mut keys = PressedKeys::default();

    assert_eq!(keys.key_down(press("Enter")), None);
    keys.key_up("Enter", "Enter");
    assert_eq!(keys.key_down(press("KeyA")), None);
}

#[test]
fn a_held_modifier_silences_the_arrows() {
    let mut keys = PressedKeys::default();

    assert_eq!(keys.key_down(press("ShiftLeft")), None);
    assert_eq!(keys.key_down(press("ArrowDown")), None);
    keys.key_up("ArrowDown", "ArrowDown");
    keys.key_up("ShiftLeft", "Shift");
    let found = keys.key_down(press("ArrowDown"));
    assert_eq!(found, Some(TreeHotkey::FocusNextItem));
}

#[test]
fn a_held_arrow_repeats_but_home_does_not() {
    let mut keys = PressedKeys::default();

    let first = keys.key_down(press("ArrowDown"));
    let repeat = keys.key_down(press("ArrowDown"));
    assert_eq!(first, Some(TreeHotkey::FocusNextItem));
    assert_eq!(repeat, Some(TreeHotkey::FocusNextItem));
    keys.key_up("ArrowDown", "ArrowDown");
    let home = keys.key_down(press("Home"));
    let home_repeat = keys.key_down(press("Home"));
    assert_eq!(home, Some(TreeHotkey::FocusFirstItem));
    assert_eq!(home_repeat, None);
}

#[test]
fn releasing_a_modifier_forgets_the_other_keys() {
    let mut keys = PressedKeys::default();

    keys.key_down(press("MetaLeft"));
    keys.key_down(press("KeyC"));
    keys.key_up("MetaLeft", "Meta");
    assert!(keys.keys().is_empty());
    let found = keys.key_down(press("ArrowUp"));
    assert_eq!(found, Some(TreeHotkey::FocusPreviousItem));
}

#[test]
fn a_missing_code_falls_back_to_the_key() {
    let mut keys = PressedKeys::default();
    let unidentified = KeyInput {
        code: "Unidentified",
        key: "ArrowLeft",
        is_input_focused: false,
    };
    let empty = KeyInput {
        code: "",
        key: "End",
        is_input_focused: false,
    };

    assert_eq!(keys.key_down(unidentified), Some(TreeHotkey::CollapseOrUp));
    keys.key_up("Unidentified", "ArrowLeft");
    assert_eq!(keys.key_down(empty), Some(TreeHotkey::FocusLastItem));
}

#[test]
fn an_input_keeps_its_keys() {
    let mut keys = PressedKeys::default();
    let in_input = KeyInput {
        code: "ArrowDown",
        key: "ArrowDown",
        is_input_focused: true,
    };

    assert_eq!(keys.key_down(in_input), None);
    assert!(keys.keys().is_empty());
}

#[test]
fn the_window_focus_forgets_every_key() {
    let mut keys = PressedKeys::default();

    keys.key_down(press("KeyA"));
    keys.clear();
    let found = keys.key_down(press("ArrowRight"));
    assert_eq!(found, Some(TreeHotkey::ExpandOrDown));
}
