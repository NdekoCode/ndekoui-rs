//! The priorities of ndekoui's Reorder List page, as
//! `app/docs/reorder-list/reorder-list-priorities.tsx` draws them.

use leptos::prelude::*;

use crate::components::core::reorder_list::ReorderList;

#[derive(Clone, Copy, PartialEq)]
struct Priority {
    id: &'static str,
    title: &'static str,
    owner: &'static str,
}

const PRIORITIES: [Priority; 4] = [
    Priority {
        id: "billing",
        title: "Ship the new billing page",
        owner: "Amara Okafor",
    },
    Priority {
        id: "onboarding",
        title: "Shorten onboarding to three steps",
        owner: "Léo Martin",
    },
    Priority {
        id: "search",
        title: "Fix slow search on large workspaces",
        owner: "Sofia Brandt",
    },
    Priority {
        id: "export",
        title: "Add CSV export to reports",
        owner: "Kenji Mori",
    },
];

fn key_of(priority: Priority) -> String {
    priority.id.to_string()
}

fn label_of(priority: Priority) -> String {
    priority.title.to_string()
}

fn render_priority(priority: Priority) -> AnyView {
    view! {
        <span class="flex flex-col">
            <span class="text-foreground truncate text-[13px] font-medium">{priority.title}</span>
            <span class="text-muted-foreground truncate text-xs">{priority.owner}</span>
        </span>
    }
    .into_any()
}

#[component]
pub fn ReorderListPriorities() -> impl IntoView {
    let priorities = RwSignal::new(PRIORITIES.to_vec());
    let set_priorities = Callback::new(move |next: Vec<Priority>| priorities.set(next));
    view! {
        <ReorderList
            aria_label="Priorities this week"
            class="w-full max-w-sm"
            items=priorities
            on_reorder=set_priorities
            get_key=key_of
            get_label=label_of
            render_item=render_priority
        />
    }
}
