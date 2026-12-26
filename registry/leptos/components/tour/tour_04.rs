use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CalculatorIcon, CheckIcon, GiftIcon, MapPinIcon, TruckIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dialog::{Dialog, DialogContent, DialogDescription, DialogTitle};

struct News {
    title: &'static str,
    text: &'static str,
    date: &'static str,
    action: &'static str,
}

const NEWS: [News; 4] = [
    News {
        title: "The van on a map",
        text: "Customers follow their delivery from the shop to the door, and stop calling at eight.",
        date: "12 Mar",
        action: "Turn on the map",
    },
    News {
        title: "Weekly plans",
        text: "An order that repeats by itself, with a pause for holidays.",
        date: "28 Feb",
        action: "Create a plan",
    },
    News {
        title: "Night list on paper",
        text: "Print the list for the bakers in large letters, sorted by oven.",
        date: "9 Feb",
        action: "Print tonight's list",
    },
    News {
        title: "Two tills",
        text: "Open a second till on a busy Saturday. Both write in the same book.",
        date: "20 Jan",
        action: "Add a till",
    },
];

const ITEM: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/40 aria-[current=true]:bg-foreground/[0.06] flex w-full cursor-pointer items-center gap-2 rounded-lg px-3 py-2 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px] max-sm:w-auto max-sm:shrink-0";

const PICTURE: &str = "bg-foreground/[0.03] hairline-ring ring-border relative flex h-44 items-center justify-center overflow-hidden rounded-lg transition-opacity duration-200 starting:opacity-0";

#[derive(Clone, Debug, PartialEq)]
struct Board {
    current: usize,
    seen: Vec<usize>,
    tried: Vec<usize>,
}

impl Board {
    fn new() -> Self {
        Self {
            current: 0,
            seen: vec![3],
            tried: Vec::new(),
        }
    }

    fn show(&mut self, index: usize) {
        self.current = index;
        if !self.seen.contains(&index) {
            self.seen.push(index);
        }
    }

    fn unread(&self) -> usize {
        NEWS.len() - self.seen.len()
    }

    fn read_all(&mut self) {
        self.seen = (0..NEWS.len()).collect();
    }

    fn trigger_label(&self) -> String {
        match self.unread() {
            0 => "What is new".to_string(),
            count => format!("What is new, {count} unread"),
        }
    }
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("true")
}

fn map_picture() -> AnyView {
    view! {
        <div aria-hidden="true" class="contents">
            <span
                class="border-foreground/20 absolute top-1/2 right-10 left-10 border-t-2 border-dashed"
            ></span>
            <span
                class="bg-foreground/20 absolute top-1/2 left-9 size-3 -translate-y-1/2 rounded-full"
            ></span>
            <span
                class="bg-primary/15 text-primary-ink absolute top-1/2 left-1/2 flex size-12 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-full"
            >
                <TruckIcon class="size-6" />
            </span>
            <span class="text-foreground/60 absolute top-1/2 right-7 -translate-y-1/2">
                <MapPinIcon class="bg-card size-6" />
            </span>
        </div>
    }.into_any()
}

fn plan_picture() -> AnyView {
    view! {
        <div aria-hidden="true" class="grid grid-cols-7 gap-1.5">
            <For each=move || 0..21_usize key=|day| *day let:day>
                <span class=cn(&["size-5 rounded-md", day_class_of(day)])></span>
            </For>
        </div>
    }
    .into_any()
}

fn day_class_of(day: usize) -> &'static str {
    match day % 7 {
        1 | 4 => "bg-primary/70",
        _ => "bg-foreground/[0.07]",
    }
}

fn list_picture() -> AnyView {
    view! {
        <div
            aria-hidden="true"
            class="surface-raised mt-10 flex w-44 flex-col gap-3 rounded-t-lg p-4 pb-10"
        >
            <span class="bg-foreground/60 h-2.5 w-20 rounded-full"></span>
            <span class="bg-foreground/15 h-2 w-full rounded-full"></span>
            <span class="bg-foreground/15 h-2 w-28 rounded-full"></span>
            <span class="bg-foreground/60 mt-1 h-2.5 w-24 rounded-full"></span>
            <span class="bg-foreground/15 h-2 w-full rounded-full"></span>
        </div>
    }
    .into_any()
}

fn till_picture() -> AnyView {
    view! {
        <div aria-hidden="true" class="flex items-end gap-4">
            <span
                class="surface-raised text-primary-ink flex h-24 w-20 items-center justify-center rounded-lg"
            >
                <CalculatorIcon class="size-8" />
            </span>
            <span
                class="surface-raised text-muted-foreground flex h-20 w-16 items-center justify-center rounded-lg"
            >
                <CalculatorIcon class="size-6" />
            </span>
        </div>
    }.into_any()
}

fn picture_of(index: usize) -> AnyView {
    match index {
        0 => map_picture(),
        1 => plan_picture(),
        2 => list_picture(),
        _ => till_picture(),
    }
}

#[component]
fn NewsPage(index: usize, board: RwSignal<Board>) -> impl IntoView {
    view! {
        <article class="flex min-w-0 flex-1 flex-col gap-4 p-4">
            <div class=PICTURE>{picture_of(index)}</div>
            <div class="flex flex-col gap-1">
                <p class="text-muted-foreground text-xs">{NEWS[index].date}</p>
                <h3 class="text-lg font-semibold text-balance">{NEWS[index].title}</h3>
                <p class="text-muted-foreground min-h-10 text-[13px] text-pretty">
                    {NEWS[index].text}
                </p>
            </div>
            <div class="mt-auto flex h-9 items-center">
                <Show
                    when=move || board.read().tried.contains(&index)
                    fallback=move || {
                        view! {
                            <Button
                                on_click=move |_: ev::MouseEvent| board.write().tried.push(index)
                            >
                                {NEWS[index].action}
                            </Button>
                        }
                    }
                >
                    <p
                        role="status"
                        class="text-success-foreground flex items-center gap-1.5 text-[13px]"
                    >
                        <CheckIcon class="size-4" />
                        "It is waiting in the menu"
                    </p>
                </Show>
            </div>
        </article>
    }
}

#[component]
pub fn Tour04() -> impl IntoView {
    let board = RwSignal::new(Board::new());
    let is_open = RwSignal::new(false);
    let open_first = move |_: ev::MouseEvent| {
        let current = board.read_untracked().current;
        board.write().show(current);
        is_open.set(true);
    };
    view! {
        <div class="flex flex-col items-center gap-2">
            <Button
                variant=ButtonVariant::Outline
                attr:aria-label=move || board.read().trigger_label()
                attr:aria-haspopup="dialog"
                on_click=open_first
            >
                <GiftIcon />
                "What is new"
                <Show when={ move || board.read().unread() > 0 }>
                    <span
                        class="bg-primary text-primary-foreground flex h-5 min-w-5 items-center justify-center rounded-full px-1 text-xs font-semibold tabular-nums"
                    >
                        {move || board.read().unread().to_string()}
                    </span>
                </Show>
            </Button>
            <Dialog
                open=Signal::derive(move || *is_open.read())
                on_open_change=move |next: bool| is_open.set(next)
            >
                <DialogContent class="max-w-2xl p-0" content_class="gap-0">
                    <div class="hairline-b border-border flex h-12 items-center gap-2 pr-12 pl-4">
                        <DialogTitle class="text-sm font-semibold">"What is new"</DialogTitle>
                        <DialogDescription class="sr-only">
                            "Four changes since January"
                        </DialogDescription>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            class="ml-auto"
                            disabled=Signal::derive(move || board.read().unread() == 0)
                            on_click=move |_: ev::MouseEvent| board.write().read_all()
                        >
                            "Mark all as read"
                        </Button>
                    </div>
                    <div class="flex flex-col sm:min-h-96 sm:flex-row">
                        <nav
                            aria-label="Changes"
                            class="hairline-b border-border flex gap-1 overflow-x-auto p-2 sm:hairline-r sm:w-52 sm:shrink-0 sm:flex-col sm:border-b-0"
                        >
                            <For each=move || 0..NEWS.len() key=|index| *index let:index>
                                <button
                                    type="button"
                                    aria-current=move || current_of(board.read().current == index)
                                    class=ITEM
                                    on:click=move |_| board.write().show(index)
                                >
                                    <span class="flex min-w-0 flex-1 flex-col">
                                        <span class="truncate text-[13px] font-medium">
                                            {NEWS[index].title}
                                        </span>
                                        <span class="text-muted-foreground text-xs">
                                            {NEWS[index].date}
                                        </span>
                                    </span>
                                    <Show when=move || !board.read().seen.contains(&index)>
                                        <span class="bg-primary size-2 shrink-0 rounded-full">
                                            <span class="sr-only">"Unread"</span>
                                        </span>
                                    </Show>
                                </button>
                            </For>
                        </nav>
                        <For each=move || [board.read().current] key=|index| *index let:index>
                            <NewsPage index=index board=board />
                        </For>
                    </div>
                </DialogContent>
            </Dialog>
        </div>
    }
}
