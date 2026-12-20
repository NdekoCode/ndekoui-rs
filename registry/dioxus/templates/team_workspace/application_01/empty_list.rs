use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleCheckIcon, PlusIcon, SearchIcon, XIcon};

use crate::components::ui::button::{Button, ButtonVariant};

use super::task_model::{Filters, Scope, active_filter_count_of, count_label, scope_of};

/// The icon, title, line and action every empty state shares.
#[component]
fn EmptyFrame(
    icon: Element,
    title: &'static str,
    #[props(into)] line: String,
    children: Element,
) -> Element {
    rsx! {
        div { class: "flex flex-col items-center px-6 py-16 text-center",
            span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                {icon}
            }
            p { class: "mt-4 text-sm font-medium", "{title}" }
            p { class: "text-muted-foreground mt-1 max-w-sm text-[13px] text-balance",
                "{line}"
            }
            div { class: "mt-4", {children} }
        }
    }
}

fn criteria_of(query: &str, filters: &Filters) -> String {
    let trimmed = query.trim();
    let filter_count = active_filter_count_of(filters);
    let filter_phrase = count_label(filter_count, "filter", "filters");
    let has_filters = filter_count > 0;
    if trimmed.is_empty() {
        return filter_phrase;
    }
    if !has_filters {
        return format!("“{trimmed}”");
    }
    format!("“{trimmed}” with {filter_phrase}")
}

fn reach_of(scope: Scope, scope_total: usize) -> String {
    let option = scope_of(scope);
    if scope_total == 0 {
        return format!("and there are no {} yet", option.plural);
    }
    if scope_total == 1 {
        return format!("clear them to see the one {}", option.singular);
    }
    format!("clear them to see all {scope_total} {}", option.plural)
}

fn filtered_line_of(scope: Scope, query: &str, filters: &Filters, scope_total: usize) -> String {
    let option = scope_of(scope);
    let criteria = criteria_of(query, filters);
    let reach = reach_of(scope, scope_total);
    format!("No {} matches {criteria}, {reach}", option.singular)
}

/// Shown when the search or the filters leave no task in the scope.
#[component]
pub fn FilteredEmpty(
    scope: Scope,
    query: String,
    filters: Filters,
    scope_total: usize,
    on_clear: EventHandler<()>,
) -> Element {
    let line = filtered_line_of(scope, &query, &filters, scope_total);
    rsx! {
        EmptyFrame {
            icon: rsx! {
                SearchIcon {}
            },
            title: "No tasks match",
            line,
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| on_clear.call(()),
                XIcon {}
                "Clear filters"
            }
        }
    }
}

/// Shown when the scope itself holds no task.
#[component]
pub fn ScopeEmpty(
    scope: Scope,
    on_new_task: EventHandler<()>,
    on_show_active: EventHandler<()>,
) -> Element {
    if scope == Scope::Done {
        return rsx! {
            EmptyFrame {
                icon: rsx! {
                    CircleCheckIcon {}
                },
                title: "No finished tasks",
                line: "Tasks moved to Done appear here",
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_show_active.call(()),
                    "Show active tasks"
                }
            }
        };
    }
    rsx! {
        EmptyFrame {
            icon: rsx! {
                CircleCheckIcon {}
            },
            title: "No active tasks",
            line: "All tasks are done, add one to plan what comes next",
            Button { onclick: move |_| on_new_task.call(()),
                PlusIcon {}
                "New task"
            }
        }
    }
}
