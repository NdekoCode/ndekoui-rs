use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon, SkipBackIcon, SkipForwardIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::menubar::{
    Menubar, MenubarCheckboxItem, MenubarItem, MenubarMenu, MenubarRadioGroup, MenubarRadioItem,
    MenubarSeparator, MenubarSub, MenubarSubContent, MenubarSubTrigger,
};
use crate::components::ui::mesh_tile::MeshTile;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-sm flex-col gap-4 rounded-xl p-2 pb-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const FILL: &str = "bg-primary block h-full w-full origin-left rounded-full transition-transform duration-200 ease-linear motion-reduce:transition-none";

const TICK_MS: u64 = 1000;

const SPEEDS: [(&str, &str); 4] = [
    ("0.75", "Slower, 0.75x"),
    ("1", "Normal"),
    ("1.25", "Faster, 1.25x"),
    ("1.5", "Fastest, 1.5x"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Track {
    title: &'static str,
    artist: &'static str,
    seconds: f64,
}

const TRACKS: [Track; 4] = [
    Track {
        title: "Harbour at Low Tide",
        artist: "Quiet Ferries",
        seconds: 214.0,
    },
    Track {
        title: "Paper Lanterns",
        artist: "Ode Marrow",
        seconds: 187.0,
    },
    Track {
        title: "Second Window",
        artist: "The Slow Lifts",
        seconds: 242.0,
    },
    Track {
        title: "Cobalt Morning",
        artist: "Ode Marrow",
        seconds: 168.0,
    },
];

fn clock_of(seconds: f64) -> String {
    let whole = seconds as u32;
    let minutes = whole / 60;
    let rest = whole % 60;
    format!("{minutes}:{rest:02}")
}

fn fill_style_of(elapsed: f64, seconds: f64) -> String {
    let share = (elapsed / seconds).clamp(0.0, 1.0);
    format!("transform:scaleX({share})")
}

fn after(index: usize) -> usize {
    (index + 1) % TRACKS.len()
}

fn before(index: usize) -> usize {
    (index + TRACKS.len() - 1) % TRACKS.len()
}

fn play_label_of(is_playing: bool) -> &'static str {
    if is_playing {
        return "Pause";
    }
    "Play"
}

fn speed_of(speed: &str) -> f64 {
    speed.parse().unwrap_or(1.0)
}

#[component]
pub fn Menubar04() -> impl IntoView {
    let index = RwSignal::new(0_usize);
    let elapsed = RwSignal::new(48.0_f64);
    let is_playing = RwSignal::new(false);
    let speed = RwSignal::new("1".to_string());
    let repeats = RwSignal::new(false);
    let go_to = move |next: usize| {
        index.set(next);
        elapsed.set(0.0);
    };
    Effect::new(move |_| {
        if !is_playing.get() {
            return;
        }
        let pace = speed_of(&speed.get());
        let timer = start_interval(
            move || {
                let current = index.get_untracked();
                let next = elapsed.get_untracked() + pace;
                if next < TRACKS[current].seconds {
                    elapsed.set(next);
                    return;
                }
                if repeats.get_untracked() {
                    go_to(current);
                    return;
                }
                go_to(after(current));
            },
            TICK_MS,
        );
        on_cleanup(move || timer.clear());
    });
    let track = move || TRACKS[index.get()];
    let play_label = move || play_label_of(is_playing.get());
    let toggle = move |_: ev::MouseEvent| is_playing.update(|playing| *playing = !*playing);
    let go_next = move |_: ev::MouseEvent| go_to(after(index.get_untracked()));
    let go_back = move |_: ev::MouseEvent| go_to(before(index.get_untracked()));
    view! {
        <section aria-label="Music player" class=CARD>
            <Menubar label="Player" class="bg-transparent shadow-none ring-0">
                <MenubarMenu value="playback" label="Playback">
                    <MenubarItem on_click=toggle>{play_label}</MenubarItem>
                    <MenubarItem on_click=go_next>"Next track"</MenubarItem>
                    <MenubarItem on_click=go_back>"Previous track"</MenubarItem>
                    <MenubarSeparator />
                    <MenubarSub>
                        <MenubarSubTrigger>"Speed"</MenubarSubTrigger>
                        <MenubarSubContent>
                            <MenubarRadioGroup
                                value=speed
                                on_value_change=move |next: String| speed.set(next)
                            >
                                {SPEEDS
                                    .into_iter()
                                    .map(|(value, label)| {
                                        view! {
                                            <MenubarRadioItem value=value>{label}</MenubarRadioItem>
                                        }
                                    })
                                    .collect_view()}
                            </MenubarRadioGroup>
                        </MenubarSubContent>
                    </MenubarSub>
                    <MenubarCheckboxItem
                        checked=repeats
                        on_checked_change=move |next: bool| repeats.set(next)
                    >
                        "Repeat this track"
                    </MenubarCheckboxItem>
                </MenubarMenu>
                <MenubarMenu value="queue" label="Queue">
                    {TRACKS
                        .into_iter()
                        .enumerate()
                        .map(|(place, listed)| {
                            view! {
                                <MenubarItem
                                    disabled=Signal::derive(move || place == index.get())
                                    on_click=move |_: ev::MouseEvent| go_to(place)
                                >
                                    <span class="min-w-0 flex-1 truncate">{listed.title}</span>
                                    <span class="text-muted-foreground ps-6 text-xs tabular-nums">
                                        {clock_of(listed.seconds)}
                                    </span>
                                </MenubarItem>
                            }
                        })
                        .collect_view()}
                </MenubarMenu>
            </Menubar>
            <div class="flex items-center gap-3 px-2">
                <MeshTile
                    seed=Signal::derive(move || track().title.to_string())
                    class="size-16 shrink-0 rounded-lg"
                />
                <div class="min-w-0 flex-1">
                    <p aria-live="polite" class="truncate text-sm font-medium">
                        {move || track().title}
                    </p>
                    <p class="text-muted-foreground truncate text-xs">{move || track().artist}</p>
                </div>
            </div>
            <div class="flex flex-col gap-1.5 px-2">
                <div class="bg-foreground/[0.08] h-1 overflow-hidden rounded-full">
                    <span
                        class=FILL
                        style=move || fill_style_of(elapsed.get(), track().seconds)
                    ></span>
                </div>
                <div class="text-muted-foreground flex justify-between text-xs tabular-nums">
                    <span>{move || clock_of(elapsed.get())}</span>
                    <span>{move || format!("{}x", speed.get())}</span>
                    <span>{move || clock_of(track().seconds)}</span>
                </div>
            </div>
            <div class="flex items-center justify-center gap-2">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label="Previous track"
                    on_click=go_back
                >
                    <SkipBackIcon />
                </Button>
                <Button size=ButtonSize::IconLg attr:aria-label=play_label on_click=toggle>
                    <Show when=move || is_playing.get() fallback=|| view! { <PlayIcon /> }>
                        <PauseIcon />
                    </Show>
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label="Next track"
                    on_click=go_next
                >
                    <SkipForwardIcon />
                </Button>
            </div>
        </section>
    }
}
