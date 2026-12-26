use leptos::prelude::*;
use ndekoui_leptos::icons::SearchIcon;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;
use crate::components::ui::sidebar::SidebarTrigger;

use super::data::Record;
use super::model::{Desk, count_text_of};

const ROW: &str = "hover:bg-foreground/[0.025] flex items-center gap-3 rounded-lg px-3 py-2.5 transition-[background-color,opacity,translate] duration-200 starting:translate-y-1 starting:opacity-0 motion-reduce:transition-none";

#[component]
fn RecordRow(record: Record, desk: RwSignal<Desk>) -> impl IntoView {
    let id = record.id;
    let title = record.title;
    let action = record.view.step().map(|step| {
        view! {
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                attr:aria-label=format!("{}: {title}", step.label)
                on_click=move |_| desk.update(|desk| desk.move_on(id))
            >
                {step.label}
            </Button>
        }
    });
    view! {
        <li class=ROW>
            <Avatar seed=record.person class="size-8" />
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px] font-medium">{title}</p>
                <p class="text-muted-foreground truncate text-xs">
                    {record.person} ", " {record.time}
                </p>
            </div>
            {action}
        </li>
    }
}

#[component]
pub fn RecordsPage(desk: RwSignal<Desk>) -> impl IntoView {
    let view = Memo::new(move |_| desk.with(Desk::view));
    let shown = Memo::new(move |_| desk.with(Desk::shown));
    let query = Signal::derive(move || desk.with(|desk| desk.query.clone()));
    let has_query = move || !query.get().is_empty();
    let is_empty = Memo::new(move |_| shown.with(Vec::is_empty));
    let count = move || count_text_of(shown.with(Vec::len));
    let search_label = move || format!("Search in {}", view.get().label());
    let empty = move || {
        view! {
            <EmptyState
                title="Nothing here"
                description="Items you move to this view appear in this list."
            >
                <Show when=has_query>
                    <Button
                        variant=ButtonVariant::Outline
                        on_click=move |_| desk.update(|desk| desk.query.clear())
                    >
                        "Clear the search"
                    </Button>
                </Show>
            </EmptyState>
        }
    };
    view! {
        <header class="flex h-14 shrink-0 items-center gap-2 px-3 sm:px-4">
            <SidebarTrigger label="Toggle the views" />
            <h1 class="min-w-0 truncate text-sm font-semibold">{move || view.get().label()}</h1>
            <p class="text-muted-foreground shrink-0 text-xs tabular-nums">{count}</p>
        </header>
        <main class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-3 pb-6 sm:px-4">
            <div class="relative max-w-sm">
                <SearchIcon class="text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" />
                <Input
                    attr:r#type="search"
                    attr:aria-label=search_label
                    attr:placeholder="Search this view"
                    value=query
                    on_value_change=move |text: String| desk.update(|desk| desk.query = text)
                    class="pl-8"
                />
            </div>
            <Show when=move || !is_empty.get() fallback=empty>
                <ul class="-mx-1 flex flex-col gap-0.5">
                    <For each=move || shown.get() key=|record| record.id let:record>
                        <RecordRow record=record desk=desk />
                    </For>
                </ul>
            </Show>
        </main>
    }
}
