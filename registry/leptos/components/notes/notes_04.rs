use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronRightIcon, PlusIcon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::ui::progress::Progress;

use super::parts::library::{CARD, ENTER};

const ROW: &str = "group flex min-h-9 items-center gap-2.5 rounded-md px-2 transition-colors duration-150 hover:bg-foreground/[0.03]";

const TASK_TEXT: &str = "min-w-0 flex-1 bg-transparent py-1.5 text-[13px] outline-none data-done:text-muted-foreground data-done:line-through";

const REMOVE: &str = "text-muted-foreground opacity-0 transition-opacity duration-150 group-hover:opacity-100 focus-visible:opacity-100 pointer-coarse:opacity-100";

const FOLD: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 flex cursor-pointer items-center gap-1.5 rounded-md px-2 py-1 text-xs tabular-nums outline-none transition-colors focus-visible:ring-[3px] [&_svg]:size-3.5 [&_svg]:transition-transform [&_svg]:duration-150 data-panel-open:[&_svg]:rotate-90";

#[derive(Clone, Debug, PartialEq)]
struct Task {
    id: u32,
    text: String,
    is_done: bool,
}

fn first_tasks() -> Vec<Task> {
    let texts = [
        ("Passports and the printed tickets", true),
        ("Charger, the long cable", false),
        ("Rain jacket", false),
        ("Snacks for the train", true),
        ("Leave the spare key with Mira", false),
    ];
    let numbered = texts.into_iter().zip(1..);
    numbered
        .map(|((text, is_done), id)| Task {
            id,
            text: text.to_string(),
            is_done,
        })
        .collect()
}

fn next_id_of(tasks: &[Task]) -> u32 {
    let highest = tasks.iter().map(|task| task.id).max();
    highest.unwrap_or(0) + 1
}

fn with_state(tasks: &[Task], is_done: bool) -> Vec<Task> {
    let kept = tasks.iter().filter(|task| task.is_done == is_done);
    kept.cloned().collect()
}

fn add_task(tasks: &mut Vec<Task>, text: &str) {
    let id = next_id_of(tasks);
    tasks.push(Task {
        id,
        text: text.trim().to_string(),
        is_done: false,
    });
}

fn toggle_task(tasks: &mut [Task], id: u32) {
    let found = tasks.iter_mut().find(|task| task.id == id);
    if let Some(task) = found {
        task.is_done = !task.is_done;
    }
}

fn rename_task(tasks: &mut [Task], id: u32, text: String) {
    let found = tasks.iter_mut().find(|task| task.id == id);
    if let Some(task) = found {
        task.text = text;
    }
}

#[component]
fn TaskRow(id: u32, tasks: RwSignal<Vec<Task>>) -> impl IntoView {
    let task =
        Memo::new(move |_| tasks.with(|tasks| tasks.iter().find(|task| task.id == id).cloned()));
    let text = Signal::derive(move || task.get().map(|task| task.text).unwrap_or_default());
    let is_done = Signal::derive(move || task.get().is_some_and(|task| task.is_done));
    let rename = move |event: ev::Event| {
        let text = event_target_value(&event);
        tasks.update(|tasks| rename_task(tasks, id, text));
    };
    let remove = move |_: ev::MouseEvent| {
        tasks.update(|tasks| tasks.retain(|task| task.id != id));
    };
    view! {
        <li class=cn(&[ROW, ENTER])>
            <Checkbox
                checked=is_done
                attr:aria-label=move || format!("Done: {}", text.get())
                on_checked_change=move |_: bool| tasks.update(|tasks| toggle_task(tasks, id))
            />
            <input
                class=TASK_TEXT
                data-done=move || is_done.get().then_some("true")
                aria-label="Item text"
                prop:value=text
                on:input=rename
            />
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class=REMOVE
                attr:aria-label=move || format!("Remove {}", text.get())
                on_click=remove
            >
                <XIcon />
            </Button>
        </li>
    }
}

fn ids_of(tasks: Vec<Task>) -> Vec<u32> {
    tasks.into_iter().map(|task| task.id).collect()
}

#[component]
pub fn Notes04() -> impl IntoView {
    let tasks = RwSignal::new(first_tasks());
    let draft = RwSignal::new(String::new());
    let open_ids = Memo::new(move |_| tasks.with(|tasks| ids_of(with_state(tasks, false))));
    let done_ids = Memo::new(move |_| tasks.with(|tasks| ids_of(with_state(tasks, true))));
    let total = Signal::derive(move || tasks.with(Vec::len));
    let done = Signal::derive(move || done_ids.with(Vec::len));
    let has_done = move || done.get() > 0;
    let is_finished = move || has_done() && open_ids.with(Vec::is_empty);
    let cannot_add = Signal::derive(move || draft.with(|text| text.trim().is_empty()));
    let done_share = Signal::derive(move || done.get() as f64);
    let most = Signal::derive(move || total.get().max(1) as f64);
    let add = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let text = draft.get_untracked();
        draft.set(String::new());
        if text.trim().is_empty() {
            return;
        }
        tasks.update(|tasks| add_task(tasks, &text));
    };
    let clear_done = move |_: ev::MouseEvent| {
        tasks.update(|tasks| tasks.retain(|task| !task.is_done));
    };
    view! {
        <section
            aria-label="Checklist note"
            class=cn(&[CARD, "flex w-full max-w-sm flex-col gap-3 p-3"])
        >
            <header class="flex flex-col gap-2.5 px-2 pt-2">
                <div class="flex items-baseline justify-between gap-3">
                    <h3 class="truncate text-sm font-medium">"Weekend in the hills"</h3>
                    <span class="text-muted-foreground text-xs tabular-nums">
                        {move || done.get()} " of " {move || total.get()}
                    </span>
                </div>
                <Progress value=done_share max=most attr:aria-label="Items done" />
            </header>
            <ul class="flex flex-col">
                <For each=move || open_ids.get() key=|id| *id let:id>
                    <TaskRow id=id tasks=tasks />
                </For>
            </ul>
            <Show when=move || total.get() == 0>
                <p class="text-muted-foreground px-2 text-[13px]">
                    "Nothing on the list yet. Add the first item below."
                </p>
            </Show>
            <Show when=is_finished>
                <p role="status" class=cn(&[ENTER, "text-success-foreground px-2 text-[13px]"])>
                    "Everything is packed."
                </p>
            </Show>
            <form on:submit=add class="flex items-center gap-2.5 px-2">
                <PlusIcon class="text-muted-foreground size-4 shrink-0" />
                <input
                    class="min-w-0 flex-1 bg-transparent py-1.5 text-[13px] outline-none placeholder:text-muted-foreground"
                    aria-label="New item"
                    placeholder="Add an item"
                    prop:value=draft
                    on:input=move |event| draft.set(event_target_value(&event))
                />
                <Button
                    r#type="submit"
                    variant=ButtonVariant::Secondary
                    size=ButtonSize::Sm
                    disabled=cannot_add
                >
                    "Add"
                </Button>
            </form>
            <Show when=has_done>
                <Collapsible default_open=true>
                    <div class="flex items-center justify-between">
                        <CollapsibleTrigger class=FOLD>
                            <ChevronRightIcon />
                            "Done, "
                            {move || done.get()}
                        </CollapsibleTrigger>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            class="text-muted-foreground"
                            on_click=clear_done
                        >
                            "Clear done"
                        </Button>
                    </div>
                    <CollapsibleContent>
                        <ul class="flex flex-col">
                            <For each=move || done_ids.get() key=|id| *id let:id>
                                <TaskRow id=id tasks=tasks />
                            </For>
                        </ul>
                    </CollapsibleContent>
                </Collapsible>
            </Show>
        </section>
    }
}
