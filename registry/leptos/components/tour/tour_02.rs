use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, ChevronDownIcon, ListChecksIcon, UndoIcon, XIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

struct Task {
    title: &'static str,
    text: &'static str,
    action: &'static str,
    minutes: usize,
}

const TASKS: [Task; 5] = [
    Task {
        title: "Name your shop",
        text: "It appears on the receipts and on the van.",
        action: "Name the shop",
        minutes: 1,
    },
    Task {
        title: "Add your first loaf",
        text: "A photo, a price and the days you bake it.",
        action: "Add a loaf",
        minutes: 3,
    },
    Task {
        title: "Set the opening hours",
        text: "Customers can only order for the days you are open.",
        action: "Set the hours",
        minutes: 2,
    },
    Task {
        title: "Invite a baker",
        text: "They see the list for the night, and nothing about money.",
        action: "Send an invitation",
        minutes: 1,
    },
    Task {
        title: "Take a test order",
        text: "Buy one loaf from yourself. It costs nothing and is never baked.",
        action: "Order a loaf",
        minutes: 2,
    },
];

const RING_LENGTH: f64 = 100.53;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-md flex-col overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const HEAD: &str = "focus-visible:inset-ring-ring/40 flex min-h-11 w-full cursor-pointer items-center gap-3 px-4 text-left text-[13px] outline-none focus-visible:inset-ring-2";

const MARK: &str = "hairline-ring ring-foreground/25 data-done:bg-success/15 data-done:text-success-foreground data-done:ring-transparent flex size-5 shrink-0 items-center justify-center rounded-full transition-colors duration-200";

#[derive(Clone, Debug, PartialEq)]
struct Checklist {
    done: Vec<usize>,
    open: Option<usize>,
    is_hidden: bool,
}

impl Checklist {
    fn new() -> Self {
        Self {
            done: vec![0],
            open: Some(1),
            is_hidden: false,
        }
    }

    fn is_done(&self, index: usize) -> bool {
        self.done.contains(&index)
    }

    fn toggle_open(&mut self, index: usize) {
        if self.open == Some(index) {
            self.open = None;
            return;
        }
        self.open = Some(index);
    }

    fn finish(&mut self, index: usize) {
        if !self.is_done(index) {
            self.done.push(index);
        }
        let mut indexes = 0..TASKS.len();
        self.open = indexes.find(|index| !self.is_done(*index));
    }

    fn undo(&mut self, index: usize) {
        self.done.retain(|kept| *kept != index);
    }

    fn is_complete(&self) -> bool {
        self.done.len() == TASKS.len()
    }

    fn minutes_left(&self) -> usize {
        let indexes = 0..TASKS.len();
        let waiting = indexes.filter(|index| !self.is_done(*index));
        waiting.map(|index| TASKS[index].minutes).sum()
    }

    fn message(&self) -> String {
        if self.is_complete() {
            return "Your shop is ready to open".to_string();
        }
        let minutes = count_of(self.minutes_left(), "minute", None);
        format!("About {minutes} left")
    }

    fn ring_style(&self) -> String {
        let share = self.done.len() as f64 / TASKS.len() as f64;
        let hidden = RING_LENGTH * (1.0 - share);
        format!("stroke-dasharray:{RING_LENGTH};stroke-dashoffset:{hidden:.2}")
    }
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn title_class_of(is_done: bool) -> &'static str {
    if is_done {
        return "min-w-0 flex-1 text-muted-foreground";
    }
    "min-w-0 flex-1 font-medium"
}

#[component]
fn TaskRow(index: usize, list: RwSignal<Checklist>) -> impl IntoView {
    view! {
        <li class="hairline-b border-border last:border-b-0">
            <button
                type="button"
                aria-expanded=move || (list.read().open == Some(index)).to_string()
                class=HEAD
                on:click=move |_| list.write().toggle_open(index)
            >
                <span data-done=move || present_if(list.read().is_done(index)) class=MARK>
                    <Show when=move || list.read().is_done(index)>
                        <CheckIcon class="size-3" />
                    </Show>
                </span>
                <span class=move || title_class_of(list.read().is_done(index))>
                    {TASKS[index].title}
                </span>
                <ChevronDownIcon
                    class="text-muted-foreground size-4 transition-transform duration-200 in-aria-expanded:rotate-180 motion-reduce:transition-none"
                />
            </button>
            <Fold open=Signal::derive(move || list.read().open == Some(index))>
                <div class="flex flex-col items-start gap-3 pr-4 pb-4 pl-12">
                    <p class="text-muted-foreground text-[13px] text-pretty">{TASKS[index].text}</p>
                    <Show
                        when=move || list.read().is_done(index)
                        fallback=move || {
                            view! {
                                <Button
                                    size=ButtonSize::Sm
                                    on_click=move |_: ev::MouseEvent| list.write().finish(index)
                                >
                                    {TASKS[index].action}
                                </Button>
                            }
                        }
                    >
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            class="-ml-2"
                            on_click=move |_: ev::MouseEvent| list.write().undo(index)
                        >
                            <UndoIcon />
                            "Mark as not done"
                        </Button>
                    </Show>
                </div>
            </Fold>
        </li>
    }
}

#[component]
pub fn Tour02() -> impl IntoView {
    let list = RwSignal::new(Checklist::new());
    view! {
        <section aria-label="Getting started" class="flex w-full max-w-md flex-col gap-2">
            <Show
                when=move || list.read().is_hidden
                fallback=move || {
                    view! {
                        <div class=CARD>
                            <header class="hairline-b border-border flex items-center gap-3 p-4">
                                <svg
                                    aria-hidden="true"
                                    viewBox="0 0 40 40"
                                    class="size-10 shrink-0 -rotate-90"
                                >
                                    <circle
                                        cx="20"
                                        cy="20"
                                        r="16"
                                        fill="none"
                                        stroke-width="4"
                                        class="stroke-foreground/10"
                                    />
                                    <circle
                                        cx="20"
                                        cy="20"
                                        r="16"
                                        fill="none"
                                        stroke-width="4"
                                        stroke-linecap="round"
                                        class="stroke-primary transition-[stroke-dashoffset] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none"
                                        style=move || list.read().ring_style()
                                    />
                                </svg>
                                <div class="flex min-w-0 flex-1 flex-col">
                                    <h3 class="text-sm font-semibold tabular-nums">
                                        {move || format!("{} of {} done", list.read().done.len(), TASKS.len())}
                                    </h3>
                                    <p
                                        role="status"
                                        class="text-muted-foreground text-xs tabular-nums"
                                    >
                                        {move || list.read().message()}
                                    </p>
                                </div>
                                <Button
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::IconSm
                                    attr:aria-label="Hide the checklist"
                                    on_click=move |_: ev::MouseEvent| list.write().is_hidden = true
                                >
                                    <XIcon />
                                </Button>
                            </header>
                            <ol class="flex flex-col">
                                <For each=move || 0..TASKS.len() key=|index| *index let:index>
                                    <TaskRow index=index list=list />
                                </For>
                            </ol>
                        </div>
                    }
                }
            >
                <Button
                    variant=ButtonVariant::Outline
                    class="mx-auto"
                    on_click=move |_: ev::MouseEvent| list.write().is_hidden = false
                >
                    <ListChecksIcon />
                    "Show the checklist"
                </Button>
            </Show>
        </section>
    }
}
