use dioxus::prelude::*;
use ndekoui_dioxus::icons::SearchIcon;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;
use crate::components::ui::sidebar::SidebarTrigger;

use super::data::Record;
use super::model::{Desk, count_text_of};

const ROW: &str = "hover:bg-foreground/[0.025] flex items-center gap-3 rounded-lg px-3 py-2.5 transition-[background-color,opacity,translate] duration-200 starting:translate-y-1 starting:opacity-0 motion-reduce:transition-none";

#[component]
fn RecordRow(record: Record, desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let id = record.id;
    rsx! {
        li { class: ROW,
            Avatar { seed: record.person, class: "size-8" }
            div { class: "min-w-0 flex-1",
                p { class: "truncate text-[13px] font-medium", "{record.title}" }
                p { class: "text-muted-foreground truncate text-xs", "{record.person}, {record.time}" }
            }
            if let Some(step) = record.view.step() {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    aria_label: "{step.label}: {record.title}",
                    onclick: move |_| desk.write().move_on(id),
                    "{step.label}"
                }
            }
        }
    }
}

#[component]
pub fn RecordsPage(desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let view = desk.read().view();
    let shown = desk.read().shown();
    let query = desk.read().query.clone();
    let has_query = !query.is_empty();
    let count = count_text_of(shown.len());
    rsx! {
        header { class: "flex h-14 shrink-0 items-center gap-2 px-3 sm:px-4",
            SidebarTrigger { label: "Toggle the views" }
            h1 { class: "min-w-0 truncate text-sm font-semibold", "{view.label()}" }
            p { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{count}" }
        }
        main { class: "flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-3 pb-6 sm:px-4",
            div { class: "relative max-w-sm",
                SearchIcon { class: "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" }
                Input {
                    r#type: "search",
                    aria_label: "Search in {view.label()}",
                    placeholder: "Search this view",
                    value: query,
                    on_value_change: move |text: String| desk.write().query = text,
                    class: "pl-8",
                }
            }
            if shown.is_empty() {
                EmptyState {
                    title: "Nothing here",
                    description: "Items you move to this view appear in this list.",
                    if has_query {
                        Button {
                            variant: ButtonVariant::Outline,
                            onclick: move |_| desk.write().query.clear(),
                            "Clear the search"
                        }
                    }
                }
            } else {
                ul { class: "-mx-1 flex flex-col gap-0.5",
                    for record in shown {
                        RecordRow { key: "{record.id}", record, desk }
                    }
                }
            }
        }
    }
}
