use std::rc::Rc;

use gpui::FocusHandle;
use ndekoui_gpui::icons::{CircleXIcon, FilterIcon, FolderIcon, FolderOpenIcon};
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tree::{
    TreeConfig, TreeDataLoader, TreeFeatures, TreeInstance, TreeItemInstance, TreeState,
};
use ndekoui_gpui::{control, html};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::input::Input;
use crate::components::ui::tree::{Tree, TreeItem, TreeItemLabel, use_tree_with};

struct Team {
    id: &'static str,
    name: &'static str,
    children: &'static [&'static str],
}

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

fn clear_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_0()
        .bottom_0()
        .right_1()
        .my_auto()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn filter_mark_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .flex()
        .w_8()
        .items_center()
        .justify_center()
        .peer_data("peer", "disabled", |look| look.opacity(0.5))
}

fn no_match_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .px_3()
        .py_4()
        .text_center()
        .text_size(px(13.0))
}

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

fn glyph_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .col_start(1)
        .row_start(1)
        .size_4()
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
}

fn shown_when_closed_look() -> Look {
    Look::new().in_data("aria-expanded", |look| {
        look.scale(0.6).opacity(0.0).blur(px(2.0))
    })
}

fn shown_when_open_look() -> Look {
    Look::new()
        .scale(0.6)
        .opacity(0.0)
        .blur(px(2.0))
        .in_data("aria-expanded", |look| {
            look.scale(1.0).opacity(1.0).blur(px(0.0))
        })
}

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

fn folder_glyph() -> AnyElement {
    let closed_look = cn([glyph_look(), shown_when_closed_look()]);
    let open_look = cn([glyph_look(), shown_when_open_look()]);
    div()
        .look(Look::new().grid())
        .child(FolderIcon::new().look(closed_look))
        .child(FolderOpenIcon::new().look(open_look))
        .into_any_element()
}

fn apply_query(tree: TreeInstance, query: Signal<String>, value: String) {
    query.set(value.clone());
    tree.set_search(value.clone());
    let has_value = !value.is_empty();
    if has_value {
        tree.expand_all();
        return;
    }
    tree.set_expanded_items(expanded_items());
}

struct TeamRow {
    key: Key,
    item: TreeItemInstance,
    query: String,
    visible_ids: Vec<String>,
}

component!(TeamRow);

impl TeamRow {
    #[track_caller]
    pub fn new(item: TreeItemInstance, visible_ids: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            item,
            query: String::new(),
            visible_ids,
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }
}

impl RenderOnce for TeamRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            item,
            query,
            visible_ids,
            ..
        } = self;

        let team_id = item.id();
        let is_folder = item.is_folder();
        let name = item.name();
        let visible = visible_state_of(&team_id, &query, &visible_ids);

        TreeItem::new()
            .look(Look::new().when_data("visible=false", |look| look.hidden()))
            .item(item)
            .data(format!("visible={visible}"), true)
            .child(
                TreeItemLabel::new().child(
                    div()
                        .look(Look::new().flex().items_center().gap_2())
                        .when(is_folder, |parent| parent.child(folder_glyph()))
                        .child(name),
                ),
            )
    }
}

pub struct Tree08 {
    key: Key,
}

component!(Tree08);
ndekoui_gpui::default_new!(Tree08);

#[allow(dead_code)]
impl Tree08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tree08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let query = use_signal(window, cx, String::new);
        let input_ref = use_signal(window, cx, || None::<FocusHandle>);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let swap_motion = swap_motion_of(should_reduce_motion());
        let tree = use_tree_with(window, cx, tree_config(), tree_features());
        let text = query();
        let has_query = !text.is_empty();
        let visible_ids = visible_ids_for(&text);
        let is_none_visible = visible_ids.is_empty();
        let has_no_match = has_query && is_none_visible;
        let clear_presence = use_presence(window, cx, has_query, swap_motion);
        let change_query = {
            let query = query.clone();
            let tree = tree.clone();
            move |value: String| apply_query(tree, query, value)
        };
        let clear_query = {
            let input_ref = input_ref.clone();
            let tree = tree.clone();
            move |_| {
                apply_query(tree, query, String::new());
                let Some(input) = input_ref() else {
                    return;
                };
                spawn(async move {
                    control::focus(&input);
                });
            }
        };
        let items = tree.items();

        div()
            .look(Look::new().flex().w_full().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().peer("peer").pl_8().pr_8())
                            .value(text.clone())
                            .on_value_change(change_query)
                            .r#type("search")
                            .placeholder("Filter teams")
                            .aria_label("Filter teams")
                            .on_mounted(move |event: FocusHandle| input_ref.set(Some(event))),
                    )
                    .child(
                        div()
                            .look(filter_mark_look())
                            .child(FilterIcon::new().look(Look::new().size_4())),
                    )
                    .when(clear_presence.is_mounted(), |parent| {
                        parent.child(
                            html::button()
                                .look(cn([clear_button_look(), clear_presence.look()]))
                                .aria_label("Clear filter")
                                .on_click(clear_query)
                                .child(CircleXIcon::new().look(Look::new().size_4()))
                                .carried(clear_presence),
                        )
                    }),
            )
            .child(
                AnimatedSize::new()
                    .child(
                        Tree::new()
                            .tree(tree)
                            .aria_label("Project files")
                            .indent(INDENT)
                            .children(items.into_iter().map(|item| {
                                TeamRow::new(item.clone(), visible_ids.clone())
                                    .key(item.id())
                                    .query(text.clone())
                            })),
                    )
                    .when(has_no_match, |parent| {
                        parent.child(
                            div()
                                .look(no_match_look())
                                .child(format!("No teams match “{text}”.")),
                        )
                    }),
            )
    }
}
