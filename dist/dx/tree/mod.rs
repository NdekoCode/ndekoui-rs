use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::tree::{
    TreeInstance, TreeItemElement, TreeItemInstance, TreeItemRoot, TreeRoot,
};
pub use ndekoui_dioxus::tree::{use_tree, use_tree_with};

/// The indent of one level, in pixels, when the tree gives none.
const DEFAULT_INDENT: f64 = 20.0;

const TREE_CLASS: &str = "flex flex-col";

const TREE_ITEM_CLASS: &str = "z-10 ps-(--tree-padding) outline-none select-none not-last:pb-0.5 focus:z-20 data-[disabled]:pointer-events-none data-[disabled]:opacity-50";

const LABEL: &str = concat!(
    "flex items-center gap-1.5 rounded-md px-2 py-1.5 text-start text-[13px] transition-colors not-in-data-[folder=true]:ps-7.5 ",
    "hover:bg-foreground/5 in-data-[selected=true]:bg-primary/[0.08] in-data-[selected=true]:text-foreground ",
    "in-data-[drag-target=true]:bg-primary/10 in-data-[search-match=true]:bg-warning/15 ",
    "in-focus-visible:ring-[3px] in-focus-visible:ring-ring/25 ",
    "[&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
);

const CHEVRON_CLASS: &str = "text-muted-foreground size-4 transition-transform duration-200 ease-(--ease-out-strong) in-aria-[expanded=false]:-rotate-90";

const DRAG_LINE: &str = "bg-primary before:border-primary before:bg-background absolute z-30 -mt-px h-0.5 w-[unset] before:absolute before:-top-[3px] before:left-0 before:size-2 before:rounded-full before:border-2";

/// What a tree hands its parts: the indent of one level, the tree and,
/// inside a row, the row itself. Each part provides it as a memo of its
/// props, so a row follows a new indent and a label follows a new item.
#[derive(Clone, PartialEq)]
struct TreeContext {
    indent: f64,
    tree: Option<TreeInstance>,
    current_item: Option<TreeItemInstance>,
}

/// The context of the tree or the row around, if any.
fn use_tree_context() -> Option<Memo<TreeContext>> {
    try_use_context::<Memo<TreeContext>>()
}

/// The indent the tree around gives, followed as it changes.
fn indent_of(around: Option<Memo<TreeContext>>) -> f64 {
    let Some(context) = around else {
        return DEFAULT_INDENT;
    };
    context.read().indent
}

/// The row of the `TreeItem` around, followed as it changes.
fn current_item_of(around: Option<Memo<TreeContext>>) -> Option<TreeItemInstance> {
    let context = around?;
    let current = context.read();
    current.current_item.clone()
}

/// The tree around, if any.
fn tree_of(around: Option<Memo<TreeContext>>) -> Option<TreeInstance> {
    let context = around?;
    let current = context.read();
    current.tree
}

/// The caller's inline style, then one custom property.
fn style_with(caller_style: Option<String>, property: &str, pixels: f64) -> String {
    let own = format!("{property}:{pixels}px");
    let Some(caller) = caller_style else {
        return own;
    };
    format!("{caller};{own}")
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return "true";
    }
    "false"
}

/// `data-selected`, on the rows of a tree that selects only.
fn selected_state_of(item: &TreeItemInstance) -> Option<&'static str> {
    let tree = item.tree();
    if !tree.has_selection() {
        return None;
    }
    let is_selected = item.is_selected();
    Some(bool_text(is_selected))
}

/// `data-drag-target`, on the rows of a tree with drag and drop only.
fn drag_target_state_of(item: &TreeItemInstance) -> Option<&'static str> {
    let tree = item.tree();
    if !tree.has_drag() {
        return None;
    }
    let is_drag_target = item.is_drag_target();
    Some(bool_text(is_drag_target))
}

/// `data-search-match`, on the rows of a tree that searches only.
fn search_state_of(item: &TreeItemInstance) -> Option<&'static str> {
    let tree = item.tree();
    if !tree.has_search() {
        return None;
    }
    let is_matching = item.is_matching_search();
    Some(bool_text(is_matching))
}

/// A tree of rows, each indented by its level. `tree` comes from
/// `use_tree`, and its rows are drawn as `TreeItem`s.
#[component]
pub fn Tree(
    tree: TreeInstance,
    #[props(default = DEFAULT_INDENT)] indent: f64,
    #[props(into)] aria_label: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(into)] style: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_memo(use_reactive((&indent, &tree), |(indent, tree)| {
        TreeContext {
            indent,
            tree: Some(tree),
            current_item: None,
        }
    }));
    use_context_provider(|| context);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TREE_CLASS, &caller_classes]);
    let tree_style = style_with(style, "--tree-indent", indent);

    rsx! {
        TreeRoot {
            tree,
            aria_label,
            class: classes,
            style: tree_style,
            attributes,
            "data-slot": "tree",
            {children}
        }
    }
}

/// A row of the tree: a `<button>`, or the element `element` names,
/// indented by its level, which opens or closes a folder.
#[component]
pub fn TreeItem(
    item: TreeItemInstance,
    #[props(default)] element: TreeItemElement,
    #[props(into)] class: Option<String>,
    #[props(into)] style: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let around = use_tree_context();
    let indent = indent_of(around);
    let context = use_memo(use_reactive((&indent, &item), |(indent, item)| {
        TreeContext {
            indent,
            tree: Some(item.tree()),
            current_item: Some(item),
        }
    }));
    use_context_provider(|| context);
    let is_folder = item.is_folder();
    let meta = item.meta();
    let level = meta.map(|meta| meta.level).unwrap_or_default();
    let padding = level as f64 * indent;
    let item_style = style_with(style, "--tree-padding", padding);
    let is_focused = item.is_focused();
    let selected_state = selected_state_of(&item);
    let drag_target_state = drag_target_state_of(&item);
    let search_state = search_state_of(&item);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TREE_ITEM_CLASS, &caller_classes]);

    rsx! {
        TreeItemRoot {
            item,
            element,
            class: classes,
            style: item_style,
            attributes,
            "data-slot": "tree-item",
            "data-focus": bool_text(is_focused),
            "data-folder": bool_text(is_folder),
            "data-selected": selected_state,
            "data-drag-target": drag_target_state,
            "data-search-match": search_state,
            {children}
        }
    }
}

/// The label of a row: a chevron that turns as a folder opens, then the
/// item's name, or `children` in its place. It reads its row from the
/// `TreeItem` around it, unless `item` is given.
#[component]
pub fn TreeItemLabel(
    item: Option<TreeItemInstance>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let around = use_tree_context();
    let context_item = current_item_of(around);
    let shown_item = item.or(context_item);
    let Some(item) = shown_item else {
        return rsx! {};
    };
    let is_folder = item.is_folder();
    let name = item.name();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[LABEL, &caller_classes]);

    rsx! {
        span { "data-slot": "tree-item-label", class: classes, ..attributes,
            if is_folder {
                ChevronDownIcon { class: CHEVRON_CLASS }
            }
            if let Some(children) = children {
                {children}
            } else {
                "{name}"
            }
        }
    }
}

/// The line that shows where the rows dragged would land between two rows,
/// placed by the tree around it. It draws nothing outside a tree with drag
/// and drop, as ndekoui's draws nothing without headless-tree's.
#[component]
pub fn TreeDragLine(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let around = use_tree_context();
    let tree = tree_of(around);
    let dragging_tree = tree.filter(TreeInstance::has_drag);
    let Some(tree) = dragging_tree else {
        return rsx! {};
    };
    let line_style = tree.drag_line_style();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[DRAG_LINE, &caller_classes]);

    rsx! {
        div { style: line_style, class: classes, ..attributes }
    }
}
