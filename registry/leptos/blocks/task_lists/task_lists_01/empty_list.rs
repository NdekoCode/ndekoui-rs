use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleCheckIcon, PlusIcon, SearchIcon, XIcon};

use crate::components::ui::button::{Button, ButtonVariant};

use super::task_model::{Filters, Scope, active_filter_count_of, count_label, scope_of};

/// The icon, title, line and action every empty state shares.
#[component]
fn EmptyFrame(
    icon: AnyView,
    title: &'static str,
    #[prop(into)] line: Signal<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="flex flex-col items-center px-6 py-16 text-center">
            <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                {icon}
            </span>
            <p class="mt-4 text-sm font-medium">{title}</p>
            <p class="text-muted-foreground mt-1 max-w-sm text-[13px] text-balance">
                {move || line.get()}
            </p>
            <div class="mt-4">{children()}</div>
        </div>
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
    #[prop(into)] scope: Signal<Scope>,
    #[prop(into)] query: Signal<String>,
    #[prop(into)] filters: Signal<Filters>,
    #[prop(into)] scope_total: Signal<usize>,
    on_clear: Callback<()>,
) -> impl IntoView {
    let line = Signal::derive(move || {
        let current_scope = scope.get();
        let current_total = scope_total.get();
        let current_query = query.get();
        filters
            .with(|current| filtered_line_of(current_scope, &current_query, current, current_total))
    });
    let icon = view! { <SearchIcon /> }.into_any();
    view! {
        <EmptyFrame icon=icon title="No tasks match" line=line>
            <Button variant=ButtonVariant::Outline on_click=move |_| on_clear.run(())>
                <XIcon />
                "Clear filters"
            </Button>
        </EmptyFrame>
    }
}

/// Shown when the scope itself holds no task.
#[component]
pub fn ScopeEmpty(
    #[prop(into)] scope: Signal<Scope>,
    on_new_task: Callback<()>,
    on_show_active: Callback<()>,
) -> impl IntoView {
    let is_done_scope = move || scope.get() == Scope::Done;
    let finished = move || {
        let icon = view! { <CircleCheckIcon /> }.into_any();
        view! {
            <EmptyFrame
                icon=icon
                title="No finished tasks"
                line="Tasks moved to Done appear here".to_string()
            >
                <Button variant=ButtonVariant::Outline on_click=move |_| on_show_active.run(())>
                    "Show active tasks"
                </Button>
            </EmptyFrame>
        }
    };
    let active = move || {
        let icon = view! { <CircleCheckIcon /> }.into_any();
        view! {
            <EmptyFrame
                icon=icon
                title="No active tasks"
                line="All tasks are done, add one to plan what comes next".to_string()
            >
                <Button on_click=move |_| on_new_task.run(())>
                    <PlusIcon />
                    "New task"
                </Button>
            </EmptyFrame>
        }
    };
    view! {
        <Show when=is_done_scope fallback=active>
            {finished()}
        </Show>
    }
}
