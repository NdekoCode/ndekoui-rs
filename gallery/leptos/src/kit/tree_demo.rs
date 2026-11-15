//! The demo of the tree, as `TreeDemo` in
//! `app/kit/_demos/data-display-live.tsx` draws it in ndekoui.

use std::rc::Rc;

use leptos::prelude::*;
use ndekoui_leptos::tree::{TreeConfig, TreeDataLoader, TreeState};

use crate::components::ui::tree::{Tree, TreeItem, TreeItemLabel, use_tree};

/// A file or a folder of the demo.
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

/// What an id the demo does not have reads as.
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

#[component]
pub fn TreeDemo() -> impl IntoView {
    let tree = use_tree(TreeConfig {
        initial_state: TreeState::with_expanded(&EXPANDED_FOLDERS),
        root_item_id: TREE_ROOT.to_string(),
        get_item_name: Rc::new(name_of),
        is_item_folder: Rc::new(is_folder),
        data_loader: TreeDataLoader {
            get_item: Rc::new(file_of),
            get_children: Rc::new(children_of),
        },
        on_primary_action: None,
    });

    view! {
        <div class="w-full max-w-xs">
            <Tree aria_label="Files" indent=TREE_INDENT tree=tree>
                <For each=move || tree.items() key=|item| item.id() let:item>
                    <TreeItem item=item>
                        <TreeItemLabel />
                    </TreeItem>
                </For>
            </Tree>
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <TreeDemo /> }.into_any()
}
