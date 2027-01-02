use gpui::Role;
use ndekoui_gpui::icons::{CircleCheckIcon, RotateCcwIcon, ScissorsIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::media_clock::{format_clock, spoken_clock_of};
use crate::components::ui::audio_player::{MediaOptions, PlayButton, use_media_player};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::media_scrubber::share_of;
use crate::components::ui::slider::Slider;
use crate::components::ui::video_player::{VideoPlayer, VideoStage};

use super::parts::control_row::card_look;
use super::parts::scene::{Scene, SceneKind};

const DURATION: f64 = 48_000.0;

const STEP: f64 = 500.0;

const LARGE_STEP: f64 = 5_000.0;

const SHORTEST: f64 = 4.0;

const FRAME_COUNT: usize = 8;

const WHOLE: (f64, f64) = (0.0, DURATION);

const FIRST_CUT: (f64, f64) = (8_000.0, 30_000.0);

fn root_look() -> Look {
    Look::new().w_full().max_w(rems(42.0)).p_3()
}

fn strip_look() -> Look {
    Look::new().relative().mx_2().mt_3().h(rems(3.5))
}

fn frames_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .absolute()
        .inset_0()
        .flex()
        .overflow_hidden()
        .rounded(theme().radius_md)
}

fn shade_look() -> Look {
    Look::new()
        .bg(theme().background.opacity(0.75))
        .absolute()
        .top_0()
        .bottom_0()
}

fn kept_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().primary)
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .rounded(theme().radius_md)
}

fn playhead_look() -> Look {
    Look::new()
        .bg(theme().foreground)
        .pointer_events_none()
        .absolute()
        .top_neg_1()
        .bottom_neg_1()
        .w_0p5()
        .translate_x(relative(-0.5))
        .rounded_full()
}

fn handles_look() -> Look {
    Look::new().absolute().inset_0().flex().items_center()
}

fn bare_slider_look() -> Look {
    Look::new().descendants("div", |look| {
        look.descendants("div", |look| {
            look.bg(transparent_black()).descendants("div", |look| {
                look.first(|look| look.bg(transparent_black()))
            })
        })
    })
}

fn handle_look() -> Look {
    Look::new()
        .h(rems(3.5))
        .w_2p5()
        .cursor_ew_resize()
        .rounded(theme().radius_sm)
}

fn frame_time_of(index: usize) -> f64 {
    let share = index as f64 / FRAME_COUNT as f64;
    share * DURATION
}

fn percent_of(time: f64) -> f64 {
    share_of(time, DURATION) * 100.0
}

fn span_style_of(start: f64, end: f64) -> Look {
    let left = percent_of(start);
    let right = 100.0 - percent_of(end);
    Look::new()
        .left(relative(left as f32 / 100.0))
        .right(relative(right as f32 / 100.0))
}

fn point_style_of(time: f64) -> Look {
    let left = percent_of(time);
    Look::new().left(relative(left as f32 / 100.0))
}

fn cut_of(values: &[f64]) -> Option<(f64, f64)> {
    let start = values.first().copied()?;
    let end = values.last().copied()?;
    Some((start, end))
}

fn cut_words_of(cut: (f64, f64)) -> String {
    let (start, end) = cut;
    let length = format_clock(end - start);
    let from = format_clock(start);
    let to = format_clock(end);
    format!("{length} kept, {from} to {to}")
}

fn changed_edge_of(before: (f64, f64), after: (f64, f64)) -> f64 {
    let has_moved_start = before.0 != after.0;
    if has_moved_start {
        return after.0;
    }
    after.1
}

pub struct VideoPlayer07 {
    key: Key,
}

component!(VideoPlayer07);
ndekoui_gpui::default_new!(VideoPlayer07);

#[allow(dead_code)]
impl VideoPlayer07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for VideoPlayer07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = MediaOptions::simulated(DURATION).starting_at(FIRST_CUT.0);
        let player = use_media_player(window, cx, options);
        let cut = use_signal(window, cx, || FIRST_CUT);
        let is_saved = use_signal(window, cx, || false);
        let (start, end) = cut();
        use_effect(window, cx, {
            let cut = cut.clone();
            let player = player.clone();
            move || {
                let position = player.position();
                let is_playing = player.is_playing();
                let (start, end) = cut();
                let is_before = position < start;
                let is_past = position >= end;
                let is_outside = is_before || is_past;
                if is_playing && is_outside {
                    player.seek(start);
                }
            }
        });
        let change_cut = {
            let cut = cut.clone();
            let is_saved = is_saved.clone();
            let player = player.clone();
            move |values: Vec<f64>| {
                let Some(next) = cut_of(&values) else {
                    return;
                };
                let edge = changed_edge_of(cut(), next);
                cut.set(next);
                is_saved.set(false);
                player.pause();
                player.seek(edge);
            }
        };
        let reset = {
            let cut = cut.clone();
            let is_saved = is_saved.clone();
            let player = player.clone();
            move |_| {
                cut.set(WHOLE);
                is_saved.set(false);
                player.seek(0.0);
            }
        };
        let save = {
            let is_saved = is_saved.clone();
            let player = player.clone();
            move |_| {
                player.pause();
                is_saved.set(true);
            }
        };
        let speak_edge = use_callback(window, cx, move |(_, value, _): (String, f64, usize)| {
            spoken_clock_of(value)
        });
        div()
            .look(cn([card_look(), root_look()]))
            .child(
                VideoPlayer::new()
                    .look(Look::new().rounded(theme().radius_lg))
                    .player(player)
                    .label("Clip to trim")
                    .child(
                        VideoStage::new()
                            .player(player)
                            .child(Scene::new(SceneKind::City).time(player.position())),
                    ),
            )
            .child(
                div()
                    .look(strip_look())
                    .child(
                        div()
                            .look(frames_look())
                            .data("aria-hidden", true)
                            .children((0..FRAME_COUNT).map(|index| {
                                div()
                                    .id(index)
                                    .look(Look::new().min_w_0().flex_1())
                                    .child(Scene::new(SceneKind::City).time(frame_time_of(index)))
                            }))
                            .child(div().look(cn([shade_look(), span_style_of(0.0, start)])))
                            .child(div().look(cn([shade_look(), span_style_of(end, DURATION)]))),
                    )
                    .child(div().look(cn([kept_look(), span_style_of(start, end)])))
                    .child(div().look(cn([playhead_look(), point_style_of(player.position())])))
                    .child(
                        div().look(handles_look()).child(
                            Slider::new()
                                .look(bare_slider_look())
                                .max(DURATION)
                                .step(STEP)
                                .large_step(LARGE_STEP)
                                .min_steps_between_values(SHORTEST)
                                .value(vec![start, end])
                                .on_value_change(change_cut)
                                .thumb_labels(vec![
                                    "Start of the clip".to_string(),
                                    "End of the clip".to_string(),
                                ])
                                .thumb_look(handle_look())
                                .get_aria_value_text(Callback::new(move |event| {
                                    speak_edge.call(event)
                                })),
                        ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2().pt_3())
                    .child(
                        PlayButton::new()
                            .player(player)
                            .variant(ButtonVariant::Ghost),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_40()
                                    .flex_1()
                                    .text_size(px(13.0))
                                    .tabular(),
                            )
                            .child(cut_words_of(cut())),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .disabled(cut() == WHOLE)
                            .on_click(reset)
                            .child(RotateCcwIcon::new())
                            .child("Keep everything"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .disabled(is_saved())
                            .on_click(save)
                            .child(ScissorsIcon::new())
                            .child("Trim clip"),
                    ),
            )
            .child(
                div()
                    .look(Look::new())
                    .role(Role::Status)
                    .when(is_saved(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().success_foreground)
                                        .bg(theme().success.opacity(0.1))
                                        .mt_3()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .rounded(theme().radius_md)
                                        .px_3()
                                        .py_2()
                                        .text_size(px(13.0))
                                        .transition(Moves::OPACITY, 200, Curve::Default)
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .child(CircleCheckIcon::new().look(Look::new().size_4()))
                                .child("Clip trimmed. Move a handle to change it"),
                        )
                    }),
            )
    }
}
