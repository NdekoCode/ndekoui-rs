use super::parts::scene::{Scene, SceneKind};
use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    MediaOptions, MediaPlayer, MediaSeekBar, PlayButton, TICK_MS, VolumeControl, use_media_player,
};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::video_player::{
    FullscreenButton, VideoControls, VideoPlayer, VideoStage,
};
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_interval;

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
    let edge = player.duration.get_untracked();
    player.seek(live_position_of(edge));
    player.play();
}

fn extend_broadcast(player: MediaPlayer) {
    let edge = player.duration.get_untracked() + TICK_MS as f64;
    let position = player.position.get_untracked();
    let has_ended = player.has_ended.get_untracked();
    player.duration.set(edge);
    player.buffered.set(edge);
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
pub fn VideoPlayer09() -> impl IntoView {
    let start = live_position_of(RECORDED);
    let options = MediaOptions::simulated(RECORDED).starting_at(start);
    let player = use_media_player(options);
    Effect::new(move |_| {
        let timer = start_interval(move || extend_broadcast(player), TICK_MS);
        on_cleanup(move || timer.clear());
    });
    let is_live = Memo::new(move |_| is_near_live(player.position(), player.duration()));
    let variant = Signal::derive(move || status_variant_of(is_live.get()));
    let behind = move || behind_words_of(player.position(), player.duration());
    view! {
        <VideoPlayer player=player label="Harbour camera, live" class="max-w-3xl">
            <VideoStage player=player>
                <Scene kind=SceneKind::Harbour time=player.position />
            </VideoStage>
            <div class=STATUS>
                <Badge variant=variant>{move || status_words_of(is_live.get())}</Badge>
                <span class="truncate font-medium [text-shadow:0_1px_2px_rgb(0_0_0/0.6)]">
                    "Harbour camera"
                </span>
            </div>
            <VideoControls player=player>
                <MediaSeekBar player=player label="Seek in the broadcast" />
                <div class="flex items-center gap-1">
                    <PlayButton player=player variant=ButtonVariant::Ghost />
                    <VolumeControl player=player class="@max-md:[&>div]:hidden" />
                    <Show when=move || !is_live.get()>
                        <span class="text-foreground ms-3 text-xs tabular-nums">
                            {behind}
                        </span>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Secondary
                            size=ButtonSize::Sm
                            class="rounded-md"
                            on_click=move |_: ev::MouseEvent| go_live(player)
                        >
                            "Go back to live"
                        </Button>
                    </Show>
                    <FullscreenButton player=player class="ms-auto" />
                </div>
            </VideoControls>
        </VideoPlayer>
    }
}
