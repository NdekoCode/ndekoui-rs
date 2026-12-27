use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FilesIcon, ListChecksIcon, WorkflowIcon};

use super::model::{Desk, PANES, Pane};

const TAB: &str = "focus-visible:ring-ring/25 flex min-w-0 flex-1 cursor-pointer flex-col items-center gap-1 rounded-md py-1.5 text-xs font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-5";

fn tab_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-primary-ink";
    }
    "text-muted-foreground"
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

#[component]
fn PaneTab(pane: Pane, desk: RwSignal<Desk>) -> impl IntoView {
    let is_active = Memo::new(move |_| desk.with(|desk| desk.pane == pane));
    let glyph = match pane {
        Pane::Tasks => view! { <ListChecksIcon /> }.into_any(),
        Pane::Run => view! { <WorkflowIcon /> }.into_any(),
        Pane::Files => view! { <FilesIcon /> }.into_any(),
    };
    view! {
        <button
            type="button"
            aria-current=move || current_of(is_active.get())
            on:click=move |_| desk.update(|desk| desk.pane = pane)
            class=move || cn(&[TAB, tab_look_of(is_active.get())])
        >
            {glyph}
            {pane.label()}
        </button>
    }
}

#[component]
pub fn PaneBar(desk: RwSignal<Desk>) -> impl IntoView {
    let tabs = PANES
        .into_iter()
        .map(|pane| view! { <PaneTab pane=pane desk=desk /> })
        .collect_view();
    view! {
        <nav
            aria-label="Views"
            class="bg-card hairline-t border-border flex shrink-0 gap-1 px-2 pt-1 pb-2 @3xl:hidden"
        >
            {tabs}
        </nav>
    }
}
