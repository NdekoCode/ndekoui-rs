//! The rows and the open folders of the headless tree, as headless-tree
//! 1.8.0 builds them with the synchronous data loader, on the file tree of
//! ndekoui's tree demo.

use ndekoui_core::tree::{ItemMeta, TreeRows, TreeSource, TreeState, is_folder};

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
