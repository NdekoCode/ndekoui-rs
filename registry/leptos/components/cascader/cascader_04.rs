use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{
    ArrowLeftIcon, CheckIcon, ChevronRightIcon, CircleAlertIcon, RotateCcwIcon,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::skeleton::Skeleton;

use super::parts::places::{
    Path, child_of, is_leaf, key_of, leaves_under, place_at, places_at, text_of,
};

const LOAD_MS: u64 = 700;

const PANEL: &str = "bg-card hairline-ring ring-border flex h-96 w-full min-w-0 max-w-sm flex-col overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ROW: &str = "hover:bg-foreground/5 focus-visible:bg-foreground/5 focus-visible:inset-ring-ring/40 flex h-11 w-full cursor-pointer items-center gap-3 rounded-md px-3 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:inset-ring-2 [&_svg]:size-4 [&_svg]:shrink-0";

const SLIDE: &str = "flex flex-1 flex-col gap-px overflow-y-auto p-1.5 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-x-4 starting:opacity-0 motion-reduce:transition-opacity";

const CRUMB: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/40 cursor-pointer rounded-sm px-1 text-xs outline-none transition-colors duration-150 focus-visible:ring-[3px] disabled:text-foreground disabled:cursor-default disabled:font-medium";

const FAILING: [usize; 2] = [2, 0];

const GHOSTS: [&str; 4] = ["w-28", "w-36", "w-24", "w-32"];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Load {
    Waiting,
    Failed,
    Ready,
}

#[derive(Clone, Debug, PartialEq)]
struct Browser {
    path: Path,
    load: Load,
    seen: Vec<Path>,
    has_failed_once: bool,
    chosen: Option<Path>,
}

impl Browser {
    fn new() -> Self {
        Self {
            path: Vec::new(),
            load: Load::Ready,
            seen: vec![Vec::new()],
            has_failed_once: false,
            chosen: None,
        }
    }

    fn go_to(&mut self, path: Path) {
        self.load = Load::Waiting;
        if self.seen.contains(&path) {
            self.load = Load::Ready;
        }
        self.path = path;
    }

    fn step(&mut self, index: usize) {
        let path = child_of(&self.path, index);
        if is_leaf(&path) {
            self.chosen = Some(path);
            return;
        }
        self.go_to(path);
    }

    fn go_up(&mut self) {
        let mut path = self.path.clone();
        path.pop();
        self.go_to(path);
    }

    fn settle(&mut self) {
        let fails_now = self.path == FAILING && !self.has_failed_once;
        if fails_now {
            self.has_failed_once = true;
            self.load = Load::Failed;
            return;
        }
        self.load = Load::Ready;
        self.seen.push(self.path.clone());
    }

    fn title(&self) -> &'static str {
        name_at(&self.path)
    }

    fn crumbs(&self) -> Vec<usize> {
        (0..=self.path.len()).collect()
    }

    fn crumb_name(&self, depth: usize) -> &'static str {
        let path = self.path.get(..depth).unwrap_or_default();
        name_at(path)
    }

    fn cut_to(&mut self, depth: usize) {
        let mut path = self.path.clone();
        path.truncate(depth);
        self.go_to(path);
    }

    fn is_chosen(&self, index: usize) -> bool {
        let path = child_of(&self.path, index);
        self.chosen.as_ref() == Some(&path)
    }

    fn message(&self) -> String {
        match &self.chosen {
            Some(path) => format!("{} is chosen", text_of(path)),
            None => "Go down until you reach a shop".to_string(),
        }
    }
}

fn name_at(path: &[usize]) -> &'static str {
    place_at(path)
        .map(|place| place.name)
        .unwrap_or("All places")
}

fn inside_text_of(path: &[usize]) -> String {
    match leaves_under(path).len() {
        1 if is_leaf(path) => String::new(),
        count => count.to_string(),
    }
}

#[component]
fn Level(path: Path, browser: RwSignal<Browser>) -> impl IntoView {
    let count = places_at(&path).len();
    let path = RwSignal::new(path);
    view! {
        <ul class=SLIDE aria-label=name_at(&path.read_untracked())>
            <For each=move || 0..count key=|index| *index let:index>
                <li>
                    <button type="button" class=ROW on:click=move |_| browser.write().step(index)>
                        <span class="min-w-0 flex-1 truncate">
                            {name_at(&child_of(&path.read_untracked(), index))}
                        </span>
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {inside_text_of(&child_of(&path.read_untracked(), index))}
                        </span>
                        <Show
                            when=move || is_leaf(&child_of(&path.read(), index))
                            fallback=move || {
                                view! {
                                    <ChevronRightIcon class="text-muted-foreground" />
                                }
                            }
                        >
                            <Show when=move || browser.read().is_chosen(index)>
                                <CheckIcon class="text-primary-ink" />
                            </Show>
                        </Show>
                    </button>
                </li>
            </For>
        </ul>
    }
}

#[component]
pub fn Cascader04() -> impl IntoView {
    let browser = RwSignal::new(Browser::new());
    Effect::new(move |_| {
        if browser.read().load != Load::Waiting {
            return;
        }
        let timer = start_timeout(move || browser.write().settle(), LOAD_MS);
        on_cleanup(move || timer.clear());
    });
    let press_key = move |event: ev::KeyboardEvent| {
        let is_leaving = matches!(event.key().as_str(), "Backspace" | "ArrowLeft");
        let can_leave = !browser.read_untracked().path.is_empty();
        if is_leaving && can_leave {
            event.prevent_default();
            browser.write().go_up();
        }
    };
    view! {
        <section aria-label="Choose a place" class=PANEL on:keydown=press_key>
            <header class="hairline-b border-border flex h-12 shrink-0 items-center gap-1 px-2">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Go up one level"
                    disabled=Signal::derive(move || browser.read().path.is_empty())
                    on_click=move |_: ev::MouseEvent| browser.write().go_up()
                >
                    <ArrowLeftIcon />
                </Button>
                <h3 class="min-w-0 flex-1 truncate text-sm font-medium" aria-live="polite">
                    {move || browser.read().title()}
                </h3>
            </header>
            <nav
                aria-label="Levels"
                class="hairline-b border-border flex h-8 shrink-0 items-center gap-0.5 overflow-hidden px-2"
            >
                <For each=move || browser.read().crumbs() key=|depth| *depth let:depth>
                    <span class="flex items-center">
                        <Show when={ move || depth > 0 }>
                            <ChevronRightIcon class="text-muted-foreground/60 size-3" />
                        </Show>
                        <button
                            type="button"
                            class=CRUMB
                            disabled=move || browser.read().path.len() == depth
                            on:click=move |_| browser.write().cut_to(depth)
                        >
                            {move || browser.read().crumb_name(depth)}
                        </button>
                    </span>
                </For>
            </nav>
            <Show when=move || browser.read().load == Load::Ready>
                <For each=move || [browser.read().path.clone()] key=|path| key_of(path) let:path>
                    <Level path=path browser=browser />
                </For>
            </Show>
            <Show when=move || browser.read().load == Load::Waiting>
                <div role="status" aria-label="Loading the places" class=SLIDE>
                    <For each=move || GHOSTS key=|ghost| *ghost let:ghost>
                        <div class="flex h-11 items-center px-3">
                            <Skeleton class=cn(&["h-3 rounded-full", ghost]) />
                        </div>
                    </For>
                </div>
            </Show>
            <Show when=move || browser.read().load == Load::Failed>
                <div
                    role="alert"
                    class="flex flex-1 flex-col items-center justify-center gap-3 p-6 text-center"
                >
                    <CircleAlertIcon class="text-destructive-ink size-5" />
                    <p class="text-muted-foreground max-w-56 text-[13px] text-pretty">
                        "This list did not arrive. The connection may be slow."
                    </p>
                    <Button
                        variant=ButtonVariant::Outline
                        on_click=move |_: ev::MouseEvent| browser.write().load = Load::Waiting
                    >
                        <RotateCcwIcon />
                        "Try again"
                    </Button>
                </div>
            </Show>
            <footer class="hairline-t border-border flex h-10 shrink-0 items-center px-3">
                <p role="status" class="text-muted-foreground truncate text-xs">
                    {move || browser.read().message()}
                </p>
            </footer>
        </section>
    }
}
