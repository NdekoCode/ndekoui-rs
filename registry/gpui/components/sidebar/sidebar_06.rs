use std::rc::Rc;

use gpui::KeyDownEvent;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{FileIcon, FileTextIcon, FolderIcon, ListCollapseIcon, SearchIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{TreeConfig, TreeDataLoader, TreeItemInstance, TreeState};

use crate::components::sidebar::parts::demo::{DemoFrame, PageBar};
use crate::components::ui::input::Input;
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupAction,
    SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButton,
    SidebarMenuItem, SidebarProvider,
};
use crate::components::ui::tree::{Tree, TreeItem, TreeItemLabel, use_tree};

#[derive(Debug)]
struct Node {
    path: &'static str,
    name: &'static str,
    size: &'static str,
    children: &'static [Node],
}

const fn file(path: &'static str, name: &'static str, size: &'static str) -> Node {
    Node {
        path,
        name,
        size,
        children: &[],
    }
}

const fn folder(path: &'static str, name: &'static str, children: &'static [Node]) -> Node {
    Node {
        path,
        name,
        size: "",
        children,
    }
}

static ROOT: Node = folder(
    "store",
    "store",
    &[
        folder(
            "store/src",
            "src",
            &[
                folder(
                    "store/src/pages",
                    "pages",
                    &[
                        file("store/src/pages/cart.rs", "cart.rs", "4 KB"),
                        file("store/src/pages/checkout.rs", "checkout.rs", "9 KB"),
                        file("store/src/pages/home.rs", "home.rs", "3 KB"),
                    ],
                ),
                folder(
                    "store/src/ui",
                    "ui",
                    &[
                        file("store/src/ui/button.rs", "button.rs", "2 KB"),
                        file("store/src/ui/price_tag.rs", "price_tag.rs", "1 KB"),
                    ],
                ),
                file("store/src/main.rs", "main.rs", "1 KB"),
            ],
        ),
        folder(
            "store/assets",
            "assets",
            &[
                file("store/assets/logo.svg", "logo.svg", "2 KB"),
                file("store/assets/theme.css", "theme.css", "6 KB"),
            ],
        ),
        file("store/Cargo.toml", "Cargo.toml", "1 KB"),
        file("store/README.md", "README.md", "2 KB"),
    ],
);

const OPEN_AT_START: [&str; 2] = ["store/src", "store/src/pages"];

type NodeItem = Option<&'static Node>;

fn find_node(node: &'static Node, path: &str) -> NodeItem {
    if node.path == path {
        return Some(node);
    }
    let mut children = node.children.iter();
    children.find_map(|child| find_node(child, path))
}

fn child_paths_of(path: &str) -> Vec<String> {
    let Some(node) = find_node(&ROOT, path) else {
        return Vec::new();
    };
    let paths = node.children.iter().map(|child| child.path.to_string());
    paths.collect()
}

fn collect_files(node: &'static Node, files: &mut Vec<&'static Node>) {
    if node.children.is_empty() {
        files.push(node);
        return;
    }
    for child in node.children {
        collect_files(child, files);
    }
}

fn files_matching(query: &str) -> Vec<&'static Node> {
    let mut files = Vec::new();
    collect_files(&ROOT, &mut files);
    let wanted = query.trim().to_lowercase();
    files.retain(|file| file.path.to_lowercase().contains(&wanted));
    files
}

fn folder_of(path: &'static str) -> &'static str {
    match path.rsplit_once('/') {
        Some((folder, _)) => folder,
        None => path,
    }
}

fn filter_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_1_2()
        .left_2()
        .size_3p5()
        .translate_y(relative(-0.5))
}

fn no_file_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .px_2()
        .py_6()
        .text_center()
        .text_size(px(13.0))
}

fn name_of(item: &NodeItem) -> String {
    let Some(node) = item else {
        return String::new();
    };
    node.name.to_string()
}

fn has_children(item: &NodeItem) -> bool {
    let Some(node) = item else {
        return false;
    };
    !node.children.is_empty()
}

fn tree_config(active: Signal<&'static str>) -> TreeConfig<NodeItem> {
    let get_item = |path: &str| find_node(&ROOT, path);
    let open_file = move |item: TreeItemInstance| {
        let Some(node) = find_node(&ROOT, &item.id()) else {
            return;
        };
        let is_file = node.children.is_empty();
        if is_file {
            let active = active;
            active.set(node.path);
        }
    };
    let data_loader = TreeDataLoader {
        get_item: Rc::new(get_item),
        get_children: Rc::new(child_paths_of),
    };
    TreeConfig {
        initial_state: TreeState::with_expanded(&OPEN_AT_START),
        root_item_id: ROOT.path.to_string(),
        get_item_name: Rc::new(name_of),
        is_item_folder: Rc::new(has_children),
        data_loader,
        on_primary_action: Some(Rc::new(open_file)),
    }
}

fn row_tint_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new()
}

struct FileRow {
    key: Key,
    item: TreeItemInstance,
    active: Signal<&'static str>,
}

component!(FileRow);

impl FileRow {
    #[track_caller]
    pub fn new(item: TreeItemInstance, active: Signal<&'static str>) -> Self {
        Self {
            key: Key::here(),
            item,
            active,
        }
    }
}

impl RenderOnce for FileRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { item, active, .. } = self;

        let is_active = active() == item.id();
        let is_folder = item.is_folder();
        let name = item.name();
        TreeItem::new().item(item).child(
            TreeItemLabel::new()
                .look(row_tint_of(is_active))
                .map(|parent| {
                    if is_folder {
                        return parent.child(
                            FolderIcon::new().look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .size_4()
                                    .flex_shrink_0(),
                            ),
                        );
                    }
                    parent.child(
                        FileIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                })
                .child(div().look(Look::new().truncate()).child(name)),
        )
    }
}

struct FoundFiles {
    key: Key,
    query: String,
    active: Signal<&'static str>,
}

component!(FoundFiles);

impl FoundFiles {
    #[track_caller]
    pub fn new(active: Signal<&'static str>) -> Self {
        Self {
            key: Key::here(),
            query: String::new(),
            active,
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }
}

impl RenderOnce for FoundFiles {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { query, active, .. } = self;

        let active = active;
        let files = files_matching(&query);
        if files.is_empty() {
            return div()
                .look(no_file_look())
                .child("No file matches this filter")
                .into_any_element();
        }
        SidebarMenu::new()
            .children(files.into_iter().map(|file| {
                SidebarMenuItem::new().key(file.path).child(
                    SidebarMenuButton::new()
                        .is_active(active() == file.path)
                        .on_click({
                            let active = active.clone();
                            let file = file;
                            move |_| active.set(file.path)
                        })
                        .child(FileIcon::new())
                        .child(
                            div()
                                .look(Look::new().min_w_0().truncate())
                                .child(file.name),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .min_w_0()
                                        .flex_1()
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .font_weight(FontWeight::NORMAL),
                                )
                                .child(folder_of(file.path)),
                        ),
                )
            }))
            .into_any_element()
    }
}

pub struct Sidebar06 {
    key: Key,
}

component!(Sidebar06);
ndekoui_gpui::default_new!(Sidebar06);

#[allow(dead_code)]
impl Sidebar06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || "store/src/pages/checkout.rs");
        let query = use_signal(window, cx, String::new);
        let tree = use_tree(window, cx, tree_config(active));
        let has_query = !query.read().trim().is_empty();
        let open_file = find_node(&ROOT, active()).unwrap_or(&ROOT);
        DemoFrame::new().child(
            SidebarProvider::new()
                .look(Look::new().h_full())
                .contained(true)
                .breakpoint(SidebarBreakpoint::Compact)
                .child(
                    Sidebar::new()
                        .label("Project files")
                        .width("16rem")
                        .child(
                            SidebarHeader::new().child(
                                div()
                                    .look(Look::new().relative())
                                    .child(SearchIcon::new().look(filter_look()))
                                    .child(
                                        Input::new()
                                            .look(Look::new().pl_7())
                                            .aria_label("Filter files")
                                            .placeholder("Filter files")
                                            .value(query())
                                            .on_value_change({
                                                let query = query.clone();
                                                move |text: String| query.set(text)
                                            })
                                            .on_key_down({
                                                let has_query = has_query.clone();
                                                let query = query.clone();
                                                move |event: KeyDownEvent| {
                                                    let is_escape =
                                                        html::key_of(&event) == WebKey::Escape;
                                                    if is_escape && has_query {
                                                        stop_propagation();
                                                        query.set(String::new());
                                                    }
                                                }
                                            }),
                                    ),
                            ),
                        )
                        .child(
                            SidebarContent::new().child(
                                SidebarGroup::new()
                                    .child(SidebarGroupLabel::new().child("Harbor store"))
                                    .map(|parent| {
                                        if has_query {
                                            return parent
                                                .child(FoundFiles::new(active).query(query()));
                                        }
                                        parent
                                            .child(
                                                SidebarGroupAction::new()
                                                    .label("Close every folder")
                                                    .on_click({
                                                        let tree = tree.clone();
                                                        move |_| tree.collapse_all()
                                                    })
                                                    .child(ListCollapseIcon::new()),
                                            )
                                            .child(
                                                Tree::new()
                                                    .tree(tree)
                                                    .indent(14.0)
                                                    .aria_label("Project files")
                                                    .children(tree.items().into_iter().map(
                                                        |item| {
                                                            FileRow::new(item.clone(), active)
                                                                .key(item.id())
                                                        },
                                                    )),
                                            )
                                    }),
                            ),
                        ),
                )
                .child(
                    SidebarInset::new()
                        .child(
                            PageBar::new().title(open_file.name).child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(open_file.size),
                            ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_1()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .gap_2()
                                        .px_6()
                                        .pb_12()
                                        .text_center(),
                                )
                                .child(FileTextIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_6(),
                                ))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .font_family(MONO)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(open_file.path),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child("The editor would open this file here."),
                                ),
                        ),
                ),
        )
    }
}
