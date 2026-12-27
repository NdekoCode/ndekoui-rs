use super::parts::recorder::{MicState, use_recorder};
use super::parts::tracks::CARD;
use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    AudioPlayer, MediaClock, MediaControls, MediaOptions, PlayButton, TICK_MS, use_media_player,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::level_bars::LevelBars;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::waveform::Waveform;
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::icons::{CircleCheckIcon, MicIcon, PauseIcon, StopIcon, Trash2Icon};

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
pub fn AudioPlayer10() -> impl IntoView {
    let player = use_media_player(MediaOptions::default());
    let step = RwSignal::new(Step::Idle);
    let elapsed = RwSignal::new(0.0_f64);
    let samples = RwSignal::new(Vec::<f64>::new());
    let recorder = use_recorder();
    let finish = move || recorder.finish();
    let start = move || recorder.start();
    Effect::new(move |_| {
        if recorder.state.get() == MicState::On {
            elapsed.set(0.0);
            samples.set(Vec::new());
            step.set(Step::Recording);
        }
    });
    Effect::new(move |_| {
        if let Some(sound) = recorder.recording.get() {
            let length = elapsed.get_untracked();
            player.load(MediaOptions::source(sound).or_silent(length));
            step.set(Step::Review);
        }
    });
    let pause = move || {
        recorder.pause();
        step.set(Step::Paused);
    };
    let resume = move || {
        recorder.resume();
        step.set(Step::Recording);
    };
    let discard = move || {
        player.pause();
        recorder.discard();
        step.set(Step::Idle);
    };
    let save = move || {
        player.pause();
        step.set(Step::Saved);
    };
    let capture = move || {
        let next = elapsed.get_untracked() + TICK_MS as f64;
        elapsed.set(next);
        samples.update(|samples| samples.push(recorder.level()));
        if next >= LIMIT {
            finish();
        }
    };
    Effect::new(move |_| {
        if step.get() != Step::Recording {
            return;
        }
        let timer = start_interval(capture, TICK_MS);
        on_cleanup(move || timer.clear());
    });
    let level = Callback::new(move |_: ()| {
        samples.with_untracked(|samples| samples.last().copied().unwrap_or_default())
    });
    let is_recording = Signal::derive(move || step.get() == Step::Recording);
    let shown_step = Memo::new(move |_| step.get());
    let is_capture_shown = Memo::new(move |_| is_capturing(step.get()));
    let shown_samples = Signal::derive(move || samples.with(|samples| fitted_samples(samples)));
    let announcement = Signal::derive(move || announcement_of(step.get()).to_string());
    let pause_or_resume = move || {
        if is_recording.get() {
            return view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    on_click=move |_: ev::MouseEvent| pause()
                >
                    <PauseIcon />
                    "Pause"
                </Button>
            }
            .into_any();
        }
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                on_click=move |_: ev::MouseEvent| resume()
            >
                <MicIcon />
                "Resume"
            </Button>
        }
        .into_any()
    };
    view! {
        <div class=cn(&[CARD, ROOT])>
            <LiveRegion message=announcement />
            <Show when=move || shown_step.get() == Step::Idle>
                <div class=STEP>
                    <Button
                        r#type="button"
                        size=ButtonSize::IconLg
                        class=RECORD
                        on_click=move |_: ev::MouseEvent| start()
                        attr:aria-label="Start recording"
                        attr:title="Start recording"
                    >
                        <MicIcon />
                    </Button>
                    <p role="status" class="text-muted-foreground max-w-56 text-center text-xs">
                        {move || hint_of(recorder.state.get())}
                    </p>
                </div>
            </Show>
            <Show when=move || is_capture_shown.get()>
                <div class=STEP>
                    <LevelBars
                        is_active=is_recording
                        level=level
                        count=METER_BARS
                        class="h-10"
                    />
                    <p class="text-sm font-medium tabular-nums">
                        {move || format_clock(elapsed.get())}
                        <span class="text-muted-foreground font-normal">
                            " of " {format_clock(LIMIT)}
                        </span>
                    </p>
                    <div class="flex items-center gap-2">
                        {pause_or_resume}
                        <Button r#type="button" on_click=move |_: ev::MouseEvent| finish()>
                            <StopIcon />
                            "Finish recording"
                        </Button>
                    </div>
                </div>
            </Show>
            <Show when=move || shown_step.get() == Step::Review>
                <AudioPlayer player=player label="Your recording" class="rounded-lg">
                    <MediaControls class="flex min-h-28 flex-col justify-center gap-3">
                        <div class="flex items-center gap-3">
                            <PlayButton player=player />
                            <Waveform
                                samples=shown_samples
                                position=player.position
                                duration=player.duration
                                on_seek=move |target: f64| player.seek(target)
                                label="Seek in your recording"
                            />
                        </div>
                        <div class="flex items-center gap-2">
                            <MediaClock player=player class="me-auto" />
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Ghost
                                on_click=move |_: ev::MouseEvent| discard()
                            >
                                <Trash2Icon />
                                "Delete"
                            </Button>
                            <Button r#type="button" on_click=move |_: ev::MouseEvent| save()>
                                "Save recording"
                            </Button>
                        </div>
                    </MediaControls>
                </AudioPlayer>
            </Show>
            <Show when=move || shown_step.get() == Step::Saved>
                <div class=STEP>
                    <CircleCheckIcon class="text-success-foreground size-6" />
                    <p class="text-sm font-medium tabular-nums">
                        "Recording saved, " {move || format_clock(elapsed.get())}
                    </p>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        on_click=move |_: ev::MouseEvent| discard()
                    >
                        "Record another"
                    </Button>
                </div>
            </Show>
        </div>
    }
}
