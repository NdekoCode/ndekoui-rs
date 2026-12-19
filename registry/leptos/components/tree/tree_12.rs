use std::rc::Rc;

use leptos::prelude::*;
use ndekoui_leptos::tree::{
    TreeConfig, TreeDataLoader, TreeItemElement, TreeItemInstance, TreeState,
};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tree::{Tree, TreeItem, TreeItemLabel, use_tree};

/// A page of the documentation: a folder of pages, or a page with a link.
struct Page {
    id: &'static str,
    name: &'static str,
    href: Option<&'static str>,
    children: &'static [&'static str],
    is_current: bool,
}

/// What the tree reads for an id: its page, or none for an id the data
/// does not hold.
type PageItem = Option<&'static Page>;

static PAGES: [Page; 12] = [
    Page {
        id: "main",
        name: "Documentation",
        href: None,
        children: &["guides", "api", "resources"],
        is_current: false,
    },
    Page {
        id: "guides",
        name: "User guides",
        href: None,
        children: &["getting-started", "advanced"],
        is_current: false,
    },
    Page {
        id: "getting-started",
        name: "Getting started",
        href: None,
        children: &["installation", "setup"],
        is_current: false,
    },
    Page {
        id: "installation",
        name: "Installation",
        href: Some("#"),
        children: &[],
        is_current: true,
    },
    Page {
        id: "setup",
        name: "Configuration",
        href: Some("#"),
        children: &[],
        is_current: false,
    },
    Page {
        id: "advanced",
        name: "Advanced usage",
        href: Some("#"),
        children: &[],
        is_current: false,
    },
    Page {
        id: "api",
        name: "API reference",
        href: None,
        children: &["endpoints", "models"],
        is_current: false,
    },
    Page {
        id: "endpoints",
        name: "Endpoints",
        href: Some("#"),
        children: &[],
        is_current: false,
    },
    Page {
        id: "models",
        name: "Data models",
        href: Some("#"),
        children: &[],
        is_current: false,
    },
    Page {
        id: "resources",
        name: "Resources",
        href: None,
        children: &["examples", "faq"],
        is_current: false,
    },
    Page {
        id: "examples",
        name: "Code examples",
        href: Some("#"),
        children: &[],
        is_current: false,
    },
    Page {
        id: "faq",
        name: "FAQ",
        href: Some("#"),
        children: &[],
        is_current: false,
    },
];

const INDENT: f64 = 20.0;

const ROOT_ID: &str = "main";

const CURRENT_PAGE: &str =
    "in-data-[current=true]:bg-primary/[0.08] in-data-[current=true]:font-medium";

const TRUE: &str = "true";

const PAGE: &str = "page";

fn page_of(page_id: &str) -> PageItem {
    PAGES.iter().find(|page| page.id == page_id)
}

fn name_of(item: &PageItem) -> String {
    let Some(page) = item else {
        return String::new();
    };
    page.name.to_string()
}

fn has_children(item: &PageItem) -> bool {
    let Some(page) = item else {
        return false;
    };
    !page.children.is_empty()
}

fn child_ids_of(page_id: &str) -> Vec<String> {
    let Some(page) = page_of(page_id) else {
        return Vec::new();
    };
    let ids = page.children.iter().map(|child_id| child_id.to_string());
    ids.collect()
}

/// The ids from `page_id` down to the current page, or none when the
/// current page is not below it.
fn path_to_current(page_id: &str) -> Vec<String> {
    let Some(page) = page_of(page_id) else {
        return Vec::new();
    };
    if page.is_current {
        return vec![page_id.to_string()];
    }
    for child_id in page.children {
        let path = path_to_current(child_id);
        if path.is_empty() {
            continue;
        }
        let mut full_path = vec![page_id.to_string()];
        full_path.extend(path);
        return full_path;
    }
    Vec::new()
}

fn is_folder_id(page_id: &str) -> bool {
    let children = child_ids_of(page_id);
    !children.is_empty()
}

/// The folders on the way to the current page, open from the start.
fn expanded_items() -> Vec<String> {
    let path = path_to_current(ROOT_ID);
    let folders = path.into_iter().filter(|page_id| is_folder_id(page_id));
    folders.collect()
}

/// A page with a link draws its row as that link, a folder as a button.
fn element_of(page: PageItem) -> TreeItemElement {
    let href = page.and_then(|page| page.href);
    let Some(href) = href else {
        return TreeItemElement::Button;
    };
    TreeItemElement::Link(href.to_string())
}

fn current_of(page: PageItem) -> Option<&'static str> {
    let is_current = page.is_some_and(|page| page.is_current);
    if !is_current {
        return None;
    }
    Some(TRUE)
}

fn current_state_of(page: PageItem) -> Option<&'static str> {
    let is_current = page.is_some_and(|page| page.is_current);
    if !is_current {
        return None;
    }
    Some(PAGE)
}

fn tree_config() -> TreeConfig<PageItem> {
    let initial_state = TreeState {
        expanded_items: expanded_items(),
        ..TreeState::default()
    };
    let data_loader = TreeDataLoader {
        get_item: Rc::new(page_of),
        get_children: Rc::new(child_ids_of),
    };
    TreeConfig {
        initial_state,
        root_item_id: ROOT_ID.to_string(),
        get_item_name: Rc::new(name_of),
        is_item_folder: Rc::new(has_children),
        data_loader,
        on_primary_action: None,
    }
}

/// A documentation menu: folders open with a click or the arrow keys, each
/// page is a link, and the current page is marked, its folders open.
#[component]
pub fn Tree12() -> impl IntoView {
    let tree = use_tree(tree_config());
    let rows = move || tree.items();

    view! {
        <div class="w-full">
            <AnimatedSize>
                <Tree tree=tree aria_label="Documentation" indent=INDENT>
                    <For each=rows key=|item| item.id() let:item>
                        <PageRow item=item />
                    </For>
                </Tree>
            </AnimatedSize>
        </div>
    }
}

/// One row: the page's link, or the folder's button.
#[component]
fn PageRow(item: TreeItemInstance) -> impl IntoView {
    let page = page_of(&item.id());
    let element = element_of(page);

    view! {
        <TreeItem
            item=item
            element=element
            attr:data-current=current_of(page)
            attr:aria-current=current_state_of(page)
        >
            <TreeItemLabel class=CURRENT_PAGE />
        </TreeItem>
    }
}
