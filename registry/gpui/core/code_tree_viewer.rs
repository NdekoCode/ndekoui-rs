use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::Rc;

use gpui::{BoxShadow, HighlightStyle, Rgba, Role, StyledText};
use ndekoui_gpui::highlight::{ThemedToken, tokens_of};
use ndekoui_gpui::icons::{FileIcon, FileTextIcon, FolderIcon, FolderOpenIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{Modifiers, TreeState};

use crate::components::ui::chat_code_block::CodeBlockCopyButton;
use crate::components::ui::tree::{
    Tree, TreeConfig, TreeDataLoader, TreeFeatures, TreeItem, TreeItemInstance, TreeItemLabel,
    use_tree_with,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeTreeFile {
    pub path: String,
    pub code: String,
    pub language: Option<String>,
}

#[derive(Clone, Default)]
struct TreeNode {
    name: String,
    children: Option<Vec<String>>,
}

type Nodes = BTreeMap<String, TreeNode>;

const ROOT_ID: &str = "__root__";

const INDENT: f64 = 16.0;

const DEFAULT_LABEL: &str = "Files";

const PROSE_EXTENSIONS: [&str; 3] = ["md", "mdx", "txt"];

const LIGHT_TEXT: &str = "#24292e";

const DARK_TEXT: &str = "#e1e4e8";

const OPEN: &str = "open";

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

fn root_look() -> Look {
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0));
    Look::new()
        .flex()
        .h(px(480.0))
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .text_color(theme().card_foreground)
        .ring(theme().hairline, theme().border)
        .shadow_css(&[shade])
        .md(|look| look.h_96().flex_row())
}

fn empty_look() -> Look {
    Look::new()
        .flex()
        .h_40()
        .items_center()
        .justify_center()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .text_size(px(13.0))
        .text_color(theme().muted_foreground)
        .ring(theme().hairline, theme().border)
}

fn tree_area_look() -> Look {
    Look::new()
        .max_h_40()
        .flex_shrink_0()
        .p_1p5()
        .bg(theme().foreground.opacity(0.04))
        .overflow_scroll()
        .md(|look| look.max_h(relative(1.0)).w_56())
}

/// The two folders stand at the same place: one leaves while the other comes.
fn glyph_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .size_4()
        .text_color(theme().muted_foreground)
        .transition(Moves::ALL, 150, Curve::OutStrong)
}

fn left_glyph_look(look: Look) -> Look {
    look.scale(0.6).opacity(0.0).blur(px(2.0))
}

fn folder_glyph(is_open: bool) -> impl IntoElement {
    let closed = glyph_look().in_data(OPEN, left_glyph_look);
    let open = glyph_look().unless_in_data(OPEN, left_glyph_look);
    div()
        .look(Look::new().relative().flex_none().size_4())
        .data(OPEN, is_open)
        .child(FolderIcon::new().look(closed))
        .child(FolderOpenIcon::new().look(open))
}

fn file_glyph(path: &str, size: f32) -> AnyElement {
    let look = Look::new()
        .size(px(size))
        .flex_none()
        .text_color(theme().muted_foreground);
    if is_prose(path) {
        return FileTextIcon::new().look(look).into_any_element();
    }
    FileIcon::new().look(look).into_any_element()
}

fn file_row(item: TreeItemInstance) -> TreeItem {
    let path = item.id();
    let name = item.name();
    let glyph = if item.is_folder() {
        folder_glyph(item.is_expanded()).into_any_element()
    } else {
        file_glyph(&path, 16.0)
    };
    let label = div()
        .flex()
        .min_w_0()
        .items_center()
        .gap_2()
        .child(glyph)
        .child(div().truncate().child(name));
    TreeItem::new()
        .key(SharedString::from(path))
        .item(item)
        .child(TreeItemLabel::new().child(label))
}

pub struct CodeTreeViewer {
    key: Key,
    files: Vec<CodeTreeFile>,
    default_path: Option<SharedString>,
    show_line_numbers: bool,
    look: Look,
    aria_label: SharedString,
}

component!(CodeTreeViewer);
ndekoui_gpui::default_new!(CodeTreeViewer);

impl CodeTreeViewer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            files: Vec::new(),
            default_path: None,
            show_line_numbers: true,
            look: Look::new(),
            aria_label: SharedString::from(DEFAULT_LABEL),
        }
    }

    pub fn files(mut self, files: Vec<CodeTreeFile>) -> Self {
        self.files = files;
        self
    }

    pub fn default_path(mut self, default_path: impl Into<SharedString>) -> Self {
        self.default_path = Some(default_path.into());
        self
    }

    pub fn show_line_numbers(mut self, show_line_numbers: bool) -> Self {
        self.show_line_numbers = show_line_numbers;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = aria_label.into();
        self
    }
}

impl RenderOnce for CodeTreeViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let files = self.files;
        let initial_file = selected_file_of(&files, self.default_path.as_deref());
        let initial_path = initial_file.map(|file| file.path);
        let first_path = initial_path.clone();
        let selected_path = use_signal(window, cx, || first_path);
        let show_file = move |item: TreeItemInstance| selected_path.set(Some(item.id()));
        let config = tree_config(&files, initial_path, show_file);
        let tree = use_tree_with(window, cx, config, tree_features());
        let shown_path = selected_path.get();
        let Some(file) = selected_file_of(&files, shown_path.as_deref()) else {
            return div()
                .look(cn([empty_look(), self.look]))
                .child("No files to show")
                .into_any_element();
        };
        let rows = tree.items().into_iter().map(file_row);
        let tree_view = Tree::new()
            .tree(tree)
            .indent(INDENT)
            .aria_label(self.aria_label)
            .children(rows);
        let panel = CodePanel {
            key: Key::here(),
            file,
            show_line_numbers: self.show_line_numbers,
        };
        div()
            .look(cn([root_look(), self.look]))
            .child(div().id("files").look(tree_area_look()).child(tree_view))
            .child(panel)
            .into_any_element()
    }
}

type Lines = Rc<Vec<Vec<ThemedToken>>>;

/// The last file read, so that a redraw does not read it again.
#[derive(Clone)]
struct ReadFile {
    file: CodeTreeFile,
    lines: Lines,
}

fn color_of(hex: &str) -> Hsla {
    let color = Rgba::try_from(hex).unwrap_or_default();
    color.into()
}

fn plain_color() -> Hsla {
    if theme().is_dark {
        return color_of(DARK_TEXT);
    }
    color_of(LIGHT_TEXT)
}

fn token_color_of(token: &ThemedToken) -> Option<Hsla> {
    let tone = token.tone?;
    if theme().is_dark {
        return Some(color_of(tone.dark()));
    }
    Some(color_of(tone.light()))
}

fn styled_line_of(tokens: &[ThemedToken]) -> StyledText {
    let mut text = String::new();
    let mut highlights: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    for token in tokens {
        let start = text.len();
        text.push_str(&token.text);
        let color = token_color_of(token);
        if color.is_some() {
            let ink = HighlightStyle {
                color,
                ..HighlightStyle::default()
            };
            highlights.push((start..text.len(), ink));
        }
    }
    StyledText::new(text).with_highlights(highlights)
}

fn code_line(index: usize, tokens: &[ThemedToken], show_line_numbers: bool) -> impl IntoElement {
    let number = (index + 1).to_string();
    let number = show_line_numbers.then(|| {
        div()
            .w_6()
            .mr_4()
            .flex_none()
            .text_right()
            .text_color(theme().muted_foreground.opacity(0.6))
            .child(number)
    });
    let is_blank = tokens.iter().all(|token| token.text.is_empty());
    // An empty line has no height of its own.
    let mut line = StyledText::new(" ");
    if !is_blank {
        line = styled_line_of(tokens);
    }
    div()
        .flex()
        .children(number)
        .child(div().flex_none().child(line))
}

struct CodePanel {
    key: Key,
    file: CodeTreeFile,
    show_line_numbers: bool,
}

component!(CodePanel);

impl RenderOnce for CodePanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let file = self.file;
        let kept = use_hook(window, cx, || CopyValue::new(None::<ReadFile>));
        let last = kept.get().filter(|last| last.file == file);
        let read = last.unwrap_or_else(|| {
            let language = language_of(&file);
            let lines = tokens_of(&file.code, &language);
            let next = ReadFile {
                file: file.clone(),
                lines: Rc::new(lines),
            };
            kept.set(Some(next.clone()));
            next
        });
        let CodeTreeFile { path, code, .. } = file;
        let (folder, name) = folder_and_name_of(&path);
        let has_folder = !folder.is_empty();
        let folder_look = Look::new()
            .hidden()
            .min_w_0()
            .truncate()
            .text_color(theme().muted_foreground)
            .sm(|look| look.block());
        let folder = has_folder.then(|| div().look(folder_look).child(folder.to_string()));
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .py_1p5()
            .pl_4()
            .pr_1p5()
            .font_family(MONO)
            .text_xs()
            .child(file_glyph(&path, 14.0))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(theme().foreground)
                    .child(name.to_string()),
            )
            .children(folder)
            .child(
                CodeBlockCopyButton::new()
                    .code(code)
                    .look(Look::new().ml_auto()),
            );
        let mut lines = Vec::new();
        for (index, tokens) in read.lines.iter().enumerate() {
            lines.push(code_line(index, tokens, self.show_line_numbers));
        }
        let code_look = Look::new()
            .min_h_0()
            .flex_1()
            .overflow_scroll()
            .font_family(MONO)
            .text_size(px(13.0))
            .line_height(relative(1.625))
            .whitespace_nowrap()
            .text_color(plain_color());
        // A file opened starts at its first line.
        let area = div()
            .id(SharedString::from(path.clone()))
            .look(code_look)
            .child(div().flex_none().px_4().py_3().children(lines));
        div()
            .id("code")
            .role(Role::Region)
            .aria_label(format!("Code of {path}"))
            .flex()
            .min_h_0()
            .min_w_0()
            .flex_1()
            .flex_col()
            .child(header)
            .child(area)
    }
}
