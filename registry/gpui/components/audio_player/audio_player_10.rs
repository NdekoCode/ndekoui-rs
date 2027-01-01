use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CircleCheckIcon, MicIcon, PauseIcon, StopIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    AudioPlayer, MediaClock, MediaControls, MediaOptions, PlayButton, TICK_MS, use_media_player,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::level_bars::LevelBars;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::waveform::Waveform;

use super::parts::recorder::{MicState, use_recorder};
use super::parts::tracks::card_look;

const LIMIT: f64 = 60_000.0;

const BAR_COUNT: usize = 56;

const METER_BARS: u32 = 32;

fn root_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .max_w_96()
        .flex_col()
        .gap_4()
        .p_4()
}

fn step_look() -> Look {
    Look::new()
        .flex()
        .min_h(rems(7.0))
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn record_look() -> Look {
    Look::new().size_12().svg_default(|look| look.size_5())
}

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
        MicState::Blocked => "The microphone is blocked. Allow it in the settings, then try again.",
        MicState::Off | MicState::On => "Up to one minute, with a simulated microphone",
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

pub struct AudioPlayer10 {
    key: Key,
}

component!(AudioPlayer10);
ndekoui_gpui::default_new!(AudioPlayer10);

#[allow(dead_code)]
impl AudioPlayer10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AudioPlayer10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, MediaOptions::default());
        let step = use_signal(window, cx, || Step::Idle);
        let elapsed = use_signal(window, cx, || 0.0_f64);
        let samples = use_signal(window, cx, Vec::<f64>::new);
        let recorder = use_recorder(window, cx);
        let finish = move || recorder.finish();
        let start = move || recorder.start();
        let mic_state = use_memo(window, cx, move || *recorder.state.read());
        use_effect(window, cx, move || {
            if mic_state() == MicState::On {
                elapsed.set(0.0);
                samples.set(Vec::new());
                step.set(Step::Recording);
            }
        });
        use_effect(window, cx, move || {
            let is_ready = *recorder.is_ready.read();
            if is_ready {
                let length = *elapsed.peek();
                player.load(MediaOptions::simulated(length));
                step.set(Step::Review);
            }
        });
        let pause = move || {
            step.set(Step::Paused);
        };
        let resume = move || {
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
            let next = *elapsed.peek() + TICK_MS as f64;
            elapsed.set(next);
            samples.write().push(recorder.level());
            if next >= LIMIT {
                finish();
            }
        };
        use_cleanup_effect(window, cx, move || {
            if step() != Step::Recording {
                return;
            }
            let timer = start_interval(capture, TICK_MS);
            on_cleanup(move || timer.clear());
        });
        let level = use_callback(window, cx, move |_: ()| {
            samples.peek().last().copied().unwrap_or_default()
        });
        let is_recording = step() == Step::Recording;
        div()
            .look(cn([card_look(), root_look()]))
            .child(LiveRegion::new().message(announcement_of(step())))
            .when(step() == Step::Idle, |parent| {
                parent.child(
                    div()
                        .look(step_look())
                        .child(
                            Button::new()
                                .look(record_look())
                                .r#type("button")
                                .size(ButtonSize::IconLg)
                                .aria_label("Start recording")
                                .title("Start recording")
                                .on_click(move |_| start())
                                .child(MicIcon::new()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .max_w_56()
                                        .text_center()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .role(Role::Status)
                                .child(hint_of(mic_state())),
                        ),
                )
            })
            .when(is_capturing(step()), |parent| {
                parent.child(
                    div()
                        .look(step_look())
                        .child(
                            LevelBars::new()
                                .look(Look::new().h_10())
                                .is_active(is_recording)
                                .level(move |event| level.call(event))
                                .count(METER_BARS),
                        )
                        .child(
                            html::inline()
                                .look(
                                    Look::new()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM)
                                        .tabular(),
                                )
                                .child(format_clock(elapsed()))
                                .child(
                                    html::inline()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child(" of ")
                                        .child(format_clock(LIMIT)),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_2())
                                .map(|parent| {
                                    if is_recording {
                                        return parent.child(
                                            Button::new()
                                                .r#type("button")
                                                .variant(ButtonVariant::Outline)
                                                .on_click(move |_| pause())
                                                .child(PauseIcon::new())
                                                .child("Pause"),
                                        );
                                    }
                                    parent.child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Outline)
                                            .on_click(move |_| resume())
                                            .child(MicIcon::new())
                                            .child("Resume"),
                                    )
                                })
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .on_click(move |_| finish())
                                        .child(StopIcon::new())
                                        .child("Finish recording"),
                                ),
                        ),
                )
            })
            .when(step() == Step::Review, |parent| {
                parent.child(
                    AudioPlayer::new()
                        .look(Look::new().rounded(theme().radius_lg))
                        .player(player)
                        .label("Your recording")
                        .child(
                            MediaControls::new()
                                .look(
                                    Look::new()
                                        .flex()
                                        .min_h(rems(7.0))
                                        .flex_col()
                                        .justify_center()
                                        .gap_3(),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().items_center().gap_3())
                                        .child(PlayButton::new().player(player))
                                        .child(
                                            Waveform::new()
                                                .samples(fitted_samples(&samples.read()))
                                                .position(player.position())
                                                .duration(player.duration())
                                                .on_seek(move |target| player.seek(target))
                                                .label("Seek in your recording"),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().items_center().gap_2())
                                        .child(
                                            MediaClock::new()
                                                .look(Look::new().mr_auto())
                                                .player(player),
                                        )
                                        .child(
                                            Button::new()
                                                .r#type("button")
                                                .variant(ButtonVariant::Ghost)
                                                .on_click(move |_| discard())
                                                .child(Trash2Icon::new())
                                                .child("Delete"),
                                        )
                                        .child(
                                            Button::new()
                                                .r#type("button")
                                                .on_click(move |_| save())
                                                .child("Save recording"),
                                        ),
                                ),
                        ),
                )
            })
            .when(step() == Step::Saved, |parent| {
                parent.child(
                    div()
                        .look(step_look())
                        .child(
                            CircleCheckIcon::new()
                                .look(Look::new().text_color(theme().success_foreground).size_6()),
                        )
                        .child(
                            html::inline()
                                .look(
                                    Look::new()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM)
                                        .tabular(),
                                )
                                .child("Recording saved, ")
                                .child(format_clock(elapsed())),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| discard())
                                .child("Record another"),
                        ),
                )
            })
    }
}
