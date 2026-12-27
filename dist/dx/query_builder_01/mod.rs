use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{FolderPlusIcon, PlusIcon, Trash2Icon};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::segments::{Segment, Segments};

use self::parts::controls::{CARD, RuleRow};
use self::parts::fields::{CUSTOMERS, Field, Rule};
use self::parts::query::{Query, ROOT};

const GROUP: &str = "flex flex-col gap-2";

const NESTED: &str =
    "bg-foreground/[0.025] hairline-ring ring-border min-w-0 flex-1 rounded-lg p-2.5";

const JOINER: &str =
    "text-muted-foreground flex h-12 w-11 shrink-0 max-sm:h-8 items-center text-xs";

fn first_query() -> Query {
    let mut query = Query::new();
    query.add_rule(ROOT, Rule::with(Field::Orders, "is over", "20"));
    let group = query.add_group(ROOT, true);
    query.add_rule(group, Rule::with(Field::Town, "is", "Harbor Row"));
    query.add_rule(group, Rule::with(Field::Plan, "is", "Weekly"));
    query
}

fn join_segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "All of these"),
        Segment::new("any", "Any of these"),
    ]
}

fn join_value_of(takes_any: bool) -> String {
    if takes_any {
        return "any".to_string();
    }
    "all".to_string()
}

fn result_text_of(count: usize) -> String {
    let total = CUSTOMERS.len();
    format!("{count} of {total} customers")
}

#[component]
fn GroupHead(id: usize, mut query: Signal<Query>) -> Element {
    let set_join = move |next: String| query.write().set_takes_any(id, next == "any");
    rsx! {
        div { class: "flex items-center justify-between gap-2",
            Segments {
                label: "How the rules join",
                value: join_value_of(query.read().takes_any(id)),
                segments: join_segments(),
                on_value_change: set_join,
            }
            if id != ROOT {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: "Remove this group",
                    onclick: move |_| query.write().remove(id),
                    Trash2Icon {}
                }
            }
        }
    }
}

#[component]
fn GroupFoot(id: usize, mut query: Signal<Query>) -> Element {
    let add_group = move |_: MouseEvent| {
        let mut query = query.write();
        let group = query.add_group(id, true);
        query.add_rule(group, Rule::new(Field::Town));
    };
    rsx! {
        div { class: "flex flex-wrap items-center gap-1",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| query.write().add_rule(id, Rule::new(Field::Town)),
                PlusIcon {}
                "Rule"
            }
            if query.read().can_nest(id) {
                Button { variant: ButtonVariant::Ghost, size: ButtonSize::Sm, onclick: add_group,
                    FolderPlusIcon {}
                    "Group"
                }
            }
        }
    }
}

#[component]
fn InnerGroup(id: usize, query: Signal<Query>) -> Element {
    rsx! {
        div { class: "flex items-start gap-2 max-sm:flex-col max-sm:items-stretch max-sm:gap-0 transition-opacity duration-200 starting:opacity-0",
            span { class: JOINER, {query.read().joiner_of(id)} }
            div { role: "group", aria_label: "Group of rules", class: cn(&[GROUP, NESTED]),
                GroupHead { id, query }
                for child in query.read().children_of(id) {
                    div { key: "{child}",
                        if query.read().is_group(child) {
                            LeafGroup { id: child, query }
                        } else {
                            RuleRow { id: child, query }
                        }
                    }
                }
                GroupFoot { id, query }
            }
        }
    }
}

#[component]
fn LeafGroup(id: usize, query: Signal<Query>) -> Element {
    rsx! {
        div { class: "flex items-start gap-2 max-sm:flex-col max-sm:items-stretch max-sm:gap-0 transition-opacity duration-200 starting:opacity-0",
            span { class: JOINER, {query.read().joiner_of(id)} }
            div { role: "group", aria_label: "Inner group of rules", class: cn(&[GROUP, NESTED]),
                GroupHead { id, query }
                for child in query.read().children_of(id) {
                    RuleRow { key: "{child}", id: child, query }
                }
                GroupFoot { id, query }
            }
        }
    }
}

#[component]
pub fn QueryBuilder01() -> Element {
    let mut query = use_signal(first_query);
    rsx! {
        section { aria_label: "Find customers", class: cn(&[CARD, "max-w-2xl"]),
            div { class: cn(&[GROUP, "p-4"]),
                GroupHead { id: ROOT, query }
                for child in query.read().children_of(ROOT) {
                    div { key: "{child}",
                        if query.read().is_group(child) {
                            InnerGroup { id: child, query }
                        } else {
                            RuleRow { id: child, query }
                        }
                    }
                }
                if query.read().is_empty() {
                    p { class: "text-muted-foreground py-4 text-center text-[13px]",
                        "No rule yet, so every customer matches."
                    }
                }
                GroupFoot { id: ROOT, query }
            }
            footer { class: "hairline-t border-border flex flex-col gap-2 px-4 py-3",
                div { class: "flex items-center justify-between gap-2",
                    p { role: "status", class: "text-[13px] font-medium tabular-nums",
                        {result_text_of(query.read().matching().len())}
                    }
                    div { class: "flex items-center gap-1",
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            disabled: query.read().is_empty(),
                            onclick: move |_| query.write().clear(),
                            "Clear"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| query.set(first_query()),
                            "Start again"
                        }
                    }
                }
                p { class: "text-muted-foreground font-mono text-xs wrap-break-word",
                    {query.read().text()}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
