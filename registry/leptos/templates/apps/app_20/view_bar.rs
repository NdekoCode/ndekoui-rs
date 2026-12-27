use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChartBarIcon, SunIcon, TargetIcon};

use super::model::{Journal, VIEWS, View};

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
fn ViewTab(place: View, journal: RwSignal<Journal>) -> impl IntoView {
    let is_active = Memo::new(move |_| journal.with(|journal| journal.view == place));
    let glyph = match place {
        View::Today => view! { <SunIcon /> }.into_any(),
        View::Trends => view! { <ChartBarIcon /> }.into_any(),
        View::Goals => view! { <TargetIcon /> }.into_any(),
    };
    view! {
        <button
            type="button"
            aria-current=move || current_of(is_active.get())
            on:click=move |_| journal.update(|journal| journal.view = place)
            class=move || cn(&[TAB, tab_look_of(is_active.get())])
        >
            {glyph}
            {place.label()}
        </button>
    }
}

#[component]
pub fn ViewBar(journal: RwSignal<Journal>) -> impl IntoView {
    let tabs = VIEWS
        .into_iter()
        .map(|place| view! { <ViewTab place=place journal=journal /> })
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
