use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{FileSpreadsheetIcon, FileTextIcon};

use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::empty_state::EmptyState;

use super::model::{Desk, Output};

const ROW: &str = "focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2 py-2 text-left text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-4 [&_svg]:shrink-0";

fn row_look_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.03]"
}

#[component]
fn FileRow(output: Output, is_open: bool, desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let is_table = output.name.ends_with(".csv");
    rsx! {
        li {
            button {
                r#type: "button",
                aria_pressed: "{is_open}",
                onclick: move |_| desk.write().open_file = Some(output.name),
                class: cn(&[ROW, row_look_of(is_open)]),
                if is_table {
                    FileSpreadsheetIcon {}
                } else {
                    FileTextIcon {}
                }
                span { class: "truncate", "{output.name}" }
            }
        }
    }
}

#[component]
pub fn Files(desk: Signal<Desk>) -> Element {
    let outputs = desk.read().current().outputs();
    let shown = desk.read().shown_file();
    let is_empty = outputs.is_empty();
    rsx! {
        div { class: "flex h-full min-h-0 flex-col gap-3 p-3",
            h2 { class: "px-2 pt-1 text-sm font-medium", "Files from this run" }
            if is_empty {
                EmptyState { title: "No file yet", description: "Files appear here as steps finish." }
            }
            ul { "aria-label": "Files", class: "flex flex-col gap-px",
                for output in outputs {
                    FileRow {
                        key: "{output.name}",
                        output,
                        is_open: Some(output) == shown,
                        desk,
                    }
                }
            }
            if let Some(output) = shown {
                section { "aria-label": output.name, class: "bg-foreground/[0.03] flex min-h-0 flex-col gap-2 overflow-y-auto rounded-lg p-3",
                    div { class: "flex items-center gap-2",
                        h3 { class: "min-w-0 flex-1 truncate text-xs font-medium", "{output.name}" }
                        CopyButton { text: output.lines.join("\n"), label: "Copy this file" }
                    }
                    for line in output.lines.iter() {
                        p { key: "{line}", class: "text-[13px] wrap-anywhere", "{line}" }
                    }
                }
            }
        }
    }
}
