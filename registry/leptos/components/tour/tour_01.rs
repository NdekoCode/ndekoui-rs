use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    Icon, IconProps, PackageIcon, PlusIcon, SearchIcon, SettingsIcon, ShoppingBagIcon, UsersIcon,
};
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::page_moves::focus_on;

struct Stop {
    title: &'static str,
    text: &'static str,
    place: &'static str,
}

const STOPS: [Stop; 4] = [
    Stop {
        title: "Everything has a place",
        text: "Orders, stock and customers live in this menu. It stays here on every page.",
        place: "sm:top-16 sm:left-44",
    },
    Stop {
        title: "Find anything",
        text: "Type a name, an order number or a town. Results come from every page at once.",
        place: "sm:top-16 sm:left-44",
    },
    Stop {
        title: "Start an order",
        text: "Two minutes are enough: pick the customer, add the loaves, choose the day.",
        place: "sm:top-28 sm:right-4",
    },
    Stop {
        title: "Follow the day",
        text: "Each line moves on by itself when the oven, the shelf or the van reports back.",
        place: "sm:bottom-4 sm:left-4",
    },
];

const MENU: [(&str, Icon); 4] = [
    ("Orders", ShoppingBagIcon),
    ("Stock", PackageIcon),
    ("Customers", UsersIcon),
    ("Settings", SettingsIcon),
];

const LINES: [(&str, &str); 4] = [
    ("Harbor Row Hotel", "In the oven"),
    ("Pinecrest School", "Packed"),
    ("Saltmarsh Market", "On the road"),
    ("Lock House", "Waiting"),
];

const FRAME: &str = "bg-card hairline-ring ring-border relative h-[34rem] w-full min-w-0 max-w-3xl overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:h-[28rem]";

const VEIL: &str = "bg-foreground/35 dark:bg-background/75 absolute inset-0 z-10 transition-opacity duration-200 starting:opacity-0";

const PART: &str = "data-lit:bg-card data-lit:ring-primary rounded-lg transition-shadow duration-200 data-lit:relative data-lit:z-20 data-lit:ring-2";

const CARD: &str = "surface-raised absolute inset-x-3 bottom-3 z-30 flex flex-col gap-3 rounded-xl p-4 outline-none transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-2 starting:opacity-0 motion-reduce:transition-opacity sm:inset-x-auto sm:w-72";

const FREE_BOTTOM: &str = "sm:bottom-auto";

const STEP_DOT: &str = "bg-foreground/15 data-lit:bg-primary block size-1.5 rounded-full transition-colors duration-200";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Tour {
    stop: Option<usize>,
    was_finished: bool,
}

impl Tour {
    fn go_on(&mut self) {
        let Some(stop) = self.stop else {
            return;
        };
        let next = stop + 1;
        self.was_finished = next == STOPS.len();
        self.stop = Some(next).filter(|next| *next < STOPS.len());
    }

    fn go_back(&mut self) {
        self.stop = self.stop.map(|stop| stop.saturating_sub(1));
    }

    fn start(&mut self) {
        self.stop = Some(0);
        self.was_finished = false;
    }

    fn leave(&mut self) {
        self.stop = None;
    }

    fn message(&self) -> &'static str {
        if self.was_finished {
            return "You have seen it all";
        }
        "A tour of four stops, about a minute"
    }
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn next_text_of(stop: usize) -> &'static str {
    if stop + 1 == STOPS.len() {
        return "Finish";
    }
    "Next"
}

fn bottom_class_of(stop: usize) -> &'static str {
    if stop + 1 == STOPS.len() {
        return "";
    }
    FREE_BOTTOM
}

fn count_text_of(stop: usize) -> String {
    format!("{} of {}", stop + 1, STOPS.len())
}

#[component]
pub fn Tour01() -> impl IntoView {
    let first = Tour {
        stop: Some(0),
        was_finished: false,
    };
    let tour = RwSignal::new(first);
    let id = use_id();
    let base = RwSignal::new(id);
    let card_id = move || {
        let base = base.read_untracked();
        format!("{}-card", *base)
    };
    let start_id = move || {
        let base = base.read_untracked();
        format!("{}-start", *base)
    };
    let settle_focus = move || {
        if tour.read_untracked().stop.is_some() {
            focus_on(&card_id());
            return;
        }
        focus_on(&start_id());
    };
    let go_on = move |_: ev::MouseEvent| {
        tour.write().go_on();
        settle_focus();
    };
    let go_back = move |_: ev::MouseEvent| {
        tour.write().go_back();
        settle_focus();
    };
    let leave = move |_: ev::MouseEvent| {
        tour.write().leave();
        settle_focus();
    };
    let start = move |_: ev::MouseEvent| {
        tour.write().start();
        settle_focus();
    };
    let press_key = move |event: ev::KeyboardEvent| {
        if tour.read_untracked().stop.is_none() {
            return;
        }
        match event.key().as_str() {
            "ArrowRight" => tour.write().go_on(),
            "ArrowLeft" => tour.write().go_back(),
            "Escape" => tour.write().leave(),
            _ => return,
        }
        event.prevent_default();
        settle_focus();
    };
    view! {
        <div class="flex w-full max-w-3xl flex-col gap-3" on:keydown=press_key>
            <div role="group" aria-label="Bakery desk" class=FRAME>
                <div
                    class="grid h-full grid-cols-1 grid-rows-[auto_1fr] sm:grid-rows-1 sm:grid-cols-[10rem_1fr]"
                >
                    <aside class="border-border min-w-0 p-2 pb-0 sm:hairline-r sm:pb-2">
                        <ul
                            data-lit=move || present_if(tour.read().stop == Some(0))
                            class=cn(&[PART, "flex flex-wrap gap-0.5 p-1 sm:flex-col sm:flex-nowrap"])
                        >
                            <For each=move || 0..MENU.len() key=|index| *index let:index>
                                <li
                                    class="text-muted-foreground flex h-8 shrink-0 items-center gap-2 rounded-md px-1.5 text-[13px] sm:px-2 [&_svg]:size-4"
                                >
                                    {(MENU[index].1)(IconProps::builder().build())}
                                    {MENU[index].0}
                                </li>
                            </For>
                        </ul>
                    </aside>
                    <div class="flex min-w-0 flex-col gap-4 p-3">
                        <div class="flex items-center gap-2">
                            <div
                                data-lit=move || present_if(tour.read().stop == Some(1))
                                class=cn(&[PART, "min-w-0 flex-1 p-1"])
                            >
                                <div
                                    class="bg-foreground/[0.04] text-muted-foreground flex h-8 items-center gap-2 rounded-md px-2.5 text-[13px]"
                                >
                                    <SearchIcon class="size-4" />
                                    "Search"
                                </div>
                            </div>
                            <Avatar seed="Ines Varga" class="size-7" />
                        </div>
                        <div class="flex items-center justify-between px-1">
                            <p class="text-base font-semibold">"Today"</p>
                            <div
                                data-lit=move || present_if(tour.read().stop == Some(2))
                                class=cn(&[PART, "p-1"])
                            >
                                <span
                                    class="bg-primary text-primary-foreground flex h-8 items-center gap-1.5 rounded-md px-3 text-[13px] font-medium"
                                >
                                    <PlusIcon class="size-4" />
                                    "New order"
                                </span>
                            </div>
                        </div>
                        <ul
                            data-lit=move || present_if(tour.read().stop == Some(3))
                            class=cn(&[PART, "flex flex-col p-1"])
                        >
                            <For each=move || 0..LINES.len() key=|index| *index let:index>
                                <li
                                    class="hairline-b border-border flex h-10 items-center justify-between gap-2 px-2 text-[13px] last:border-b-0"
                                >
                                    <span class="truncate">{LINES[index].0}</span>
                                    <span class="text-muted-foreground shrink-0 text-xs">
                                        {LINES[index].1}
                                    </span>
                                </li>
                            </For>
                        </ul>
                    </div>
                </div>
                <Show when=move || tour.read().stop.is_some()>
                    <div aria-hidden="true" class=VEIL></div>
                </Show>
                <For each=move || tour.read().stop key=|stop| *stop let:stop>
                    <div
                        id=card_id()
                        tabindex="-1"
                        role="dialog"
                        aria-label=STOPS[stop].title
                        class=cn(&[CARD, bottom_class_of(stop), STOPS[stop].place])
                    >
                        <div class="flex flex-col gap-1">
                            <h3 class="text-sm font-semibold">{STOPS[stop].title}</h3>
                            <p class="text-muted-foreground text-[13px] text-pretty">
                                {STOPS[stop].text}
                            </p>
                        </div>
                        <div class="flex items-center gap-1">
                            <span
                                class="flex items-center gap-1"
                                role="img"
                                aria-label=count_text_of(stop)
                            >
                                <For each=move || 0..STOPS.len() key=|place| *place let:place>
                                    <span data-lit=present_if(place == stop) class=STEP_DOT></span>
                                </For>
                            </span>
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::Sm
                                class="ml-auto"
                                on_click=leave
                            >
                                "Skip"
                            </Button>
                            <Show when={ move || stop > 0 }>
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on_click=go_back
                                >
                                    "Back"
                                </Button>
                            </Show>
                            <Button size=ButtonSize::Sm on_click=go_on>{next_text_of(stop)}</Button>
                        </div>
                    </div>
                </For>
            </div>
            <div class="flex min-h-9 items-center justify-between gap-3">
                <p role="status" class="text-muted-foreground text-[13px]">
                    {move || tour.read().message()}
                </p>
                <Button
                    attr:id=start_id()
                    variant=ButtonVariant::Outline
                    disabled=Signal::derive(move || tour.read().stop.is_some())
                    on_click=start
                >
                    "Take the tour"
                </Button>
            </div>
        </div>
    }
}
