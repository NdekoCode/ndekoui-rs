use self::parts::scene::{Scene, SceneKind};
use crate::components::media_clock::format_clock;
use crate::components::audio_player::{
    MediaOptions, MediaPlayer, MediaSeekBar, PlayButton, TICK_MS, VolumeControl, use_media_player,
};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::video_player::{
    FullscreenButton, VideoControls, VideoPlayer, VideoStage,
};
use dioxus::prelude::*;
use ndekoui_dioxus::effect::start_interval;

const RECORDED: f64 = 150_000.0;

const DELAY: f64 = 2_000.0;

const NEAR: f64 = 4_000.0;

const STATUS: &str = "absolute start-3 top-3 z-10 flex items-center gap-2 text-xs text-white";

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
    let mut duration = player.duration;
    let mut buffered = player.buffered;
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

#[component]
pub fn VideoPlayer09() -> Element {
    let start = live_position_of(RECORDED);
    let options = MediaOptions::simulated(RECORDED).starting_at(start);
    let player = use_media_player(options);
    use_effect(move || {
        start_interval(move || extend_broadcast(player), TICK_MS);
    });
    let is_live = is_near_live(player.position(), player.duration());
    rsx! {
        VideoPlayer { player, label: "Harbour camera, live", class: "max-w-3xl",
            VideoStage { player,
                Scene { kind: SceneKind::Harbour, time: player.position() }
            }
            div { class: STATUS,
                Badge { variant: status_variant_of(is_live), {status_words_of(is_live)} }
                span { class: "truncate font-medium [text-shadow:0_1px_2px_rgb(0_0_0/0.6)]",
                    "Harbour camera"
                }
            }
            VideoControls { player,
                MediaSeekBar { player, label: "Seek in the broadcast" }
                div { class: "flex items-center gap-1",
                    PlayButton { player, variant: ButtonVariant::Ghost }
                    VolumeControl { player, class: "@max-md:[&>div]:hidden" }
                    if !is_live {
                        span { class: "text-foreground ms-3 text-xs tabular-nums",
                            {behind_words_of(player.position(), player.duration())}
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            class: "rounded-md",
                            onclick: move |_| go_live(player),
                            "Go back to live"
                        }
                    }
                    FullscreenButton { player, class: "ms-auto" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
