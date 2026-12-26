use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::command::CommandRoot;
use ndekoui_leptos::icons::{
    ArrowLeftIcon, CalendarIcon, CheckIcon, ChevronRightIcon, CircleDashedIcon, Icon, IconProps,
    PackageIcon, UserRoundIcon,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::command::{CommandEmpty, CommandInput, CommandItem, CommandList};
use crate::components::ui::kbd::Kbd;

use super::parts::looks::{FOOT, HINT, INNER, PALETTE};

const PEOPLE: [&str; 4] = ["Ines Varga", "Milo Brandt", "Suri Okafor", "Tove Lindahl"];

const STAGES: [&str; 4] = ["Waiting", "In the oven", "Packed", "Handed over"];

const DAYS: [&str; 4] = ["Today", "Tomorrow", "Friday", "Next week"];

const CRUMB: &str = "bg-foreground/[0.06] flex h-6 items-center rounded-md px-2 text-xs font-medium transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-x-1 starting:opacity-0 motion-reduce:transition-opacity";

const FACT: &str = "flex items-center justify-between gap-3 text-[13px]";

const VALUE: &str = "font-medium transition-opacity duration-200 starting:opacity-0";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Page {
    Home,
    Baker,
    Stage,
    Day,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Page::Home => "Order 1042",
            Page::Baker => "Give to",
            Page::Stage => "Change the stage",
            Page::Day => "Move to",
        }
    }

    fn prompt(self) -> &'static str {
        match self {
            Page::Home => "What should change?",
            Page::Baker => "Find a baker",
            Page::Stage => "Pick a stage",
            Page::Day => "Pick a day",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Page::Home => PackageIcon,
            Page::Baker => UserRoundIcon,
            Page::Stage => CircleDashedIcon,
            Page::Day => CalendarIcon,
        }
    }

    fn choices(self) -> &'static [&'static str] {
        match self {
            Page::Home => &[],
            Page::Baker => &PEOPLE,
            Page::Stage => &STAGES,
            Page::Day => &DAYS,
        }
    }
}

const PAGES: [Page; 3] = [Page::Baker, Page::Stage, Page::Day];

#[derive(Clone, Debug, PartialEq)]
struct Order {
    page: Page,
    query: String,
    baker: usize,
    stage: usize,
    day: usize,
}

impl Order {
    fn new() -> Self {
        Self {
            page: Page::Home,
            query: String::new(),
            baker: 1,
            stage: 0,
            day: 2,
        }
    }

    fn open(&mut self, page: Page) {
        self.page = page;
        self.query = String::new();
    }

    fn chosen_in(&self, page: Page) -> usize {
        match page {
            Page::Home => 0,
            Page::Baker => self.baker,
            Page::Stage => self.stage,
            Page::Day => self.day,
        }
    }

    fn value_of(&self, page: Page) -> &'static str {
        let index = self.chosen_in(page);
        page.choices().get(index).copied().unwrap_or_default()
    }

    fn crumbs(&self) -> Vec<Page> {
        let pages = PAGES.into_iter();
        pages.filter(|page| *page == self.page).collect()
    }

    fn numbered_choices(&self) -> Vec<(usize, &'static str)> {
        let choices = self.page.choices().iter().copied();
        choices.enumerate().collect()
    }

    fn choose(&mut self, index: usize) {
        match self.page {
            Page::Home => {}
            Page::Baker => self.baker = index,
            Page::Stage => self.stage = index,
            Page::Day => self.day = index,
        }
        self.open(Page::Home);
    }

    fn go_back(&mut self) -> bool {
        if self.page == Page::Home {
            return false;
        }
        self.open(Page::Home);
        true
    }
}

#[component]
pub fn CommandPalette02() -> impl IntoView {
    let order = RwSignal::new(Order::new());
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_empty = order.read_untracked().query.is_empty();
        let is_erasing_nothing = key == "Backspace" && is_empty;
        let goes_back = key == "Escape" || is_erasing_nothing;
        if !goes_back {
            return;
        }
        let has_moved = order.write().go_back();
        if has_moved {
            event.prevent_default();
            event.stop_propagation();
        }
    };
    view! {
        <section aria-label="Order with a palette" class="flex w-full max-w-md flex-col gap-3">
            <div
                class="bg-card hairline-ring ring-border flex flex-col gap-2 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            >
                <h3 class="text-sm font-medium">"Order 1042, 40 rye loaves"</h3>
                <dl class="flex flex-col gap-1.5" aria-live="polite">
                    <For each=move || PAGES key=|page| *page let:page>
                        <div class=FACT>
                            <dt class="text-muted-foreground">{page.title()}</dt>
                            <dd>
                                <For
                                    each=move || [order.read().value_of(page)]
                                    key=|value| *value
                                    let:value
                                >
                                    <span class=VALUE>{value}</span>
                                </For>
                            </dd>
                        </div>
                    </For>
                </dl>
            </div>
            <div class=PALETTE on:keydown=press_key>
                <CommandRoot label="Change the order" class=INNER>
                    <div class="flex h-9 items-center gap-1 px-2 pt-2">
                        <Show when=move || order.read().page != Page::Home>
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::IconSm
                                attr:aria-label="Back to the order"
                                on_click=move |_: ev::MouseEvent| order.write().open(Page::Home)
                            >
                                <ArrowLeftIcon />
                            </Button>
                        </Show>
                        <span class="text-muted-foreground px-1 text-xs">"Order 1042"</span>
                        <For each=move || order.read().crumbs() key=|page| *page let:page>
                            <span class=CRUMB>{page.title()}</span>
                        </For>
                    </div>
                    <CommandInput
                        placeholder=Signal::derive(move || order.read().page.prompt().to_string())
                        aria_label="Search a change"
                        value=Signal::derive(move || order.read().query.clone())
                        on_value_change=move |next: String| order.write().query = next
                    />
                    <CommandList class="h-44">
                        <CommandEmpty>"Nothing here has that name"</CommandEmpty>
                        <Show when=move || order.read().page == Page::Home>
                            <For each=move || PAGES key=|page| *page let:page>
                                <CommandItem
                                    value=page.title()
                                    on_select=move |_: String| order.write().open(page)
                                >
                                    {(page.icon())(IconProps::builder().build())}
                                    <span class="flex-1 truncate">{page.title()}</span>
                                    <span class="text-muted-foreground text-xs">
                                        {move || order.read().value_of(page)}
                                    </span>
                                    <ChevronRightIcon />
                                </CommandItem>
                            </For>
                        </Show>
                        <For
                            each=move || order.read().numbered_choices()
                            key=|choice| choice.1
                            let:choice
                        >
                            <CommandItem
                                value=choice.1
                                on_select=move |_: String| order.write().choose(choice.0)
                            >
                                <span class="flex-1 truncate">{choice.1}</span>
                                <Show when=move || order.read().chosen_in(order.read().page) == choice.0>
                                    <CheckIcon class="text-primary-ink" />
                                </Show>
                            </CommandItem>
                        </For>
                    </CommandList>
                    <div class=FOOT>
                        <span class=HINT>
                            <Kbd>"Enter"</Kbd>
                            "choose"
                        </span>
                        <span class=HINT>
                            <Kbd>"Backspace"</Kbd>
                            "go back"
                        </span>
                    </div>
                </CommandRoot>
            </div>
        </section>
    }
}
