use leptos::context::Provider;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::tree::{
    TreeInstance, TreeItemElement, TreeItemInstance, TreeItemRoot, TreeRoot,
};
pub use ndekoui_leptos::tree::{use_tree, use_tree_with};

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
/// inside a row, the row itself. Each part provides it from an owner of its
/// own, so a row never hands its item to the rows beside it.
#[derive(Clone)]
struct TreeContext {
    indent: Signal<f64>,
    tree: Option<TreeInstance>,
    current_item: Option<TreeItemInstance>,
}

fn tree_context() -> TreeContext {
    let provided = use_context::<TreeContext>();
    provided.unwrap_or_else(|| TreeContext {
        indent: Signal::stored(DEFAULT_INDENT),
        tree: None,
        current_item: None,
    })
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
    #[prop(into, default = Signal::stored(DEFAULT_INDENT))] indent: Signal<f64>,
    #[prop(into, optional)] aria_label: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = TreeContext {
        indent,
        tree: Some(tree),
        current_item: None,
    };
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TREE_CLASS, &caller_classes])
    });
    let tree_style = Signal::derive(move || {
        let caller_style = style.get();
        style_with(caller_style, "--tree-indent", indent.get())
    });

    view! {
        <Provider value=context>
            <TreeRoot
                tree=tree
                aria_label=aria_label
                class=classes
                style=tree_style
                attr:data-slot="tree"
            >
                {children()}
            </TreeRoot>
        </Provider>
    }
}

/// A row of the tree: a `<button>`, or the element `element` names,
/// indented by its level, which opens or closes a folder.
#[component]
pub fn TreeItem(
    item: TreeItemInstance,
    #[prop(optional)] element: TreeItemElement,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] style: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let indent = tree_context().indent;
    let context = TreeContext {
        indent,
        tree: Some(item.tree()),
        current_item: Some(item.clone()),
    };
    let is_folder = item.is_folder();
    let item_style = {
        let item = item.clone();
        Signal::derive(move || {
            let meta = item.meta();
            let level = meta.map(|meta| meta.level).unwrap_or_default();
            let padding = level as f64 * indent.get();
            let caller_style = style.get();
            style_with(caller_style, "--tree-padding", padding)
        })
    };
    let focus_state = {
        let item = item.clone();
        move || bool_text(item.is_focused())
    };
    let selected_state = {
        let item = item.clone();
        move || selected_state_of(&item)
    };
    let drag_target_state = {
        let item = item.clone();
        move || drag_target_state_of(&item)
    };
    let search_state = {
        let item = item.clone();
        move || search_state_of(&item)
    };
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TREE_ITEM_CLASS, &caller_classes])
    });

    view! {
        <Provider value=context>
            <TreeItemRoot
                item=item
                element=element
                class=classes
                style=item_style
                attr:data-slot="tree-item"
                attr:data-focus=focus_state
                attr:data-folder=bool_text(is_folder)
                attr:data-selected=selected_state
                attr:data-drag-target=drag_target_state
                attr:data-search-match=search_state
            >
                {children()}
            </TreeItemRoot>
        </Provider>
    }
}

/// The label of a row: a chevron that turns as a folder opens, then the
/// item's name, or `children` in its place. It reads its row from the
/// `TreeItem` around it, unless `item` is given.
#[component]
pub fn TreeItemLabel(
    #[prop(optional)] item: Option<TreeItemInstance>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context_item = tree_context().current_item;
    let shown_item = item.or(context_item);
    let Some(item) = shown_item else {
        return ().into_any();
    };
    let is_folder = item.is_folder();
    let label = match children {
        Some(children) => children().into_any(),
        None => item.name().into_any(),
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[LABEL, &caller_classes])
    };
    let chevron = is_folder.then(|| view! { <ChevronDownIcon class=CHEVRON_CLASS /> });

    view! {
        <span data-slot="tree-item-label" class=classes>
            {chevron}
            {label}
        </span>
    }
    .into_any()
}

/// The line that shows where the rows dragged would land between two rows,
/// placed by the tree around it. It draws nothing outside a tree with drag
/// and drop, as ndekoui's draws nothing without headless-tree's.
#[component]
pub fn TreeDragLine(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let tree = tree_context().tree;
    let dragging_tree = tree.filter(TreeInstance::has_drag);
    let Some(tree) = dragging_tree else {
        return ().into_any();
    };
    let line_style = move || tree.drag_line_style();
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[DRAG_LINE, &caller_classes])
    };

    view! { <div style=line_style class=classes></div> }.into_any()
}
