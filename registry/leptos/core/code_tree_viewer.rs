use std::collections::BTreeMap;
use std::rc::Rc;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::highlight::highlighted_html;
use ndekoui_leptos::icons::{FileIcon, FileTextIcon, FolderIcon, FolderOpenIcon};
use ndekoui_leptos::tree::{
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

/// A text as a text only when it has one: Leptos writes an empty text as a
/// space on the server.
fn shown_text_of(text: String) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text)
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
    #[prop(into, optional)]
    default_path: Option<String>,
    /// Numbers the lines of the code.
    #[prop(into, default = Signal::stored(true))]
    show_line_numbers: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// What screen readers say of the tree.
    #[prop(into, default = DEFAULT_LABEL.into())]
    aria_label: Signal<String>,
) -> impl IntoView {
    let initial_file = selected_file_of(&files, default_path.as_deref());
    let has_files = initial_file.is_some();
    let initial_path = initial_file.map(|file| file.path);
    let selected_path = RwSignal::new(initial_path.clone());
    let show_file = move |item: TreeItemInstance| selected_path.set(Some(item.id()));
    let tree = use_tree_with(
        tree_config(&files, initial_path, show_file),
        tree_features(),
    );
    let selected_file = Memo::new(move |_| {
        let path = selected_path.get();
        selected_file_of(&files, path.as_deref())
    });
    let class_with = move |base: &str| {
        let caller_class = class.get().unwrap_or_default();
        cn(&[base, &caller_class])
    };
    if !has_files {
        return view! { <div class=move || class_with(EMPTY_CLASS)>"No files to show"</div> }
            .into_any();
    }
    let shown_file = Signal::derive(move || selected_file.get().unwrap_or_default());
    let tree_label = Signal::derive(move || Some(aria_label.get()));

    view! {
        <div class=move || class_with(ROOT_CLASS)>
            <div class="bg-foreground/[0.04] max-h-40 shrink-0 overflow-auto p-1.5 md:max-h-none md:w-56">
                <Tree tree=tree indent=INDENT aria_label=tree_label>
                    <For each=move || tree.items() key=|item| item.id() let:item>
                        <FileRow item=item />
                    </For>
                </Tree>
            </div>
            <CodePanel file=shown_file show_line_numbers=show_line_numbers />
        </div>
    }
    .into_any()
}

#[component]
fn FileRow(item: TreeItemInstance) -> impl IntoView {
    let name = item.name();
    let path = item.id();
    let is_folder = item.is_folder();
    let glyph = move || {
        if is_folder {
            return view! { <FolderGlyph /> }.into_any();
        }
        view! { <FileGlyph path=path.clone() /> }.into_any()
    };

    view! {
        <TreeItem item=item>
            <TreeItemLabel>
                <span class="flex min-w-0 items-center gap-2">
                    {glyph()} <span class="truncate">{shown_text_of(name)}</span>
                </span>
            </TreeItemLabel>
        </TreeItem>
    }
}

/// Two glyphs in one cell: the row's `aria-expanded` tells which one shows.
#[component]
fn FolderGlyph() -> impl IntoView {
    view! {
        <span class="grid">
            <FolderIcon class=cn(&[GLYPH, SHOWN_WHEN_CLOSED]) />
            <FolderOpenIcon class=cn(&[GLYPH, SHOWN_WHEN_OPEN]) />
        </span>
    }
}

#[component]
fn FileGlyph(path: String, #[prop(optional)] class: &'static str) -> impl IntoView {
    let classes = cn(&[FILE_GLYPH, class]);
    if is_prose(&path) {
        return view! { <FileTextIcon class=classes /> }.into_any();
    }
    view! { <FileIcon class=classes /> }.into_any()
}

fn line_view(line: &str) -> impl IntoView + use<> {
    let text = shown_text_of(line.to_string());
    view! {
        <span class="line">{text}</span>
        "\n"
    }
}

#[component]
fn CodePanel(file: Signal<CodeTreeFile>, show_line_numbers: Signal<bool>) -> impl IntoView {
    let is_mounted = RwSignal::new(false);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| is_mounted.set(true));
    let path = Memo::new(move |_| file.with(|file| file.path.clone()));
    let code = Signal::derive(move || file.with(|file| file.code.clone()));
    let area_class = move || code_area_class_of(show_line_numbers.get());
    let label = move || {
        let path = path.get();
        format!("Code of {path}")
    };
    let name = move || {
        let path = path.get();
        let (_, name) = folder_and_name_of(&path);
        shown_text_of(name.to_string())
    };
    let folder = move || {
        let path = path.get();
        let (folder, _) = folder_and_name_of(&path);
        let shown = shown_text_of(folder.to_string())?;
        Some(view! {
            <span class="text-muted-foreground hidden truncate font-mono text-xs sm:inline">
                {shown}
            </span>
        })
    };
    let highlighted =
        Memo::new(move |_| file.with(|file| highlighted_html(&file.code, &language_of(file))));
    let plain_lines = move || {
        let code = code.get();
        code.split('\n').map(line_view).collect_view()
    };
    let plain = move || {
        view! {
            <div class=area_class>
                <pre>
                    <code>{plain_lines}</code>
                </pre>
            </div>
        }
    };

    view! {
        <section aria-label=label class="flex min-h-0 min-w-0 flex-1 flex-col">
            <header class="flex items-center gap-2 py-1.5 ps-4 pe-1.5">
                {move || view! { <FileGlyph path=path.get() class="size-3.5" /> }}
                <span class="text-foreground truncate font-mono text-xs">{name}</span>
                {folder}
                <CodeBlockCopyButton code=code class="ms-auto" />
            </header>
            <Show when=move || is_mounted.get() fallback=plain>
                <div class=area_class inner_html=move || highlighted.get()></div>
            </Show>
        </section>
    }
}
