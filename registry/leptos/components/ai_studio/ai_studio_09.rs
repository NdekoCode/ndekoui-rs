use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{AudioLinesIcon, PauseIcon, PlayIcon};

use crate::components::lib::words::{count_of, words_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::label::Label;
use crate::components::ui::level_bars::LevelBars;
use crate::components::ui::slider::Slider;
use crate::components::ui::spinner::Spinner;
use crate::components::ui::textarea::Textarea;

use super::parts::panel::{HINT, Meter, PICK, PanelCard, WELL, use_delay, use_steps};

const MAX_LETTERS: usize = 280;

const MAKE_MS: u64 = 1_000;

const TICK_MS: u64 = 100;

const BASE_WORD_MS: f64 = 380.0;

const START_TEXT: &str = "Good morning. The museum opens at ten, and the garden is free all day. Please leave large bags at the front desk.";

struct Voice {
    name: &'static str,
    character: &'static str,
    pace: f64,
}

static VOICES: [Voice; 4] = [
    Voice {
        name: "Marlow",
        character: "Low and steady, for guides",
        pace: 1.1,
    },
    Voice {
        name: "Ottilie",
        character: "Warm and close, for stories",
        pace: 1.0,
    },
    Voice {
        name: "Finch",
        character: "Bright and quick, for notices",
        pace: 0.85,
    },
    Voice {
        name: "Sorrel",
        character: "Soft and slow, for calm apps",
        pace: 1.25,
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Empty,
    Making,
    Ready,
}

fn word_ms_of(voice: usize, speed: f64) -> f64 {
    let paced = BASE_WORD_MS * VOICES[voice].pace;
    paced / speed
}

fn length_ms_of(text: &str, voice: usize, speed: f64) -> f64 {
    let count = words_of(text).len() as f64;
    count * word_ms_of(voice, speed)
}

fn clock_of(milliseconds: f64) -> String {
    let total = (milliseconds / 1_000.0).round() as u64;
    let minutes = total / 60;
    let seconds = total % 60;
    format!("{minutes}:{seconds:02}")
}

fn spoken_index(elapsed: f64, voice: usize, speed: f64) -> usize {
    let index = elapsed / word_ms_of(voice, speed);
    index as usize
}

fn percent_of(elapsed: f64, length: f64) -> f64 {
    if length <= 0.0 {
        return 0.0;
    }
    let share = elapsed / length;
    share * 100.0
}

fn voice_class_of(is_picked: bool) -> String {
    let base = "flex items-center gap-2.5 p-2";
    if is_picked {
        return cn(&[PICK, base, "bg-primary/[0.08]"]);
    }
    cn(&[PICK, base, "hover:bg-foreground/[0.04]"])
}

fn word_class_of(index: usize, spoken: usize, has_started: bool) -> &'static str {
    let is_current = has_started && index == spoken;
    if is_current {
        return "bg-primary/15 rounded-sm transition-colors duration-150";
    }
    let is_ahead = has_started && index > spoken;
    if is_ahead {
        return "text-muted-foreground transition-colors duration-150";
    }
    "transition-colors duration-150"
}

fn letters_line_of(count: usize) -> String {
    if count > MAX_LETTERS {
        let extra = count_of(count - MAX_LETTERS, "letter", None);
        return format!("{extra} too many");
    }
    format!("{count} of {MAX_LETTERS} letters")
}

fn letters_class_of(count: usize) -> &'static str {
    if count > MAX_LETTERS {
        return "text-destructive-ink text-xs tabular-nums";
    }
    "text-muted-foreground text-xs tabular-nums"
}

fn play_label_of(is_playing: bool) -> &'static str {
    if is_playing {
        return "Pause the reading";
    }
    "Play the reading"
}

#[component]
pub fn AiStudio09() -> impl IntoView {
    let text = RwSignal::new(START_TEXT.to_string());
    let voice = RwSignal::new(1_usize);
    let speed = RwSignal::new(1.0);
    let stage = RwSignal::new(Stage::Empty);
    let is_making = RwSignal::new(false);
    let is_playing = RwSignal::new(false);
    let elapsed = RwSignal::new(0.0);
    let letters = move || text.with(|current| current.chars().count());
    let length = move || text.with(|current| length_ms_of(current, voice.get(), speed.get()));
    let cannot_make = Signal::derive(move || {
        let count = letters();
        let is_empty = count == 0;
        let is_too_long = count > MAX_LETTERS;
        is_empty || is_too_long
    });
    let spoken = Memo::new(move |_| spoken_index(elapsed.get(), voice.get(), speed.get()));
    let has_started = Memo::new(move |_| elapsed.get() > 0.0);

    use_delay(is_making, MAKE_MS, move || {
        is_making.set(false);
        stage.set(Stage::Ready);
        elapsed.set(0.0);
        is_playing.set(true);
    });
    use_steps(is_playing, TICK_MS, move || {
        let next = elapsed.get_untracked() + TICK_MS as f64;
        let end = untrack(length);
        if next >= end {
            is_playing.set(false);
            elapsed.set(0.0);
            return;
        }
        elapsed.set(next);
    });

    let forget = move || {
        stage.set(Stage::Empty);
        is_making.set(false);
        is_playing.set(false);
        elapsed.set(0.0);
    };
    let make = move |_: ev::MouseEvent| {
        stage.set(Stage::Making);
        is_playing.set(false);
        is_making.set(true);
    };
    let change_text = move |next: String| {
        text.set(next);
        forget();
    };
    let change_speed = move |next: Vec<f64>| {
        speed.set(next[0]);
        forget();
    };
    let toggle_play = move |_: ev::MouseEvent| is_playing.update(|playing| *playing = !*playing);
    let speed_value = Signal::derive(move || vec![speed.get()]);
    let progress = Signal::derive(move || percent_of(elapsed.get(), length()));
    let voices = VOICES.iter().enumerate().map(move |(index, option)| {
        let is_picked = move || voice.get() == index;
        let choose = move |_| {
            voice.set(index);
            forget();
        };
        view! {
            <button
                type="button"
                aria-pressed=move || is_picked().to_string()
                class=move || voice_class_of(is_picked())
                on:click=choose
            >
                <Avatar seed=option.name class="size-8" />
                <span class="min-w-0 text-[13px]">
                    <span class="block font-medium">{option.name}</span>
                    <span class="text-muted-foreground block text-xs">{option.character}</span>
                </span>
            </button>
        }
    });
    let words = move || {
        let words = text.with(|current| words_of(current));
        let spans = words.into_iter().enumerate().map(move |(index, word)| {
            let class = move || word_class_of(index, spoken.get(), has_started.get());
            view! {
                <span class=class>{word}</span>
                " "
            }
        });
        spans.collect_view()
    };
    let player = move || match stage.get() {
        Stage::Empty => view! {
            <div class="flex flex-wrap items-center justify-between gap-3">
                <p class=HINT>
                    {move || format!("The reading lasts about {}.", clock_of(length()))}
                </p>
                <Button disabled=cannot_make on_click=make>
                    <AudioLinesIcon />
                    "Make the reading"
                </Button>
            </div>
        }
        .into_any(),
        Stage::Making => view! {
            <div role="status" class="flex items-center justify-center gap-2 text-[13px]">
                <Spinner label="Making the reading" />
                {move || format!("{} is reading the text", VOICES[voice.get()].name)}
            </div>
        }
        .into_any(),
        Stage::Ready => view! {
            <div class="flex items-center gap-3">
                <Button
                    size=ButtonSize::Icon
                    class="rounded-full"
                    attr:aria-label=move || play_label_of(is_playing.get())
                    on_click=toggle_play
                >
                    <Show when=move || is_playing.get() fallback=|| view! { <PlayIcon /> }>
                        <PauseIcon />
                    </Show>
                </Button>
                <Meter value=progress label="Reading progress" />
                <LevelBars
                    is_active=is_playing
                    count=5
                    class="h-4 gap-[2px]"
                    bar_class="w-[2px]"
                />
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {move || format!("{} of {}", clock_of(elapsed.get()), clock_of(length()))}
                </span>
            </div>
            <p class="text-[13px] leading-relaxed text-pretty">{words}</p>
        }
        .into_any(),
    };

    view! {
        <PanelCard
            class="max-w-2xl"
            title="Read a text aloud"
            note="Simulated reading: the words light up in time, no sound is played."
        >
            <div class="grid gap-4 sm:grid-cols-[minmax(0,1fr)_14rem]">
                <div class="flex min-w-0 flex-col gap-2">
                    <Label class="flex-col items-stretch gap-1.5">
                        "Text"
                        <Textarea
                            value=text
                            class="min-h-32 font-normal"
                            attr:placeholder="Write what the voice should say"
                            on_value_change=change_text
                        />
                    </Label>
                    <span class=move || letters_class_of(letters())>
                        {move || letters_line_of(letters())}
                    </span>
                    <div class="flex flex-col gap-2.5 pt-1">
                        <div class="flex justify-between text-[13px]">
                            <span>"Speed"</span>
                            <span class="tabular-nums">
                                {move || format!("{:.1}x", speed.get())}
                            </span>
                        </div>
                        <Slider
                            value=speed_value
                            min=0.6
                            max=1.6
                            step=0.1
                            thumb_labels=vec!["Reading speed".to_string()]
                            on_value_change=change_speed
                        />
                    </div>
                </div>
                <div role="group" aria-label="Voice" class="flex flex-col gap-0.5">
                    {voices.collect_view()}
                </div>
            </div>
            <div class=cn(
                &[WELL, "flex min-h-24 flex-col justify-center gap-3 p-3"],
            )>{player}</div>
        </PanelCard>
    }
}
