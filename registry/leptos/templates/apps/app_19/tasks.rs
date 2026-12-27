use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::marks::RunMark;
use super::model::{Desk, Run, RunState, waiting_text_of};

const ROW: &str = "focus-visible:ring-ring/25 flex w-full cursor-pointer items-start gap-3 rounded-lg p-2.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset";

const BAR: &str = "bg-primary block h-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

fn row_look_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.03]"
}

#[component]
fn TaskRow(first: Run, desk: RwSignal<Desk>) -> impl IntoView {
    let id = first.id;
    let title = first.title.clone();
    let run = Memo::new(move |_| {
        let found = desk.with(|desk| {
            let mut runs = desk.runs.iter();
            runs.find(|run| run.id == id).cloned()
        });
        found.unwrap_or_else(|| first.clone())
    });
    let state = Signal::derive(move || run.with(|run| run.state));
    let progress = move || run.with(Run::progress_text);
    let is_selected = Memo::new(move |_| desk.with(|desk| desk.selected == id));
    let is_moving = Memo::new(move |_| state.get() == RunState::Running);
    view! {
        <li class="transition-[opacity,translate] duration-200 starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-none">
            <button
                type="button"
                aria-pressed=move || is_selected.get().to_string()
                on:click=move |_| desk.update(|desk| desk.select(id))
                class=move || cn(&[ROW, row_look_of(is_selected.get())])
            >
                <RunMark state=state />
                <span class="min-w-0 flex-1">
                    <span class="line-clamp-2 text-[13px] font-medium">{title}</span>
                    <span class="text-muted-foreground mt-0.5 block truncate text-xs tabular-nums">
                        {move || state.get().label()} ", " {progress}
                    </span>
                    <Show when=move || is_moving.get()>
                        <span
                            aria-hidden="true"
                            class="bg-foreground/10 mt-2 block h-1 overflow-hidden rounded-full"
                        >
                            <span class=BAR style=move || run.with(Run::share_style)></span>
                        </span>
                    </Show>
                </span>
            </button>
        </li>
    }
}

#[component]
pub fn Tasks(desk: RwSignal<Desk>) -> impl IntoView {
    let waiting = Memo::new(move |_| desk.with(Desk::waiting_count));
    let request = Signal::derive(move || desk.with(|desk| desk.request.clone()));
    let is_blank = Signal::derive(move || request.with(|request| request.trim().is_empty()));
    let ask = move |event: ev::SubmitEvent| {
        event.prevent_default();
        desk.update(Desk::ask);
    };
    view! {
        <div class="flex h-full min-h-0 flex-col gap-3 p-3">
            <div class="px-1">
                <h1 class="text-sm font-semibold">"Tasks"</h1>
                <p class="text-muted-foreground text-xs">
                    {move || waiting_text_of(waiting.get())}
                </p>
            </div>
            <form
                on:submit=ask
                on:keydown=move |event: ev::KeyboardEvent| event.stop_propagation()
                class="flex gap-1.5"
            >
                <Input
                    attr:aria-label="Ask for something"
                    attr:placeholder="Ask for something"
                    attr:autocomplete="off"
                    value=request
                    on_value_change=move |text: String| desk.update(|desk| desk.request = text)
                />
                <Button
                    r#type="submit"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Icon
                    disabled=is_blank
                    attr:aria-label="Start this task"
                >
                    <PlusIcon />
                </Button>
            </form>
            <ul
                aria-label="Tasks"
                class="flex min-h-0 flex-1 flex-col gap-px overflow-y-auto"
            >
                <For
                    each=move || desk.with(|desk| desk.runs.clone())
                    key=|run| run.id
                    let:run
                >
                    <TaskRow first=run desk=desk />
                </For>
            </ul>
        </div>
    }
}
