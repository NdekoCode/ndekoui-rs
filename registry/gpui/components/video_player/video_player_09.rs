use ndekoui_gpui::effect::start_interval;
use ndekoui_gpui::prelude::*;

use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    MediaOptions, MediaPlayer, MediaSeekBar, PlayButton, TICK_MS, VolumeControl, use_media_player,
};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::video_player::{
    FullscreenButton, VideoControls, VideoPlayer, VideoStage,
};

use super::parts::scene::{Scene, SceneKind};

const RECORDED: f64 = 150_000.0;

const DELAY: f64 = 2_000.0;

const NEAR: f64 = 4_000.0;

fn status_look() -> Look {
    Look::new()
        .absolute()
        .left_3()
        .top_3()
        .z(10)
        .flex()
        .items_center()
        .gap_2()
        .text_xs()
        .line_height(rems(1.0))
        .text_color(white())
}

fn live_position_of(edge: f64) -> f64 {
    edge - DELAY
}

fn is_near_live(position: f64, edge: f64) -> bool {
    let behind = edge - position;
    behind <= NEAR
}

fn status_words_of(is_live: bool) -> &'static str {
    if is_live {
        return "Live";
    }
    "Behind live"
}

fn status_variant_of(is_live: bool) -> BadgeVariant {
    if is_live {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn behind_words_of(position: f64, edge: f64) -> String {
    let clock = format_clock(edge - position);
    format!("{clock} behind")
}

fn go_live(player: MediaPlayer) {
    let edge = *player.duration.peek();
    player.seek(live_position_of(edge));
    player.play();
}

fn extend_broadcast(player: MediaPlayer) {
    let duration = player.duration;
    let buffered = player.buffered;
    let edge = *duration.peek() + TICK_MS as f64;
    let position = *player.position.peek();
    let has_ended = *player.has_ended.peek();
    duration.set(edge);
    buffered.set(edge);
    if has_ended {
        go_live(player);
        return;
    }
    let is_ahead = position > live_position_of(edge);
    if is_ahead {
        player.seek(live_position_of(edge));
    }
}

pub struct VideoPlayer09 {
    key: Key,
}

component!(VideoPlayer09);
ndekoui_gpui::default_new!(VideoPlayer09);

#[allow(dead_code)]
impl VideoPlayer09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for VideoPlayer09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let start = live_position_of(RECORDED);
        let options = MediaOptions::simulated(RECORDED).starting_at(start);
        let player = use_media_player(window, cx, options);
        use_effect(window, cx, {
            let player = player.clone();
            move || {
                start_interval(
                    {
                        let player = player.clone();
                        move || extend_broadcast(player)
                    },
                    TICK_MS,
                );
            }
        });
        let is_live = is_near_live(player.position(), player.duration());
        VideoPlayer::new()
            .look(Look::new().max_w(rems(48.0)))
            .player(player)
            .label("Harbour camera, live")
            .child(
                VideoStage::new()
                    .player(player)
                    .child(Scene::new(SceneKind::Harbour).time(player.position())),
            )
            .child(
                div()
                    .look(status_look())
                    .child(
                        Badge::new()
                            .variant(status_variant_of(is_live))
                            .child(status_words_of(is_live)),
                    )
                    .child(
                        div()
                            .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                            .child("Harbour camera"),
                    ),
            )
            .child(
                VideoControls::new()
                    .player(player)
                    .child(
                        MediaSeekBar::new()
                            .player(player)
                            .label("Seek in the broadcast"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .child(
                                PlayButton::new()
                                    .player(player)
                                    .variant(ButtonVariant::Ghost),
                            )
                            .child(
                                VolumeControl::new()
                                    .slider_look(
                                        Look::new()
                                            .below_container(px(448.0), |look| look.hidden()),
                                    )
                                    .player(player),
                            )
                            .when(!is_live, |parent| {
                                parent
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .using(|look, _| {
                                                        look.text_color(theme().foreground)
                                                    })
                                                    .ml_3()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(behind_words_of(
                                                player.position(),
                                                player.duration(),
                                            )),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().rounded(theme().radius_md))
                                            .r#type("button")
                                            .variant(ButtonVariant::Secondary)
                                            .size(ButtonSize::Sm)
                                            .on_click({
                                                let player = player.clone();
                                                move |_| go_live(player)
                                            })
                                            .child("Go back to live"),
                                    )
                            })
                            .child(
                                FullscreenButton::new()
                                    .look(Look::new().ml_auto())
                                    .player(player),
                            ),
                    ),
            )
    }
}
