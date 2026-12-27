use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FileSpreadsheetIcon, FileTextIcon};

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
fn FileRow(output: Output, shown: Memo<Option<Output>>, desk: RwSignal<Desk>) -> impl IntoView {
    let is_open = Memo::new(move |_| shown.get() == Some(output));
    let is_table = output.name.ends_with(".csv");
    let glyph = if is_table {
        view! { <FileSpreadsheetIcon /> }.into_any()
    } else {
        view! { <FileTextIcon /> }.into_any()
    };
    view! {
        <li>
            <button
                type="button"
                aria-pressed=move || is_open.get().to_string()
                on:click=move |_| desk.update(|desk| desk.open_file = Some(output.name))
                class=move || cn(&[ROW, row_look_of(is_open.get())])
            >
                {glyph}
                <span class="truncate">{output.name}</span>
            </button>
        </li>
    }
}

#[component]
fn Preview(output: Output) -> impl IntoView {
    let lines = output
        .lines
        .iter()
        .map(|line| view! { <p class="text-[13px] wrap-anywhere">{*line}</p> })
        .collect_view();
    view! {
        <section
            aria-label=output.name
            class="bg-foreground/[0.03] flex min-h-0 flex-col gap-2 overflow-y-auto rounded-lg p-3"
        >
            <div class="flex items-center gap-2">
                <h3 class="min-w-0 flex-1 truncate text-xs font-medium">{output.name}</h3>
                <CopyButton text=output.lines.join("\n") label="Copy this file" />
            </div>
            {lines}
        </section>
    }
}

#[component]
pub fn Files(desk: RwSignal<Desk>) -> impl IntoView {
    let outputs = Memo::new(move |_| desk.with(|desk| desk.current().outputs()));
    let shown = Memo::new(move |_| desk.with(Desk::shown_file));
    let is_empty = move || outputs.with(Vec::is_empty);
    let preview = move || {
        let shown = shown.get();
        shown.map(|output| view! { <Preview output=output /> })
    };
    view! {
        <div class="flex h-full min-h-0 flex-col gap-3 p-3">
            <h2 class="px-2 pt-1 text-sm font-medium">"Files from this run"</h2>
            <Show when=is_empty>
                <EmptyState
                    title="No file yet"
                    description="Files appear here as steps finish."
                />
            </Show>
            <ul aria-label="Files" class="flex flex-col gap-px">
                <For each=move || outputs.get() key=|output| output.name let:output>
                    <FileRow output=output shown=shown desk=desk />
                </For>
            </ul>
            {preview}
        </div>
    }
}
