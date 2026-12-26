use super::parts::cover_art::CoverArt;
use super::parts::tracks::{CARD, TRACKS, Track, TrackLabel, options_of};
use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    AudioPlayer, MediaClock, MediaControls, MediaPlayer, MediaSeekBar, PlayButton, use_media_player,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::icons::{CheckIcon, MoonIcon};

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

#[derive(Clone, Copy)]
struct SleepTimer {
    player: MediaPlayer,
    choice: RwSignal<Sleep>,
    left: RwSignal<f64>,
    is_asleep: RwSignal<bool>,
}

impl SleepTimer {
    fn choose(self, next: Sleep) {
        self.choice.set(next);
        self.left.set(starting_time_of(next));
        self.is_asleep.set(false);
        self.player.set_looping(next != Sleep::AtTrackEnd);
        self.player.set_volume(FULL_VOLUME);
    }

    fn fall_asleep(self) {
        self.choose(Sleep::Off);
        self.player.pause();
        self.is_asleep.set(true);
    }

    fn count_down(self) {
        let next = self.left.get_untracked() - SECOND;
        if next <= 0.0 {
            self.fall_asleep();
            return;
        }
        self.left.set(next);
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
        let has_length = matches!(self.choice.get(), Sleep::After(_));
        is_playing && has_length
    }
}

fn use_sleep_timer(player: MediaPlayer) -> SleepTimer {
    let timer = SleepTimer {
        player,
        choice: RwSignal::new(Sleep::Off),
        left: RwSignal::new(0.0),
        is_asleep: RwSignal::new(false),
    };
    player.set_looping(true);
    let is_counting = Memo::new(move |_| timer.is_counting());
    Effect::new(move |_| {
        if !is_counting.get() {
            return;
        }
        let interval = start_interval(move || timer.count_down(), SECOND as u64);
        on_cleanup(move || interval.clear());
    });
    Effect::new(move |_| {
        let has_ended = player.has_ended();
        let waits_for_end = timer.choice.get_untracked() == Sleep::AtTrackEnd;
        if has_ended && waits_for_end {
            timer.fall_asleep();
        }
    });
    timer
}

#[component]
pub fn AudioPlayer11() -> impl IntoView {
    let player = use_media_player(options_of(TRACK));
    let timer = use_sleep_timer(player);
    let is_open = RwSignal::new(false);
    let timer_text = Memo::new(move |_| {
        let track_left = player.duration() - player.position();
        timer_text_of(timer.choice.get(), timer.left.get(), track_left)
    });
    let is_asleep = Memo::new(move |_| {
        let has_slept = timer.is_asleep.get();
        let is_playing = player.is_playing();
        has_slept && !is_playing
    });
    let message = Signal::derive(move || {
        let spoken = is_asleep.get().then_some("Paused by the sleep timer");
        spoken.unwrap_or_default().to_string()
    });
    let trigger_class = cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::Sm),
        "rounded-md tabular-nums",
    ]);
    let option = move |(option, label): (Sleep, &'static str)| {
        let is_chosen = move || option == timer.choice.get();
        view! {
            <button
                type="button"
                class=OPTION
                aria-pressed=move || is_chosen().to_string()
                on:click=move |_| {
                    timer.choose(option);
                    is_open.set(false);
                }
            >
                {label}
                {move || is_chosen().then(|| view! { <CheckIcon class="size-4" /> })}
            </button>
        }
    };
    let options = move || CHOICES.into_iter().map(option).collect_view();
    view! {
        <div class=cn(&[CARD, ROOT])>
            <LiveRegion message=message />
            <AudioPlayer
                player=player
                label="Seven chimneys by Tomas Verrill"
                class="rounded-lg"
            >
                <MediaControls class="flex flex-col gap-2">
                    <div class="flex items-center gap-3">
                        <CoverArt cover=TRACK.cover class="size-12" />
                        <TrackLabel track=TRACK class="flex-1" />
                        <PlayButton player=player />
                    </div>
                    <MediaSeekBar player=player label="Seek in Seven chimneys" />
                </MediaControls>
            </AudioPlayer>
            <div class="mt-1 flex items-center justify-between">
                <MediaClock player=player />
                <Popover
                    open=is_open
                    on_open_change=move |(next, _): (bool, OpenChangeReason)| is_open.set(next)
                >
                    <PopoverTrigger
                        class=trigger_class
                        attr:aria-label=move || timer_label_of(timer.choice.get(), &timer_text.get())
                    >
                        <MoonIcon />
                        {move || timer_text.get()}
                    </PopoverTrigger>
                    <PopoverContent align=Align::End class="w-48 p-1">
                        {options()}
                    </PopoverContent>
                </Popover>
            </div>
            <Show when=move || is_asleep.get()>
                <div class=ASLEEP>
                    "Paused by the sleep timer"
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        class="rounded-md"
                        on_click=move |_: ev::MouseEvent| timer.extend()
                    >
                        "Play 15 more minutes"
                    </Button>
                </div>
            </Show>
        </div>
    }
}
