use std::rc::Rc;

use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{
    TreeConfig, TreeDataLoader, TreeItemElement, TreeItemInstance, TreeState,
};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tree::{Tree, TreeItem, TreeItemLabel, use_tree};

struct Page {
    id: &'static str,
    name: &'static str,
    href: Option<&'static str>,
    children: &'static [&'static str],
    is_current: bool,
}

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

fn current_page_look() -> Look {
    Look::new().in_data("current=true", |look| {
        look.bg(theme().primary.opacity(0.08))
            .font_weight(FontWeight::MEDIUM)
    })
}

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

fn expanded_items() -> Vec<String> {
    let path = path_to_current(ROOT_ID);
    let folders = path.into_iter().filter(|page_id| is_folder_id(page_id));
    folders.collect()
}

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

pub struct Tree12 {
    key: Key,
}

component!(Tree12);
ndekoui_gpui::default_new!(Tree12);

#[allow(dead_code)]
impl Tree12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tree = use_tree(window, cx, tree_config());

        div().look(Look::new().w_full()).child(
            AnimatedSize::new().child(
                Tree::new()
                    .tree(tree)
                    .aria_label("Documentation")
                    .indent(INDENT)
                    .children(
                        tree.items()
                            .into_iter()
                            .map(|item| PageRow::new(item.clone()).key(item.id())),
                    ),
            ),
        )
    }
}

struct PageRow {
    key: Key,
    item: TreeItemInstance,
}

component!(PageRow);

impl PageRow {
    #[track_caller]
    pub fn new(item: TreeItemInstance) -> Self {
        Self {
            key: Key::here(),
            item,
        }
    }
}

impl RenderOnce for PageRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { item, .. } = self;

        let page = page_of(&item.id());
        let element = element_of(page);
        let current = current_of(page);
        let current_state = current_state_of(page);

        TreeItem::new()
            .item(item)
            .element(element)
            .data("current", current.is_some())
            .data("current=false", !current.is_some())
            .data("current=true", current.is_some())
            .when_some(current_state, |parent, text| parent.aria_current(text))
            .child(TreeItemLabel::new().look(current_page_look()))
    }
}
