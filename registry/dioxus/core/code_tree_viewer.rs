use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::highlight::highlighted_html;
use ndekoui_dioxus::icons::{FileIcon, FileTextIcon, FolderIcon, FolderOpenIcon};
use ndekoui_dioxus::tree::{
    Modifiers, TreeConfig, TreeDataLoader, TreeFeatures, TreeItemInstance, TreeState,
};

use crate::components::ui::chat_code_block::CodeBlockCopyButton;
use crate::components::ui::tree::{Tree, TreeItem, TreeItemLabel, use_tree_with};

/// A file of the project, placed in the tree by its path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeTreeFile {
    /// Its folders and its name, such as `src/lib/format-day.ts`.
    pub path: String,
    pub code: String,
    /// The language it is highlighted in. Read from the extension when left
    /// out.
    pub language: Option<String>,
}

/// A file, or a folder with its children in order.
#[derive(Clone, Default)]
struct TreeNode {
    name: String,
    children: Option<Vec<String>>,
}

/// The nodes by id: the path of the file or the folder.
type Nodes = BTreeMap<String, TreeNode>;

const ROOT_ID: &str = "__root__";

const INDENT: f64 = 16.0;

const DEFAULT_LABEL: &str = "Files";

const PROSE_EXTENSIONS: [&str; 3] = ["md", "mdx", "txt"];

const EMPTY_CLASS: &str = "bg-card text-muted-foreground hairline-ring ring-border grid h-40 place-items-center rounded-xl text-[13px]";

const ROOT_CLASS: &str = "bg-card text-card-foreground hairline-ring ring-border flex h-[30rem] flex-col overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] md:h-96 md:flex-row";

const GLYPH: &str = "text-muted-foreground col-start-1 row-start-1 size-4 transition-[opacity,scale,filter] duration-150 ease-(--ease-out-strong)";

const SHOWN_WHEN_CLOSED: &str =
    "in-aria-expanded:scale-60 in-aria-expanded:opacity-0 in-aria-expanded:blur-[2px]";

const SHOWN_WHEN_OPEN: &str = "scale-60 opacity-0 blur-[2px] in-aria-expanded:scale-100 in-aria-expanded:opacity-100 in-aria-expanded:blur-none";

const FILE_GLYPH: &str = "text-muted-foreground size-4";

/// The highlighter writes both themes as CSS variables on every token; the
/// `dark` class picks which one paints.
const CODE_AREA: &str = concat!(
    "min-h-0 flex-1 overflow-auto font-mono text-[13px] leading-relaxed ",
    "[&_pre]:min-w-max [&_pre]:bg-transparent [&_pre]:px-4 [&_pre]:py-3 [&_pre]:outline-none ",
    "[&_.shiki]:text-(--shiki-light) [&_.shiki_span]:text-(--shiki-light) ",
    "dark:[&_.shiki]:text-(--shiki-dark) dark:[&_.shiki_span]:text-(--shiki-dark)",
);

const LINE_NUMBERS: &str = concat!(
    "[&_code]:[counter-reset:line] ",
    "[&_.line]:before:inline-block [&_.line]:before:w-6 [&_.line]:before:me-4 [&_.line]:before:text-end ",
    "[&_.line]:before:text-muted-foreground/60 [&_.line]:before:[counter-increment:line] [&_.line]:before:content-[counter(line)]",
);

/// The folders of a path, then its name.
fn folder_and_name_of(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

fn extension_of(path: &str) -> String {
    let (_, name) = folder_and_name_of(path);
    let Some((_, extension)) = name.rsplit_once('.') else {
        return String::new();
    };
    extension.to_lowercase()
}

fn language_of(file: &CodeTreeFile) -> String {
    let given = file.language.clone();
    given.unwrap_or_else(|| extension_of(&file.path))
}

fn is_prose(path: &str) -> bool {
    let extension = extension_of(path);
    PROSE_EXTENSIONS.contains(&extension.as_str())
}

fn add_child(nodes: &mut Nodes, parent_id: &str, id: &str) {
    let parent = nodes.get_mut(parent_id);
    let children = parent.and_then(|parent| parent.children.as_mut());
    if let Some(children) = children {
        children.push(id.to_string());
    }
}

/// Adds the file at `path`, and the folders above it that are missing.
fn add_path(nodes: &mut Nodes, path: &str) {
    let mut parent_id = ROOT_ID.to_string();
    let mut id = String::new();
    let mut segments = path.split('/').peekable();
    while let Some(segment) = segments.next() {
        if !id.is_empty() {
            id.push('/');
        }
        id.push_str(segment);
        let is_folder = segments.peek().is_some();
        let is_new = !nodes.contains_key(&id);
        if is_new {
            let node = TreeNode {
                name: segment.to_string(),
                children: is_folder.then(Vec::new),
            };
            nodes.insert(id.clone(), node);
            add_child(nodes, &parent_id, &id);
        }
        parent_id.clone_from(&id);
    }
}

/// Folders come first, then each kind goes by name, whatever its case.
fn sort_key_of(nodes: &Nodes, id: &str) -> (bool, String) {
    let is_file = !is_folder_id(nodes, id);
    (is_file, id.to_lowercase())
}

fn is_folder_id(nodes: &Nodes, id: &str) -> bool {
    nodes.get(id).is_some_and(is_folder_node)
}

fn is_folder_node(node: &TreeNode) -> bool {
    node.children.is_some()
}

fn name_of_node(node: &TreeNode) -> String {
    node.name.clone()
}

fn build_nodes(files: &[CodeTreeFile]) -> Nodes {
    let mut nodes = Nodes::new();
    let root = TreeNode {
        name: String::new(),
        children: Some(Vec::new()),
    };
    nodes.insert(ROOT_ID.to_string(), root);
    for file in files {
        add_path(&mut nodes, &file.path);
    }
    let unsorted = nodes.clone();
    for node in nodes.values_mut() {
        if let Some(children) = node.children.as_mut() {
            children.sort_by_cached_key(|id| sort_key_of(&unsorted, id));
        }
    }
    nodes
}

fn folder_ids_of(nodes: &Nodes) -> Vec<String> {
    let mut ids = Vec::new();
    for (id, node) in nodes {
        let is_root = id == ROOT_ID;
        let is_real_folder = is_folder_node(node) && !is_root;
        if is_real_folder {
            ids.push(id.clone());
        }
    }
    ids
}

/// The file at `path`, or the first one without it.
fn selected_file_of(files: &[CodeTreeFile], path: Option<&str>) -> Option<CodeTreeFile> {
    let found = files.iter().find(|file| Some(file.path.as_str()) == path);
    let shown = found.or(files.first());
    shown.cloned()
}

fn toggle_expanded(item: &TreeItemInstance) {
    if item.is_expanded() {
        item.collapse();
        return;
    }
    item.expand();
}

/// A click opens or closes a folder, and shows a file.
fn click_item(item: TreeItemInstance, _modifiers: Modifiers) {
    item.set_focused();
    if item.is_folder() {
        toggle_expanded(&item);
        return;
    }
    let tree = item.tree();
    tree.set_selected_items(vec![item.id()]);
    item.primary_action();
}

fn tree_features() -> TreeFeatures {
    TreeFeatures {
        selection: true,
        on_click: Some(Rc::new(click_item)),
        ..TreeFeatures::default()
    }
}

/// The tree of `files` with every folder open and `path` selected.
fn tree_config(
    files: &[CodeTreeFile],
    path: Option<String>,
    show_file: impl Fn(TreeItemInstance) + 'static,
) -> TreeConfig<TreeNode> {
    let nodes = Rc::new(build_nodes(files));
    let initial_state = TreeState {
        expanded_items: folder_ids_of(&nodes),
        selected_items: path.iter().cloned().collect(),
        focused_item: path,
        ..TreeState::default()
    };
    let item_nodes = Rc::clone(&nodes);
    let get_item = move |id: &str| item_nodes.get(id).cloned().unwrap_or_default();
    let get_children = move |id: &str| {
        let node = nodes.get(id);
        let children = node.and_then(|node| node.children.clone());
        children.unwrap_or_default()
    };
    let data_loader = TreeDataLoader {
        get_item: Rc::new(get_item),
        get_children: Rc::new(get_children),
    };
    TreeConfig {
        initial_state,
        root_item_id: ROOT_ID.to_string(),
        get_item_name: Rc::new(name_of_node),
        is_item_folder: Rc::new(is_folder_node),
        data_loader,
        on_primary_action: Some(Rc::new(show_file)),
    }
}

fn code_area_class_of(show_line_numbers: bool) -> String {
    if show_line_numbers {
        return cn(&[CODE_AREA, LINE_NUMBERS]);
    }
    cn(&[CODE_AREA])
}

/// A project in two panes: the tree of its files, and the code of the one
/// selected. The code is plain on the server and highlighted once the page
/// runs. Languages the highlighter does not read stay plain.
#[component]
pub fn CodeTreeViewer(
    /// The files of the project. The tree is built from the first ones
    /// given: draw the viewer again to show another project.
    files: Vec<CodeTreeFile>,
    /// The path of the file shown first: the first file when left out.
    #[props(into)]
    default_path: Option<String>,
    /// Numbers the lines of the code.
    #[props(default = true)]
    show_line_numbers: bool,
    #[props(into)] class: Option<String>,
    /// What screen readers say of the tree.
    #[props(into, default = DEFAULT_LABEL.to_string())]
    aria_label: String,
) -> Element {
    let initial_file = selected_file_of(&files, default_path.as_deref());
    let initial_path = initial_file.map(|file| file.path);
    let selected_path = use_signal(|| initial_path.clone());
    let show_file = move |item: TreeItemInstance| {
        let mut selected_path = selected_path;
        selected_path.set(Some(item.id()));
    };
    let tree = use_tree_with(
        tree_config(&files, initial_path, show_file),
        tree_features(),
    );
    let selected_file = selected_file_of(&files, selected_path.read().as_deref());
    let caller_class = class.unwrap_or_default();
    let Some(file) = selected_file else {
        return rsx! {
            div { class: cn(&[EMPTY_CLASS, &caller_class]), "No files to show" }
        };
    };

    rsx! {
        div { class: cn(&[ROOT_CLASS, &caller_class]),
            div { class: "bg-foreground/[0.04] max-h-40 shrink-0 overflow-auto p-1.5 md:max-h-none md:w-56",
                Tree { tree, indent: INDENT, aria_label,
                    for item in tree.items() {
                        FileRow { key: "{item.id()}", item }
                    }
                }
            }
            CodePanel { file, show_line_numbers }
        }
    }
}

#[component]
fn FileRow(item: TreeItemInstance) -> Element {
    let name = item.name();
    let path = item.id();
    let is_folder = item.is_folder();

    rsx! {
        TreeItem { item,
            TreeItemLabel {
                span { class: "flex min-w-0 items-center gap-2",
                    if is_folder {
                        FolderGlyph {}
                    } else {
                        FileGlyph { path }
                    }
                    span { class: "truncate", "{name}" }
                }
            }
        }
    }
}

/// Two glyphs in one cell: the row's `aria-expanded` tells which one shows.
#[component]
fn FolderGlyph() -> Element {
    rsx! {
        span { class: "grid",
            FolderIcon { class: cn(&[GLYPH, SHOWN_WHEN_CLOSED]) }
            FolderOpenIcon { class: cn(&[GLYPH, SHOWN_WHEN_OPEN]) }
        }
    }
}

#[component]
fn FileGlyph(path: String, #[props(default)] class: &'static str) -> Element {
    let classes = cn(&[FILE_GLYPH, class]);
    if is_prose(&path) {
        return rsx! {
            FileTextIcon { class: classes }
        };
    }

    rsx! {
        FileIcon { class: classes }
    }
}

#[component]
fn CodePanel(file: CodeTreeFile, show_line_numbers: bool) -> Element {
    let mut is_mounted = use_signal(|| false);
    // Effects run after mount, and never on the server.
    use_effect(move || is_mounted.set(true));
    let language = language_of(&file);
    let CodeTreeFile { path, code, .. } = file;
    let (folder, name) = folder_and_name_of(&path);
    let has_folder = !folder.is_empty();
    let area_class = code_area_class_of(show_line_numbers);
    let has_mounted = is_mounted();

    rsx! {
        section {
            aria_label: "Code of {path}",
            class: "flex min-h-0 min-w-0 flex-1 flex-col",
            header { class: "flex items-center gap-2 py-1.5 ps-4 pe-1.5",
                FileGlyph { path: path.clone(), class: "size-3.5" }
                span { class: "text-foreground truncate font-mono text-xs", "{name}" }
                if has_folder {
                    span { class: "text-muted-foreground hidden truncate font-mono text-xs sm:inline",
                        "{folder}"
                    }
                }
                CodeBlockCopyButton { code: code.clone(), class: "ms-auto" }
            }
            if has_mounted {
                div {
                    class: area_class,
                    dangerous_inner_html: highlighted_html(&code, &language),
                }
            } else {
                div { class: area_class, PlainCode { code } }
            }
        }
    }
}

#[component]
fn PlainCode(code: String) -> Element {
    rsx! {
        pre {
            code {
                for (index , line) in code.split('\n').enumerate() {
                    Fragment { key: "{index}",
                        span { class: "line", "{line}" }
                        "\n"
                    }
                }
            }
        }
    }
}
