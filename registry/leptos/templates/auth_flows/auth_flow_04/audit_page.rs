use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::HistoryIcon;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;

use super::choice_select::ChoiceSelect;
use super::console::Console;
use super::data::{ALL_AREAS, AREA_FILTERS, LogLine, log_count_of, shown_log};
use super::panel::{PanelRow, RowPanel, SearchBox};
use super::parts::focus_title;

fn log_row(line: LogLine) -> impl IntoView {
    let who = line.who;
    let byline = format!("{who}, {}", line.when);
    view! {
        <PanelRow
            lead=move || view! { <Avatar seed=who.clone() class="size-9" /> }
            title=line.text
            line=byline
        >
            <Badge variant=BadgeVariant::Secondary>{line.area}</Badge>
        </PanelRow>
    }
}

#[component]
pub fn AuditPage(console: Console) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let area = RwSignal::new(ALL_AREAS.to_string());
    let shown = Memo::new(move |_| {
        let log = console.log.get();
        shown_log(&log, &text.get(), &area.get())
    });
    let is_empty = Memo::new(move |_| shown.with(Vec::is_empty));
    let count_line = move || log_count_of(shown.with(Vec::len));
    let clear = move |_: ev::MouseEvent| {
        text.set(String::new());
        area.set(ALL_AREAS.to_string());
        focus_title();
    };
    let list = move || {
        if is_empty.get() {
            return view! {
                <EmptyState
                    title="No event matches"
                    description="Try another word or area."
                    icon=move || view! { <HistoryIcon /> }
                >
                    <Button variant=ButtonVariant::Outline on_click=clear>
                        "Clear the filters"
                    </Button>
                </EmptyState>
            }
            .into_any();
        }
        view! {
            <RowPanel label="Events">
                <For each=move || shown.get() key=|line| line.id children=log_row />
            </RowPanel>
        }
        .into_any()
    };
    view! {
        <div class="flex flex-wrap gap-2">
            <SearchBox label="Search events" value=text />
            <div class="w-40 shrink-0">
                <ChoiceSelect
                    label="Filter by area"
                    options=&AREA_FILTERS
                    value=area
                    on_change=move |next: String| area.set(next)
                />
            </div>
        </div>
        <p aria-live="polite" class="text-muted-foreground text-xs tabular-nums">
            {count_line}
        </p>
        {list}
    }
}
