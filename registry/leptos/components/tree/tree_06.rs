use std::rc::Rc;

use leptos::prelude::*;
use ndekoui_leptos::icons::{FileIcon, PencilIcon};
use ndekoui_leptos::tree::{
    TreeConfig, TreeDataLoader, TreeFeatures, TreeInstance, TreeItemElement, TreeItemInstance,
    TreeState,
};

use super::parts::tree_data::{
    Branch, FlatNodes, NodeItem, flatten_branches, is_flat_folder, node_name_of,
};
use super::parts::tree_glyphs::entry_glyph;
use super::parts::tree_rows::TreeRows;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::tree::{Tree, TreeItemLabel, use_tree_with};

static LIBRARY: Branch = Branch {
    id: "library",
    name: "Corvale research library",
    children: &[
        Branch {
            id: "competitors",
            name: "Competitors",
            children: &[
                Branch {
                    id: "pricing-pages",
                    name: "Pricing pages",
                    children: &[],
                },
                Branch {
                    id: "teardown-notes",
                    name: "Teardown notes",
                    children: &[],
                },
                Branch {
                    id: "win-and-loss-calls",
                    name: "Win and loss calls",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "interviews",
            name: "Interviews",
            children: &[
                Branch {
                    id: "churn-round",
                    name: "Churn round",
                    children: &[],
                },
                Branch {
                    id: "onboarding-round",
                    name: "Onboarding round",
                    children: &[],
                },
                Branch {
                    id: "pilot-debriefs",
                    name: "Pilot debriefs",
                    children: &[],
                },
            ],
        },
        Branch {
            id: "market-sizing",
            name: "Market sizing",
            children: &[],
        },
        Branch {
            id: "reading-list",
            name: "Reading list",
            children: &[],
        },
    ],
};

const OPEN_AT_START: [&str; 1] = ["interviews"];

const FOCUSED_AT_START: &str = "churn-round";

/// A line of 20px is what the rename field takes once its margins are
/// counted, so a row keeps its height when it opens.
const LABEL_AS_TALL_AS_THE_FIELD: &str = "leading-5";

const RENAME_FIELD: &str = "-my-1 h-7 flex-1 px-1.5";

fn name_in(nodes: &FlatNodes, node_id: &str) -> String {
    let Some(node) = nodes.get(node_id) else {
        return String::new();
    };
    node.name.to_lowercase()
}

/// The children of `node_id`, sorted by name as `localeCompare` does,
/// without telling capitals apart.
fn sorted_child_ids_of(nodes: &FlatNodes, node_id: &str) -> Vec<String> {
    let Some(node) = nodes.get(node_id) else {
        return Vec::new();
    };
    let mut child_ids = node.child_ids.clone();
    child_ids.sort_by_key(|child_id| name_in(nodes, child_id));
    child_ids
}

fn rename_node(nodes: &mut FlatNodes, node_id: &str, name: String) {
    let Some(node) = nodes.get_mut(node_id) else {
        return;
    };
    node.name = name;
}

/// A field inside a button loses its spaces and its clicks in some
/// browsers, so the row being renamed is a plain element.
fn element_of(row: TreeItemInstance) -> TreeItemElement {
    if row.is_renaming() {
        return TreeItemElement::Div;
    }
    TreeItemElement::Button
}

fn initial_state() -> TreeState {
    let expanded_ids = OPEN_AT_START.iter().map(|node_id| node_id.to_string());
    TreeState {
        expanded_items: expanded_ids.collect(),
        selected_items: vec![FOCUSED_AT_START.to_string()],
        focused_item: Some(FOCUSED_AT_START.to_string()),
        ..TreeState::default()
    }
}

fn rename_focused_row(tree: TreeInstance) {
    let Some(focused_row) = tree.focused_item() else {
        return;
    };
    focused_row.start_renaming();
}

/// The tree reads the nodes through the signal, so its rows follow every
/// rename and stay sorted.
fn tree_config(nodes: RwSignal<FlatNodes>) -> TreeConfig<NodeItem> {
    let get_item = move |node_id: &str| nodes.with(|nodes| nodes.get(node_id).cloned());
    let get_children = move |node_id: &str| nodes.with(|nodes| sorted_child_ids_of(nodes, node_id));
    let data_loader = TreeDataLoader {
        get_item: Rc::new(get_item),
        get_children: Rc::new(get_children),
    };
    TreeConfig {
        initial_state: initial_state(),
        root_item_id: LIBRARY.id.to_string(),
        get_item_name: Rc::new(node_name_of),
        is_item_folder: Rc::new(is_flat_folder),
        data_loader,
        on_primary_action: None,
    }
}

fn rename_row(
    nodes: RwSignal<FlatNodes>,
    notice: RwSignal<String>,
    row: TreeItemInstance,
    typed_name: String,
) {
    let trimmed_name = typed_name.trim();
    let new_name = trimmed_name.to_string();
    let old_name = row.name();
    let is_blank = new_name.is_empty();
    let is_unchanged = new_name == old_name;
    if is_blank || is_unchanged {
        return;
    }
    let row_id = row.id();
    let message = format!("Renamed {old_name} to {new_name}");
    nodes.update(|nodes| rename_node(nodes, &row_id, new_name));
    notice.set(message);
}

/// The field that renames `row`: it takes the focus with the whole name
/// selected, Enter keeps the new name, and Escape or leaving it drops it.
#[component]
fn RenameField(row: TreeItemInstance) -> impl IntoView {
    let tree = row.tree();
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let name = row.name();
    let label = format!("New name for {name}");
    let value = Signal::derive(move || tree.renaming_value());
    let change_value = move |value: String| tree.set_renaming_value(value);
    let drop_name = move |_| tree.abort_renaming();
    let keep_click_in_field = |event: leptos::ev::MouseEvent| event.stop_propagation();
    let select_whole_name = move |_| {
        if let Some(input) = input_ref.get_untracked() {
            input.select();
        }
    };
    Effect::new(move |_| {
        if let Some(input) = input_ref.get() {
            let _ = input.focus();
        }
    });

    view! {
        <Input
            node_ref=input_ref
            value=value
            on_value_change=change_value
            class=RENAME_FIELD
            attr:aria-label=label
            on:blur=drop_name
            on:click=keep_click_in_field
            on:focus=select_whole_name
        />
    }
}

fn name_view_of(row: TreeItemInstance, is_renaming: bool) -> AnyView {
    if is_renaming {
        return view! { <RenameField row=row /> }.into_any();
    }
    let name = move || row.name();
    view! { <span class="truncate">{name}</span> }.into_any()
}

/// The row's name, or the field that renames it.
#[component]
fn RowName(row: TreeItemInstance) -> impl IntoView {
    let watched_row = row.clone();
    let is_renaming = Memo::new(move |_| watched_row.is_renaming());
    move || name_view_of(row.clone(), is_renaming.get())
}

fn file_row(item: TreeItemInstance) -> AnyView {
    let is_folder = item.is_folder();
    view! {
        <TreeItemLabel class=LABEL_AS_TALL_AS_THE_FIELD>
            {entry_glyph(is_folder, FileIcon)}
            <RowName row=item />
        </TreeItemLabel>
    }
    .into_any()
}

/// F2 or the Rename button opens a field on the focused row; the new name
/// sorts the row to its place.
#[component]
pub fn Tree06() -> impl IntoView {
    let library = flatten_branches(&LIBRARY);
    let nodes = RwSignal::new(library);
    let notice = RwSignal::new(String::new());
    let on_rename =
        move |row: TreeItemInstance, typed_name: String| rename_row(nodes, notice, row, typed_name);
    let features = TreeFeatures {
        selection: true,
        renaming: true,
        on_rename: Some(Rc::new(on_rename)),
        ..TreeFeatures::default()
    };
    let tree = use_tree_with(tree_config(nodes), features);
    let rename_focused = move |_| rename_focused_row(tree);

    view! {
        <div class="relative flex w-full flex-col gap-2">
            <div class="flex items-center justify-between gap-2">
                <h3 class="text-muted-foreground truncate text-xs font-medium">"Research library"</h3>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:aria-keyshortcuts="F2"
                    on_click=rename_focused
                >
                    <PencilIcon />
                    "Rename"
                    <Kbd>"F2"</Kbd>
                </Button>
            </div>
            <Tree tree=tree aria_label=LIBRARY.name>
                <TreeRows tree=tree label=file_row element=element_of travels=true />
            </Tree>
            <LiveRegion message=notice />
        </div>
    }
}
