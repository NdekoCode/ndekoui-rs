use self::parts::recorder::{MicState, use_recorder};
use self::parts::tracks::CARD;
use crate::components::media_clock::format_clock;
use crate::components::audio_player::{
    AudioPlayer, MediaClock, MediaControls, MediaOptions, PlayButton, TICK_MS, use_media_player,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::level_bars::LevelBars;
use crate::components::live_region::LiveRegion;
use crate::components::waveform::Waveform;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::icons::{CircleCheckIcon, MicIcon, PauseIcon, StopIcon, Trash2Icon};

const LIMIT: f64 = 60_000.0;

const BAR_COUNT: usize = 56;

const METER_BARS: u32 = 32;

const ROOT: &str = "flex w-full max-w-sm flex-col gap-4 p-4";

const STEP: &str = "flex min-h-28 flex-col items-center justify-center gap-3 transition-opacity duration-200 starting:opacity-0";

const RECORD: &str = "size-12 [&_svg:not([class*='size-'])]:size-5";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Idle,
    Recording,
    Paused,
    Review,
    Saved,
}

fn announcement_of(step: Step) -> &'static str {
    match step {
        Step::Idle => "",
        Step::Recording => "Recording",
        Step::Paused => "Recording paused",
        Step::Review => "Recording ready to play",
        Step::Saved => "Recording saved",
    }
}

fn hint_of(state: MicState) -> &'static str {
    match state {
        MicState::Asking => "Allow the microphone to start",
        MicState::Blocked => "The microphone is blocked. Allow it in your browser, then try again.",
        MicState::Off | MicState::On => "Up to one minute",
    }
}

fn is_capturing(step: Step) -> bool {
    matches!(step, Step::Recording | Step::Paused)
}

fn peak_of(samples: &[f64]) -> f64 {
    samples.iter().copied().fold(0.0, f64::max)
}

fn fitted_samples(samples: &[f64]) -> Vec<f64> {
    let count = samples.len();
    if count <= BAR_COUNT {
        return samples.to_vec();
    }
    let size = count.div_ceil(BAR_COUNT);
    samples.chunks(size).map(peak_of).collect()
}

#[component]
pub fn AudioPlayer10() -> Element {
    let player = use_media_player(MediaOptions::default());
    let mut step = use_signal(|| Step::Idle);
    let mut elapsed = use_signal(|| 0.0_f64);
    let mut samples = use_signal(Vec::<f64>::new);
    let recorder = use_recorder();
    let finish = move || recorder.finish();
    let start = move || recorder.start();
    let mic_state = use_memo(move || *recorder.state.read());
    use_effect(move || {
        if mic_state() == MicState::On {
            elapsed.set(0.0);
            samples.set(Vec::new());
            step.set(Step::Recording);
        }
    });
    use_effect(move || {
        let sound = recorder.recording.read().clone();
        if let Some(sound) = sound {
            let length = *elapsed.peek();
            player.load(MediaOptions::source(sound).or_silent(length));
            step.set(Step::Review);
        }
    });
    let mut pause = move || {
        recorder.pause();
        step.set(Step::Paused);
    };
    let mut resume = move || {
        recorder.resume();
        step.set(Step::Recording);
    };
    let mut discard = move || {
        player.pause();
        recorder.discard();
        step.set(Step::Idle);
    };
    let mut save = move || {
        player.pause();
        step.set(Step::Saved);
    };
    let capture = move || {
        let next = *elapsed.peek() + TICK_MS as f64;
        elapsed.set(next);
        samples.write().push(recorder.level());
        if next >= LIMIT {
            finish();
        }
    };
    use_cleanup_effect(move || {
        if step() != Step::Recording {
            return;
        }
        let timer = start_interval(capture, TICK_MS);
        on_cleanup(move || timer.clear());
    });
    let level = use_callback(move |_: ()| samples.peek().last().copied().unwrap_or_default());
    let is_recording = step() == Step::Recording;
    rsx! {
        div { class: cn(&[CARD, ROOT]),
            LiveRegion { message: announcement_of(step()) }
            if step() == Step::Idle {
                div { class: STEP,
                    Button {
                        r#type: "button",
                        size: ButtonSize::IconLg,
                        class: RECORD,
                        "aria-label": "Start recording",
                        title: "Start recording",
                        onclick: move |_| start(),
                        MicIcon {}
                    }
                    p { role: "status", class: "text-muted-foreground max-w-56 text-center text-xs",
                        {hint_of(mic_state())}
                    }
                }
            }
            if is_capturing(step()) {
                div { class: STEP,
                    LevelBars {
                        is_active: is_recording,
                        level,
                        count: METER_BARS,
                        class: "h-10",
                    }
                    p { class: "text-sm font-medium tabular-nums",
                        {format_clock(elapsed())}
                        span { class: "text-muted-foreground font-normal",
                            " of "
                            {format_clock(LIMIT)}
                        }
                    }
                    div { class: "flex items-center gap-2",
                        if is_recording {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                onclick: move |_| pause(),
                                PauseIcon {}
                                "Pause"
                            }
                        } else {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                onclick: move |_| resume(),
                                MicIcon {}
                                "Resume"
                            }
                        }
                        Button { r#type: "button", onclick: move |_| finish(),
                            StopIcon {}
                            "Finish recording"
                        }
                    }
                }
            }
            if step() == Step::Review {
                AudioPlayer { player, label: "Your recording", class: "rounded-lg",
                    MediaControls { class: "flex min-h-28 flex-col justify-center gap-3",
                        div { class: "flex items-center gap-3",
                            PlayButton { player }
                            Waveform {
                                samples: fitted_samples(&samples.read()),
                                position: player.position(),
                                duration: player.duration(),
                                on_seek: move |target| player.seek(target),
                                label: "Seek in your recording",
                            }
                        }
                        div { class: "flex items-center gap-2",
                            MediaClock { player, class: "me-auto" }
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                onclick: move |_| discard(),
                                Trash2Icon {}
                                "Delete"
                            }
                            Button { r#type: "button", onclick: move |_| save(), "Save recording" }
                        }
                    }
                }
            }
            if step() == Step::Saved {
                div { class: STEP,
                    CircleCheckIcon { class: "text-success-foreground size-6" }
                    p { class: "text-sm font-medium tabular-nums",
                        "Recording saved, "
                        {format_clock(elapsed())}
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        onclick: move |_| discard(),
                        "Record another"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
