use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon, SkipBackIcon, SkipForwardIcon};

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
pub fn Menubar04() -> Element {
    let mut index = use_signal(|| 0_usize);
    let mut elapsed = use_signal(|| 48.0_f64);
    let mut is_playing = use_signal(|| false);
    let mut speed = use_signal(|| "1".to_string());
    let mut repeats = use_signal(|| false);
    let mut go_to = move |next: usize| {
        index.set(next);
        elapsed.set(0.0);
    };
    use_cleanup_effect(move || {
        if !is_playing() {
            return;
        }
        let pace = speed_of(&speed.read());
        let timer = start_interval(
            move || {
                let current = *index.peek();
                let next = *elapsed.peek() + pace;
                if next < TRACKS[current].seconds {
                    elapsed.set(next);
                    return;
                }
                if *repeats.peek() {
                    go_to(current);
                    return;
                }
                go_to(after(current));
            },
            TICK_MS,
        );
        on_cleanup(move || timer.clear());
    });
    let track = TRACKS[index()];
    let play_label = play_label_of(is_playing());
    rsx! {
        section { aria_label: "Music player", class: CARD,
            Menubar { label: "Player", class: "bg-transparent shadow-none ring-0",
                MenubarMenu { value: "playback", label: "Playback",
                    MenubarItem { onclick: move |_| is_playing.toggle(), "{play_label}" }
                    MenubarItem { onclick: move |_| go_to(after(index())), "Next track" }
                    MenubarItem { onclick: move |_| go_to(before(index())), "Previous track" }
                    MenubarSeparator {}
                    MenubarSub {
                        MenubarSubTrigger { "Speed" }
                        MenubarSubContent {
                            MenubarRadioGroup {
                                value: speed(),
                                on_value_change: move |next: String| speed.set(next),
                                for (value , label) in SPEEDS {
                                    MenubarRadioItem { key: "{value}", value, "{label}" }
                                }
                            }
                        }
                    }
                    MenubarCheckboxItem {
                        checked: repeats(),
                        on_checked_change: move |next: bool| repeats.set(next),
                        "Repeat this track"
                    }
                }
                MenubarMenu { value: "queue", label: "Queue",
                    for (place , listed) in TRACKS.into_iter().enumerate() {
                        MenubarItem {
                            key: "{listed.title}",
                            disabled: place == index(),
                            onclick: move |_| go_to(place),
                            span { class: "min-w-0 flex-1 truncate", "{listed.title}" }
                            span { class: "text-muted-foreground ps-6 text-xs tabular-nums", "{clock_of(listed.seconds)}" }
                        }
                    }
                }
            }
            div { class: "flex items-center gap-3 px-2",
                MeshTile { seed: track.title, class: "size-16 shrink-0 rounded-lg" }
                div { class: "min-w-0 flex-1",
                    p { "aria-live": "polite", class: "truncate text-sm font-medium", "{track.title}" }
                    p { class: "text-muted-foreground truncate text-xs", "{track.artist}" }
                }
            }
            div { class: "flex flex-col gap-1.5 px-2",
                div { class: "bg-foreground/[0.08] h-1 overflow-hidden rounded-full",
                    span { class: FILL, style: fill_style_of(elapsed(), track.seconds) }
                }
                div { class: "text-muted-foreground flex justify-between text-xs tabular-nums",
                    span { "{clock_of(elapsed())}" }
                    span { "{speed}x" }
                    span { "{clock_of(track.seconds)}" }
                }
            }
            div { class: "flex items-center justify-center gap-2",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: "Previous track",
                    onclick: move |_| go_to(before(index())),
                    SkipBackIcon {}
                }
                Button {
                    size: ButtonSize::IconLg,
                    aria_label: play_label,
                    onclick: move |_| is_playing.toggle(),
                    if is_playing() {
                        PauseIcon {}
                    } else {
                        PlayIcon {}
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: "Next track",
                    onclick: move |_| go_to(after(index())),
                    SkipForwardIcon {}
                }
            }
        }
    }
}
