use self::parts::cover_art::CoverArt;
use self::parts::tracks::{CARD, TRACKS, Track, TrackLabel, options_of};
use crate::components::media_clock::format_clock;
use crate::components::audio_player::{
    AudioPlayer, MediaClock, MediaControls, MediaPlayer, MediaSeekBar, PlayButton, use_media_player,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::live_region::LiveRegion;
use crate::components::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, MoonIcon};

const TRACK: Track = TRACKS[4];

const ROOT: &str = "w-full max-w-sm p-3";

const SECOND: f64 = 1_000.0;

const MINUTE: f64 = 60_000.0;

const FADE: f64 = 20_000.0;

const FULL_VOLUME: f64 = 100.0;

const EXTENSION: f64 = 900_000.0;

const OPTION: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.05] flex h-8 w-full items-center justify-between rounded-md px-2 text-[13px] outline-none focus-visible:ring-[3px]";

const ASLEEP: &str = "bg-foreground/[0.04] mt-2 flex items-center justify-between gap-2 rounded-md py-1.5 ps-3 pe-1.5 text-[13px] transition-opacity duration-200 starting:opacity-0";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Sleep {
    Off,
    After(f64),
    AtTrackEnd,
}

const CHOICES: [(Sleep, &str); 6] = [
    (Sleep::Off, "Off"),
    (Sleep::After(MINUTE), "1 minute"),
    (Sleep::After(15.0 * MINUTE), "15 minutes"),
    (Sleep::After(30.0 * MINUTE), "30 minutes"),
    (Sleep::After(60.0 * MINUTE), "1 hour"),
    (Sleep::AtTrackEnd, "End of this track"),
];

fn starting_time_of(choice: Sleep) -> f64 {
    match choice {
        Sleep::After(length) => length,
        _ => 0.0,
    }
}

fn faded_volume_of(left: f64) -> f64 {
    let share = left / FADE;
    share.min(1.0) * FULL_VOLUME
}

fn timer_text_of(choice: Sleep, left: f64, track_left: f64) -> String {
    match choice {
        Sleep::Off => "Sleep timer".to_string(),
        Sleep::After(_) => format_clock(left),
        Sleep::AtTrackEnd => format_clock(track_left),
    }
}

fn timer_label_of(choice: Sleep, text: &str) -> String {
    if choice == Sleep::Off {
        return text.to_string();
    }
    format!("Sleep timer, {text}")
}

#[derive(Clone, Copy, PartialEq)]
struct SleepTimer {
    player: MediaPlayer,
    choice: Signal<Sleep>,
    left: Signal<f64>,
    is_asleep: Signal<bool>,
}

impl SleepTimer {
    fn choose(self, next: Sleep) {
        let mut choice = self.choice;
        let mut left = self.left;
        let mut is_asleep = self.is_asleep;
        choice.set(next);
        left.set(starting_time_of(next));
        is_asleep.set(false);
        self.player.set_looping(next != Sleep::AtTrackEnd);
        self.player.set_volume(FULL_VOLUME);
    }

    fn fall_asleep(self) {
        self.choose(Sleep::Off);
        self.player.pause();
        let mut is_asleep = self.is_asleep;
        is_asleep.set(true);
    }

    fn count_down(self) {
        let mut left = self.left;
        let next = *left.peek() - SECOND;
        if next <= 0.0 {
            self.fall_asleep();
            return;
        }
        left.set(next);
        if next <= FADE {
            self.player.set_volume(faded_volume_of(next));
        }
    }

    fn extend(self) {
        self.choose(Sleep::After(EXTENSION));
        self.player.play();
    }

    fn is_counting(self) -> bool {
        let is_playing = self.player.is_playing();
        let has_length = matches!(*self.choice.read(), Sleep::After(_));
        is_playing && has_length
    }
}

fn use_sleep_timer(player: MediaPlayer) -> SleepTimer {
    let choice = use_signal(|| Sleep::Off);
    let left = use_signal(|| 0.0);
    let is_asleep = use_signal(|| false);
    let timer = SleepTimer {
        player,
        choice,
        left,
        is_asleep,
    };
    use_hook(|| player.set_looping(true));
    let is_counting = use_memo(move || timer.is_counting());
    use_cleanup_effect(move || {
        if !is_counting() {
            return;
        }
        let interval = start_interval(move || timer.count_down(), SECOND as u64);
        on_cleanup(move || interval.clear());
    });
    use_effect(move || {
        let has_ended = player.has_ended();
        let waits_for_end = *choice.peek() == Sleep::AtTrackEnd;
        if has_ended && waits_for_end {
            timer.fall_asleep();
        }
    });
    timer
}

#[component]
pub fn AudioPlayer11() -> Element {
    let player = use_media_player(options_of(TRACK));
    let timer = use_sleep_timer(player);
    let mut is_open = use_signal(|| false);
    let choice = *timer.choice.read();
    let track_left = player.duration() - player.position();
    let timer_text = timer_text_of(choice, *timer.left.read(), track_left);
    let has_slept = *timer.is_asleep.read();
    let is_asleep = has_slept && !player.is_playing();
    let message = is_asleep.then_some("Paused by the sleep timer");
    rsx! {
        div { class: cn(&[CARD, ROOT]),
            LiveRegion { message: message.unwrap_or_default() }
            AudioPlayer { player, label: "Seven chimneys by Tomas Verrill", class: "rounded-lg",
                MediaControls { class: "flex flex-col gap-2",
                    div { class: "flex items-center gap-3",
                        CoverArt { cover: TRACK.cover, class: "size-12" }
                        TrackLabel { track: TRACK, class: "flex-1" }
                        PlayButton { player }
                    }
                    MediaSeekBar { player, label: "Seek in Seven chimneys" }
                }
            }
            div { class: "mt-1 flex items-center justify-between",
                MediaClock { player }
                Popover {
                    open: is_open(),
                    on_open_change: move |(next, _): (bool, OpenChangeReason)| is_open.set(next),
                    PopoverTrigger {
                        class: cn(
                            &[
                                &button_variants(ButtonVariant::Ghost, ButtonSize::Sm),
                                "rounded-md tabular-nums",
                            ],
                        ),
                        aria_label: timer_label_of(choice, &timer_text),
                        MoonIcon {}
                        "{timer_text}"
                    }
                    PopoverContent { align: Align::End, class: "w-48 p-1",
                        for (option , label) in CHOICES {
                            button {
                                key: "{label}",
                                r#type: "button",
                                class: OPTION,
                                "aria-pressed": "{option == choice}",
                                onclick: move |_| {
                                    timer.choose(option);
                                    is_open.set(false);
                                },
                                "{label}"
                                if option == choice {
                                    CheckIcon { class: "size-4" }
                                }
                            }
                        }
                    }
                }
            }
            if is_asleep {
                div { class: ASLEEP,
                    "Paused by the sleep timer"
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        class: "rounded-md",
                        onclick: move |_| timer.extend(),
                        "Play 15 more minutes"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
