use dioxus::prelude::*;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::lib::words::count_of;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::segments::{Segment, Segments};

use super::data::{ACCOUNTS, CONTACTS, GRAPH_NODES, contact_of, contacts_of, details_of};
use super::graph_engine::use_graph_engine;
use super::graph_layouts::{LAYOUT_OPTIONS, LayoutId};
use super::graph_node::GraphNodeButton;
use super::roving::roving_target_of;

/// Focuses what a selector finds in the section a scope selects. It takes the scope and the
/// selector.
const FOCUS_IN: &str = r#"
const [scope, selector] = await dioxus.recv();
document.querySelector(scope)?.querySelector(selector)?.focus();
"#;

/// The ids lit with `id`: a person and their account, or an account and its people.
fn group_of(id: Option<&'static str>) -> Option<Vec<&'static str>> {
    let id = id?;
    let contact = contact_of(id);
    if let Some(contact) = contact {
        return Some(vec![contact.id, contact.account_id]);
    }
    let members = contacts_of(id);
    let member_ids = members.iter().map(|member| member.id);
    let mut group = vec![id];
    group.extend(member_ids);
    Some(group)
}

fn is_dimmed_in(group: &Option<Vec<&'static str>>, id: &str) -> bool {
    let Some(group) = group else {
        return false;
    };
    !group.contains(&id)
}

fn tab_index_of(id: &str, owner: &str) -> i32 {
    if id == owner {
        return 0;
    }
    -1
}

fn layout_segments() -> Vec<Segment> {
    let segments = LAYOUT_OPTIONS
        .iter()
        .map(|option| Segment::new(option.value.value(), option.label));
    segments.collect()
}

fn layout_of_value(value: &str) -> Option<LayoutId> {
    let option = LAYOUT_OPTIONS
        .iter()
        .find(|candidate| candidate.value.value() == value)?;
    Some(option.value)
}

fn is_node_pressed(pressed: Option<&str>, id: &str) -> bool {
    let press = format!("node-{id}");
    pressed == Some(press.as_str())
}

fn index_of_node(id: &str) -> Option<usize> {
    GRAPH_NODES.iter().position(|node| node.id == id)
}

fn focus_in(scope: &str, selector: &str) {
    let script = document::eval(FOCUS_IN);
    let _ = script.send((scope, selector));
}

/// What the graph says under it: the node read or picked, or how to pick one.
#[component]
fn Caption(#[props(!optional)] shown_id: Option<&'static str>) -> Element {
    let details = shown_id.and_then(details_of);
    rsx! {
        div { class: "flex min-h-11 items-center px-1",
            if let Some(details) = details {
                Swap { swap_key: details.id, class: "min-w-0",
                    span { class: "flex min-w-0 flex-col leading-tight",
                        span { class: "truncate text-[13px] font-medium", "{details.title}" }
                        span { class: "text-muted-foreground truncate text-xs", "{details.meta}" }
                    }
                }
            } else {
                p { class: "text-muted-foreground text-xs",
                    "Select an account or a person to see who they work with"
                }
            }
        }
    }
}

/// The accounts and their people as a graph that changes layout. The arrow keys walk the nodes,
/// a node shows who it works with, and Escape lets go of the one picked.
#[component]
pub fn AccountGraph(
    layout: LayoutId,
    #[props(!optional)] selected_id: Option<&'static str>,
    #[props(!optional)] pressed: Option<&'static str>,
    is_active: bool,
    on_layout_change: EventHandler<LayoutId>,
    on_select: EventHandler<&'static str>,
    on_clear: EventHandler<()>,
) -> Element {
    let title_id = use_id();
    let scope = format!("section[aria-labelledby=\"{title_id}\"]");
    let mut preview_id = use_signal(|| None::<&'static str>);
    let mut focus_id = use_signal(|| None::<&'static str>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_live = is_active && !should_reduce_motion();
    let group = group_of(selected_id);
    let first_id = GRAPH_NODES[0].id;
    let held = focus_id().or(selected_id);
    let owner = held.unwrap_or(first_id);
    let preview = preview_id();
    let shown_id = preview.or(selected_id);
    let engine = use_graph_engine(scope.clone(), layout);
    // Effects run once the page has the render, and never on the server: the engine starts with
    // the first of them.
    use_effect(use_reactive((&is_live,), move |(is_live,)| {
        engine.set_live(is_live);
    }));
    use_effect(use_reactive((&layout,), move |(layout,)| {
        engine.set_layout(layout, true);
    }));
    use_effect(use_reactive(
        (&selected_id, &preview),
        move |(selected_id, preview)| {
            engine.set_highlight(selected_id, preview);
        },
    ));
    let pick_layout = move |value: String| {
        let picked = layout_of_value(&value);
        if let Some(picked) = picked {
            on_layout_change.call(picked);
        }
    };
    // The focused node is the one the keys start from: the plane itself never takes the focus.
    let walk_scope = scope;
    let walk = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        let has_selection = selected_id.is_some();
        let should_clear = is_escape && has_selection;
        if should_clear {
            on_clear.call(());
            return;
        }
        let current_id = *focus_id.peek();
        let Some(current_id) = current_id else {
            return;
        };
        let Some(current) = index_of_node(current_id) else {
            return;
        };
        let key = event.key().to_string();
        let next = roving_target_of(&key, current, GRAPH_NODES.len());
        let Some(next) = next else {
            return;
        };
        if next == current {
            return;
        }
        event.prevent_default();
        let next_id = GRAPH_NODES[next].id;
        let selector = format!("[data-node=\"{next_id}\"]");
        focus_in(&walk_scope, &selector);
    };
    let accounts = count_of(ACCOUNTS.len(), "account", None);
    let contacts = count_of(CONTACTS.len(), "contact", None);
    rsx! {
        section {
            "data-section": "accounts",
            "aria-labelledby": "{title_id}",
            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex scroll-mt-4 flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                div { class: "flex min-w-40 flex-1 flex-col leading-tight",
                    h2 { id: "{title_id}", class: "text-sm font-medium", "Accounts and contacts" }
                    p { class: "text-muted-foreground text-xs", "{accounts} and {contacts}" }
                }
                Segments {
                    value: layout.value(),
                    segments: layout_segments(),
                    on_value_change: pick_layout,
                    label: "Layout of the map",
                    class: "w-full @lg/page:w-auto",
                    item_class: "px-2",
                }
            }
            div { class: "bg-foreground/[0.03] relative h-72 overflow-hidden rounded-lg @lg/page:h-80",
                canvas {
                    "aria-hidden": "true",
                    class: "text-foreground pointer-events-none absolute inset-0 size-full",
                }
                div {
                    role: "group",
                    "aria-label": "Accounts and contacts. The arrow keys move between them",
                    onkeydown: walk,
                    class: "absolute inset-0",
                    for node in GRAPH_NODES.iter() {
                        GraphNodeButton {
                            key: "{node.id}",
                            node: *node,
                            is_selected: Some(node.id) == selected_id,
                            is_dimmed: is_dimmed_in(&group, node.id),
                            is_pressed: is_node_pressed(pressed, node.id),
                            tab_index: tab_index_of(node.id, owner),
                            on_select,
                            on_preview: move |id: Option<&'static str>| preview_id.set(id),
                            on_focus_node: move |id: &'static str| focus_id.set(Some(id)),
                        }
                    }
                }
            }
            Caption { shown_id }
        }
    }
}
