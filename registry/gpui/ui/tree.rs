#![allow(dead_code, reason = "a project uses only some of the parts")]

use ndekoui_gpui::control::Attributes;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;
pub use ndekoui_gpui::tree::{
    AssistiveDndState, CheckedState, ChildrenReader, CustomHotkey, DragAndDrop, DragPlace,
    DragTarget, ItemAction, ItemClick, ItemMeta, ItemReader, Modifiers, TreeConfig, TreeDataLoader,
    TreeFeatures, TreeInstance, TreeItemElement, TreeItemInstance, TreeState, use_tree,
    use_tree_with,
};
use ndekoui_gpui::tree::{TreeItemRoot, TreeRoot};

const DEFAULT_INDENT: f64 = 20.0;

/// A row that paints its own tint sets this one see-through.
const LABEL_TINT: &str = "tree-label-tint";

const ITEM_GROUP: &str = "tree-item";

#[derive(Clone)]
struct TreeContext {
    indent: f64,
    tree: Option<TreeInstance>,
    current_item: Option<TreeItemInstance>,
}

fn label_look(item: &TreeItemInstance) -> Look {
    let tree = item.tree();
    let wash = theme().foreground.opacity(0.05);
    let halo = theme().ring.opacity(0.25);
    let mut look = Look::new()
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(theme().radius_md)
        .px_2()
        .py(px(6.0))
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(wash))
        .group_focus_visible(ITEM_GROUP, move |look| look.ring(px(3.0), halo))
        .svg_look(|look| look.flex_shrink_0())
        .svg_default(|look| look.size_4());
    if !item.is_folder() {
        look = look.pl(px(30.0));
    }
    let is_selected = tree.has_selection() && item.is_selected();
    if is_selected {
        let tint = theme().primary.opacity(0.08);
        let own = move |look: Look, vars: &Vars| look.bg(vars.color_or(LABEL_TINT, tint));
        look = look
            .using(own)
            .text_color(theme().foreground)
            .hover(move |look| look.using(own));
    }
    let is_drag_target = tree.has_drag() && item.is_drag_target();
    if is_drag_target {
        look = look.bg(theme().primary.opacity(0.1));
    }
    let is_matching = tree.has_search() && item.is_matching_search();
    if is_matching {
        let tint = theme().warning.opacity(0.15);
        look = look.bg(tint).hover(move |look| look.bg(tint));
    }
    look
}

fn chevron_look(is_expanded: bool) -> Look {
    let look = Look::new()
        .size_4()
        .text_color(theme().muted_foreground)
        .transition(Moves::MOVE, 200, Curve::OutStrong);
    if is_expanded {
        return look.rotate(0.0);
    }
    look.rotate(-90.0)
}

pub struct Tree {
    key: Key,
    tree: Option<TreeInstance>,
    indent: f64,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(Tree);
ndekoui_gpui::default_new!(Tree);
ndekoui_gpui::attributes!(Tree);

impl Tree {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tree: None,
            indent: DEFAULT_INDENT,
            look: Look::new(),
            attributes: Attributes::new("tree"),
            children: Vec::new(),
        }
    }

    pub fn tree(mut self, tree: TreeInstance) -> Self {
        self.tree = Some(tree);
        self
    }

    pub fn indent(mut self, indent: f64) -> Self {
        self.indent = indent;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Tree {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Tree {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let tree = self.tree.expect("a tree takes the value of use_tree");
        let context = TreeContext {
            indent: self.indent,
            tree: Some(tree),
            current_item: None,
        };
        let look = Look::new()
            .flex()
            .flex_col()
            .var("tree-indent", px(self.indent as f32));
        let rows = TreeRoot::new()
            .attributes(self.attributes)
            .look(cn([look, self.look]))
            .tree(tree)
            .children(self.children);
        provide(context, rows)
    }
}

pub struct TreeItem {
    key: Key,
    item: Option<TreeItemInstance>,
    element: TreeItemElement,
    look: Look,
    attributes: Attributes,
    children: Vec<AnyElement>,
}

component!(TreeItem);
ndekoui_gpui::default_new!(TreeItem);
ndekoui_gpui::attributes!(TreeItem);

impl TreeItem {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            item: None,
            element: TreeItemElement::default(),
            look: Look::new(),
            attributes: Attributes::new("tree-item"),
            children: Vec::new(),
        }
    }

    pub fn item(mut self, item: TreeItemInstance) -> Self {
        self.item = Some(item);
        self
    }

    pub fn element(mut self, element: TreeItemElement) -> Self {
        self.element = element;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for TreeItem {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TreeItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let item = self.item.expect("a tree item takes an item of the tree");
        let tree = item.tree();
        let around = try_use_context::<TreeContext>(window, cx);
        let indent = around.map_or(DEFAULT_INDENT, |context| context.indent);
        let context = TreeContext {
            indent,
            tree: Some(tree),
            current_item: Some(item.clone()),
        };
        let meta = item.meta();
        let level = meta.map(|meta| meta.level).unwrap_or_default();
        let padding = level as f64 * indent;
        let look = Look::new()
            .group(ITEM_GROUP)
            .pl(px(padding as f32))
            .select_none()
            .var("tree-padding", px(padding as f32))
            .not_last(|look| look.pb(px(2.0)));
        let is_selected = tree.has_selection() && item.is_selected();
        let is_drag_target = tree.has_drag() && item.is_drag_target();
        let is_matching = tree.has_search() && item.is_matching_search();
        let row = TreeItemRoot::new()
            .attributes(self.attributes)
            .look(cn([look, self.look]))
            .element(self.element)
            .data("focus=true", item.is_focused())
            .data("folder=true", item.is_folder())
            .data("selected=true", is_selected)
            .data("drag-target=true", is_drag_target)
            .data("search-match=true", is_matching)
            .item(item)
            .children(self.children);
        provide(context, row)
    }
}

pub struct TreeItemLabel {
    key: Key,
    item: Option<TreeItemInstance>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(TreeItemLabel);
ndekoui_gpui::default_new!(TreeItemLabel);

impl TreeItemLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            item: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn item(mut self, item: impl Into<Option<TreeItemInstance>>) -> Self {
        self.item = item.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for TreeItemLabel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TreeItemLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let around = try_use_context::<TreeContext>(window, cx);
        let context_item = around.and_then(|context| context.current_item);
        let shown_item = self.item.or(context_item);
        let Some(item) = shown_item else {
            return div().into_any_element();
        };
        let chevron = item
            .is_folder()
            .then(|| ChevronDownIcon::new().look(chevron_look(item.is_expanded())));
        let has_children = !self.children.is_empty();
        let name = (!has_children).then(|| item.name());
        div()
            .look(cn([label_look(&item), self.look]))
            .data("slot=tree-item-label", true)
            .children(chevron)
            .children(self.children)
            .children(name)
            .into_any_element()
    }
}

pub struct TreeDragLine {
    key: Key,
    look: Look,
}

component!(TreeDragLine);
ndekoui_gpui::default_new!(TreeDragLine);

impl TreeDragLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for TreeDragLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let around = try_use_context::<TreeContext>(window, cx);
        let tree = around.and_then(|context| context.tree);
        let line = tree.and_then(|tree| tree.drag_line());
        let Some(line) = line else {
            return div().into_any_element();
        };
        let look = Look::new()
            .absolute()
            .left(px(line.left as f32))
            .top(px(line.top as f32))
            .w(px(line.width as f32))
            .h(px(2.0))
            .bg(theme().primary);
        let knob = div()
            .absolute()
            .top(px(-3.0))
            .left_0()
            .size_2()
            .rounded_full()
            .border_2()
            .border_color(theme().primary)
            .bg(theme().background);
        div()
            .look(cn([look, self.look]))
            .child(knob)
            .into_any_element()
    }
}
