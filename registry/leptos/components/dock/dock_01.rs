use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CalendarIcon, FolderIcon, Icon, IconProps, ImageIcon, MailIcon, MusicIcon, SettingsIcon,
    StickyNoteIcon, XIcon,
};
use ndekoui_leptos::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::page_moves::focus_on;

const TILE_PX: f64 = 44.0;

const REACH: [f64; 3] = [1.45, 1.22, 1.08];

const STAGE: &str = "bg-foreground/[0.03] hairline-ring ring-border relative flex h-80 w-full flex-col items-center justify-between overflow-hidden rounded-xl p-4";

const WINDOW: &str = "surface-raised flex w-full max-w-72 flex-col gap-2 rounded-xl p-3 transition-[opacity,translate,scale] duration-200 ease-(--ease-out-strong) starting:translate-y-6 starting:scale-95 starting:opacity-0 motion-reduce:transition-opacity";

const SHELF: &str = "surface-raised flex items-end gap-1 rounded-2xl p-1.5";

const TILE: &str = "group/tile relative flex size-11 cursor-pointer items-center justify-center outline-none transition-transform duration-150 ease-(--ease-out-strong) motion-reduce:transition-none max-sm:size-9";

const FACE: &str = "chip-3d group-focus-visible/tile:ring-ring/40 flex size-full items-center justify-center rounded-xl transition-transform duration-150 group-focus-visible/tile:ring-[3px] group-active/tile:scale-90 [&_svg]:size-5";

const NAME: &str = "bg-foreground text-background pointer-events-none absolute -top-8 rounded-md px-1.5 py-0.5 text-xs font-medium whitespace-nowrap opacity-0 transition-opacity duration-150 group-hover/tile:opacity-100 group-focus-visible/tile:opacity-100";

const DOT: &str = "bg-foreground/60 absolute -bottom-1 size-1 rounded-full transition-[opacity,scale] duration-200 starting:scale-0 starting:opacity-0";

struct App {
    name: &'static str,
    icon: Icon,
    note: &'static str,
}

const APPS: [App; 7] = [
    App {
        name: "Files",
        icon: FolderIcon,
        note: "Six folders, the last one opened on Tuesday.",
    },
    App {
        name: "Mail",
        icon: MailIcon,
        note: "Two letters wait for an answer.",
    },
    App {
        name: "Calendar",
        icon: CalendarIcon,
        note: "The oven check is at three.",
    },
    App {
        name: "Notes",
        icon: StickyNoteIcon,
        note: "Your last note is the flour order.",
    },
    App {
        name: "Music",
        icon: MusicIcon,
        note: "Paused in the middle of a waltz.",
    },
    App {
        name: "Photos",
        icon: ImageIcon,
        note: "Forty new pictures of the shop window.",
    },
    App {
        name: "Settings",
        icon: SettingsIcon,
        note: "Everything is up to date.",
    },
];

fn scale_of(index: usize, near: Option<usize>) -> f64 {
    let Some(near) = near else {
        return 1.0;
    };
    let distance = index.abs_diff(near);
    REACH.get(distance).copied().unwrap_or(1.0)
}

fn shift_of(index: usize, near: Option<usize>) -> f64 {
    let Some(near) = near else {
        return 0.0;
    };
    let first = index.min(near);
    let last = index.max(near);
    let growth_at = |place: usize| (scale_of(place, Some(near)) - 1.0) * TILE_PX;
    let between: f64 = (first..=last).map(growth_at).sum();
    let ends = growth_at(index) + growth_at(near);
    let shift = between - ends / 2.0;
    if index < near {
        return -shift;
    }
    if index == near {
        return 0.0;
    }
    shift
}

fn tile_style_of(index: usize, near: Option<usize>) -> String {
    let scale = scale_of(index, near);
    let shift = shift_of(index, near);
    format!("transform:translateX({shift:.1}px) scale({scale});transform-origin:bottom")
}

fn neighbour_of(index: usize, key: &str) -> Option<usize> {
    let last = APPS.len() - 1;
    match key {
        "ArrowLeft" => Some(index.saturating_sub(1)),
        "ArrowRight" => Some((index + 1).min(last)),
        "Home" => Some(0),
        "End" => Some(last),
        _ => None,
    }
}

fn tab_stop_of(is_stop: bool) -> &'static str {
    if is_stop {
        return "0";
    }
    "-1"
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Desk {
    open: Vec<usize>,
}

impl Desk {
    fn front(&self) -> Option<usize> {
        self.open.last().copied()
    }

    fn is_open(&self, index: usize) -> bool {
        self.open.contains(&index)
    }

    fn bring_up(&mut self, index: usize) {
        self.open.retain(|kept| *kept != index);
        self.open.push(index);
    }

    fn close_front(&mut self) {
        self.open.pop();
    }
}

fn tile_id_of(base: &str, index: usize) -> String {
    format!("{base}-{index}")
}

#[component]
pub fn Dock01() -> impl IntoView {
    let desk = RwSignal::new(Desk { open: vec![3] });
    let near = RwSignal::new(None::<usize>);
    let stop = RwSignal::new(0_usize);
    let id = use_id();
    let base = RwSignal::new(id);
    let focus_tile = move |index: usize| {
        stop.set(index);
        near.set(Some(index));
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let next = neighbour_of(*stop.read_untracked(), &event.key());
        let Some(next) = next else {
            return;
        };
        event.prevent_default();
        stop.set(next);
        focus_on(&tile_id_of(&base.read_untracked(), next));
    };
    view! {
        <section aria-label="Desk with a dock" class="w-full max-w-2xl">
            <div class=STAGE>
                <div class="flex min-h-0 w-full flex-1 items-center justify-center" role="status">
                    <Show
                        when=move || desk.read().front().is_some()
                        fallback=move || {
                            view! {
                                <p class="text-muted-foreground text-[13px]">
                                    "Every window is closed. Pick one from the dock."
                                </p>
                            }
                        }
                    >
                        <For each=move || desk.read().front() key=|index| *index let:index>
                            <div class=WINDOW>
                                <div class="flex items-center gap-2">
                                    <h3 class="min-w-0 flex-1 truncate text-sm font-medium">
                                        {APPS[index].name}
                                    </h3>
                                    <Button
                                        variant=ButtonVariant::Ghost
                                        size=ButtonSize::IconSm
                                        attr:aria-label=format!("Close {}", APPS[index].name)
                                        on_click=move |_: ev::MouseEvent| desk.write().close_front()
                                    >
                                        <XIcon />
                                    </Button>
                                </div>
                                <p class="text-muted-foreground text-[13px] text-pretty">
                                    {APPS[index].note}
                                </p>
                            </div>
                        </For>
                    </Show>
                </div>
                <div
                    role="toolbar"
                    aria-label="Dock"
                    class=SHELF
                    on:keydown=press_key
                    on:pointerleave=move |_| near.set(None)
                >
                    <For each=move || 0..APPS.len() key=|index| *index let:index>
                        <button
                            type="button"
                            id=tile_id_of(&base.read_untracked(), index)
                            tabindex=move || tab_stop_of(*stop.read() == index)
                            aria-label=APPS[index].name
                            aria-pressed=move || desk.read().is_open(index).to_string()
                            class=TILE
                            style=move || tile_style_of(index, *near.read())
                            on:pointerenter=move |_| near.set(Some(index))
                            on:focus=move |_| focus_tile(index)
                            on:blur=move |_| near.set(None)
                            on:click=move |_| desk.write().bring_up(index)
                        >
                            <span aria-hidden="true" class=NAME>{APPS[index].name}</span>
                            <span class=FACE>
                                {(APPS[index].icon)(IconProps::builder().build())}
                            </span>
                            <Show when=move || desk.read().is_open(index)>
                                <span class=DOT></span>
                            </Show>
                        </button>
                    </For>
                </div>
            </div>
        </section>
    }
}
