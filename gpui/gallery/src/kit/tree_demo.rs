use std::rc::Rc;

use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{TreeConfig, TreeDataLoader, TreeState};

use crate::components::ui::tree::{Tree, TreeItem, TreeItemLabel, use_tree};

struct FileNode {
    name: &'static str,
    children: &'static [&'static str],
}

const FILES: [(&str, FileNode); 11] = [
    (
        "website",
        FileNode {
            name: "website",
            children: &["app", "components", "public"],
        },
    ),
    (
        "app",
        FileNode {
            name: "app",
            children: &["pricing", "layout", "page"],
        },
    ),
    (
        "pricing",
        FileNode {
            name: "pricing",
            children: &["pricing-page"],
        },
    ),
    (
        "pricing-page",
        FileNode {
            name: "page.tsx",
            children: &[],
        },
    ),
    (
        "layout",
        FileNode {
            name: "layout.tsx",
            children: &[],
        },
    ),
    (
        "page",
        FileNode {
            name: "page.tsx",
            children: &[],
        },
    ),
    (
        "components",
        FileNode {
            name: "components",
            children: &["hero", "footer"],
        },
    ),
    (
        "hero",
        FileNode {
            name: "hero.tsx",
            children: &[],
        },
    ),
    (
        "footer",
        FileNode {
            name: "footer.tsx",
            children: &[],
        },
    ),
    (
        "public",
        FileNode {
            name: "public",
            children: &["logo"],
        },
    ),
    (
        "logo",
        FileNode {
            name: "logo.svg",
            children: &[],
        },
    ),
];

const MISSING: FileNode = FileNode {
    name: "",
    children: &[],
};

const TREE_INDENT: f64 = 20.0;
const TREE_ROOT: &str = "website";
const EXPANDED_FOLDERS: [&str; 2] = ["app", "pricing"];

fn name_of(file: &&'static FileNode) -> String {
    file.name.to_string()
}

fn is_folder(file: &&'static FileNode) -> bool {
    !file.children.is_empty()
}

fn file_of(item_id: &str) -> &'static FileNode {
    let found = FILES.iter().find(|(id, _)| *id == item_id);
    let Some((_, file)) = found else {
        return &MISSING;
    };
    file
}

fn children_of(item_id: &str) -> Vec<String> {
    let file = file_of(item_id);
    let children = file.children.iter();
    children.map(|child| child.to_string()).collect()
}

pub struct TreeDemo {
    key: Key,
}

component!(TreeDemo);
ndekoui_gpui::default_new!(TreeDemo);

#[allow(dead_code)]
impl TreeDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TreeDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tree = use_tree(
            window,
            cx,
            TreeConfig {
                initial_state: TreeState::with_expanded(&EXPANDED_FOLDERS),
                root_item_id: TREE_ROOT.to_string(),
                get_item_name: Rc::new(name_of),
                is_item_folder: Rc::new(is_folder),
                data_loader: TreeDataLoader {
                    get_item: Rc::new(file_of),
                    get_children: Rc::new(children_of),
                },
                on_primary_action: None,
            },
        );

        div().look(Look::new().w_full().max_w_80()).child(
            Tree::new()
                .aria_label("Files")
                .indent(TREE_INDENT)
                .tree(tree)
                .children(tree.items().into_iter().map(|item| {
                    TreeItem::new()
                        .key(item.id())
                        .item(item.clone())
                        .child(TreeItemLabel::new())
                })),
        )
    }
}
