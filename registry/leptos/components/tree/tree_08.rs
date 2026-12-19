use std::rc::Rc;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleXIcon, FilterIcon, FolderIcon, FolderOpenIcon};
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::tree::{
    TreeConfig, TreeDataLoader, TreeFeatures, TreeInstance, TreeItemInstance, TreeState,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::input::Input;
use crate::components::ui::tree::{Tree, TreeItem, TreeItemLabel, use_tree_with};

/// A team, and the ids of the teams inside it.
struct Team {
    id: &'static str,
    name: &'static str,
    children: &'static [&'static str],
}

/// What the tree reads for an id: its team, or none for an id the data
/// does not hold.
type TeamItem = Option<&'static Team>;

static TEAMS: [Team; 18] = [
    Team {
        id: "company",
        name: "Company",
        children: &["engineering", "marketing", "operations"],
    },
    Team {
        id: "engineering",
        name: "Engineering",
        children: &["frontend", "backend", "platform-team"],
    },
    Team {
        id: "frontend",
        name: "Frontend",
        children: &["design-system", "web-platform"],
    },
    Team {
        id: "design-system",
        name: "Design System",
        children: &["components", "tokens", "guidelines"],
    },
    Team {
        id: "components",
        name: "Components",
        children: &[],
    },
    Team {
        id: "tokens",
        name: "Tokens",
        children: &[],
    },
    Team {
        id: "guidelines",
        name: "Guidelines",
        children: &[],
    },
    Team {
        id: "web-platform",
        name: "Web Platform",
        children: &[],
    },
    Team {
        id: "backend",
        name: "Backend",
        children: &["apis", "infrastructure"],
    },
    Team {
        id: "apis",
        name: "APIs",
        children: &[],
    },
    Team {
        id: "infrastructure",
        name: "Infrastructure",
        children: &[],
    },
    Team {
        id: "platform-team",
        name: "Platform Team",
        children: &[],
    },
    Team {
        id: "marketing",
        name: "Marketing",
        children: &["content", "seo"],
    },
    Team {
        id: "content",
        name: "Content",
        children: &[],
    },
    Team {
        id: "seo",
        name: "SEO",
        children: &[],
    },
    Team {
        id: "operations",
        name: "Operations",
        children: &["hr", "finance"],
    },
    Team {
        id: "hr",
        name: "HR",
        children: &[],
    },
    Team {
        id: "finance",
        name: "Finance",
        children: &[],
    },
];

const INDENT: f64 = 20.0;

const ROOT_ID: &str = "company";

const EXPANDED_ITEMS: [&str; 3] = ["engineering", "frontend", "design-system"];

const CLEAR_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 absolute inset-y-0 end-1 my-auto flex size-6 items-center justify-center rounded-md outline-none transition-[color,background-color,box-shadow] focus-visible:ring-[3px]";

const FILTER_MARK: &str = "text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex w-8 items-center justify-center peer-disabled:opacity-50";

const NO_MATCH: &str = "text-muted-foreground px-3 py-4 text-center text-[13px]";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const GLYPH: &str = "text-muted-foreground col-start-1 row-start-1 size-4 transition-[opacity,scale,filter] duration-150 ease-out-strong";

const SHOWN_WHEN_CLOSED: &str =
    "in-aria-expanded:scale-60 in-aria-expanded:opacity-0 in-aria-expanded:blur-[2px]";

const SHOWN_WHEN_OPEN: &str = "scale-60 opacity-0 blur-[2px] in-aria-expanded:scale-100 in-aria-expanded:opacity-100 in-aria-expanded:blur-none";

fn swap_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    SWAP
}

fn team_of(team_id: &str) -> TeamItem {
    TEAMS.iter().find(|team| team.id == team_id)
}

fn name_of(item: &TeamItem) -> String {
    let Some(team) = item else {
        return String::new();
    };
    team.name.to_string()
}

fn has_children(item: &TeamItem) -> bool {
    let Some(team) = item else {
        return false;
    };
    !team.children.is_empty()
}

fn child_ids_of(team_id: &str) -> Vec<String> {
    let Some(team) = team_of(team_id) else {
        return Vec::new();
    };
    let ids = team.children.iter().map(|child_id| child_id.to_string());
    ids.collect()
}

fn parent_of(team_id: &str) -> Option<&'static str> {
    let parent = TEAMS.iter().find(|team| {
        let mut children = team.children.iter();
        children.any(|child_id| *child_id == team_id)
    });
    parent.map(|team| team.id)
}

fn ancestors_of(team_id: &str) -> Vec<String> {
    let mut ancestors = Vec::new();
    let mut parent = parent_of(team_id);
    while let Some(parent_id) = parent {
        ancestors.push(parent_id.to_string());
        parent = parent_of(parent_id);
    }
    ancestors
}

fn descendants_of(team_id: &str) -> Vec<String> {
    let mut descendants = Vec::new();
    for child_id in child_ids_of(team_id) {
        let below = descendants_of(&child_id);
        descendants.push(child_id);
        descendants.extend(below);
    }
    descendants
}

fn matches(team_id: &str, normalized_query: &str) -> bool {
    let team = team_of(team_id);
    let name = team.map(|team| team.name).unwrap_or_default();
    let lowered_name = name.to_lowercase();
    lowered_name.contains(normalized_query)
}

/// The teams that match `query`, with their parents and the teams inside
/// them.
fn visible_ids_for(query: &str) -> Vec<String> {
    let normalized_query = query.to_lowercase();
    let mut visible_ids: Vec<String> = Vec::new();
    for team_id in descendants_of(ROOT_ID) {
        if !matches(&team_id, &normalized_query) {
            continue;
        }
        let mut related = vec![team_id.clone()];
        related.extend(ancestors_of(&team_id));
        related.extend(descendants_of(&team_id));
        for related_id in related {
            let is_known = visible_ids.contains(&related_id);
            if !is_known {
                visible_ids.push(related_id);
            }
        }
    }
    visible_ids
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return "true";
    }
    "false"
}

/// `data-visible`: every row shows while nothing is typed.
fn visible_state_of(team_id: &str, query: &str, visible_ids: &[String]) -> &'static str {
    if query.is_empty() {
        return bool_text(true);
    }
    let is_visible = visible_ids.iter().any(|visible_id| visible_id == team_id);
    bool_text(is_visible)
}

fn expanded_items() -> Vec<String> {
    let ids = EXPANDED_ITEMS.iter().map(|team_id| team_id.to_string());
    ids.collect()
}

fn tree_config() -> TreeConfig<TeamItem> {
    let initial_state = TreeState {
        expanded_items: expanded_items(),
        ..TreeState::default()
    };
    let data_loader = TreeDataLoader {
        get_item: Rc::new(team_of),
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

fn tree_features() -> TreeFeatures {
    TreeFeatures {
        selection: true,
        search: true,
        expand_all: true,
        ..TreeFeatures::default()
    }
}

fn folder_glyph() -> AnyView {
    let closed_class = cn(&[GLYPH, SHOWN_WHEN_CLOSED]);
    let open_class = cn(&[GLYPH, SHOWN_WHEN_OPEN]);
    view! {
        <span class="grid">
            <FolderIcon class=closed_class />
            <FolderOpenIcon class=open_class />
        </span>
    }
    .into_any()
}

/// The filter takes `value`: the tree marks the matches and opens every
/// folder, or goes back to the folders open at the start once it is empty.
fn apply_query(tree: TreeInstance, query: RwSignal<String>, value: String) {
    query.set(value.clone());
    tree.set_search(value.clone());
    let has_value = !value.is_empty();
    if has_value {
        tree.expand_all();
        return;
    }
    tree.set_expanded_items(expanded_items());
}

/// One team, hidden while the filter leaves it out.
#[component]
fn TeamRow(
    item: TreeItemInstance,
    query: RwSignal<String>,
    visible_ids: Memo<Vec<String>>,
) -> impl IntoView {
    let team_id = item.id();
    let is_folder = item.is_folder();
    let name = item.name();
    let visible = move || {
        let text = query.get();
        visible_ids.with(|ids| visible_state_of(&team_id, &text, ids))
    };
    let glyph = is_folder.then(folder_glyph);

    view! {
        <TreeItem item=item class="data-[visible=false]:hidden" attr:data-visible=visible>
            <TreeItemLabel>
                <span class="flex items-center gap-2">
                    {glyph}
                    {name}
                </span>
            </TreeItemLabel>
        </TreeItem>
    }
}

/// Only the matches and their folders stay in the tree.
#[component]
pub fn Tree08() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_motion = Signal::derive(move || swap_motion_of(should_reduce_motion.get()));
    let tree = use_tree_with(tree_config(), tree_features());
    let query_value = Signal::derive(move || query.get());
    let has_query = Signal::derive(move || query.with(|text| !text.is_empty()));
    let visible_ids = Memo::new(move |_| query.with(|text| visible_ids_for(text)));
    let has_no_match = Signal::derive(move || {
        let is_none_visible = visible_ids.with(Vec::is_empty);
        has_query.get() && is_none_visible
    });
    let clear_presence = use_presence(has_query, swap_motion);
    let change_query = move |value: String| apply_query(tree, query, value);
    let clear_query = move |_| {
        apply_query(tree, query, String::new());
        if let Some(input) = input_ref.get_untracked() {
            let _ = input.focus();
        }
    };
    let rows = move || tree.items();

    view! {
        <div class="flex w-full flex-col gap-2">
            <div class="relative">
                <Input
                    node_ref=input_ref
                    value=query_value
                    on_value_change=change_query
                    class="peer ps-8 pe-8"
                    attr:r#type="search"
                    attr:placeholder="Filter teams"
                    attr:aria-label="Filter teams"
                />
                <span class=FILTER_MARK>
                    <FilterIcon class="size-4" />
                </span>
                <Show when=move || clear_presence.is_mounted()>
                    <button
                        type="button"
                        class=CLEAR_BUTTON
                        aria-label="Clear filter"
                        style=move || clear_presence.style()
                        node_ref=clear_presence.node()
                        on:click=clear_query
                    >
                        <CircleXIcon class="size-4" />
                    </button>
                </Show>
            </div>
            <AnimatedSize>
                <Tree tree=tree aria_label="Project files" indent=INDENT>
                    <For each=rows key=|item| item.id() let:item>
                        <TeamRow item=item query=query visible_ids=visible_ids />
                    </For>
                </Tree>
                <Show when=move || has_no_match.get()>
                    <p class=NO_MATCH>"No teams match \u{201c}"{move || query.get()}"\u{201d}."</p>
                </Show>
            </AnimatedSize>
        </div>
    }
}
