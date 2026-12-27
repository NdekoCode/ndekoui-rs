use self::parts::control_row::CARD;
use self::parts::scene::{Scene, SceneKind};
use crate::components::audio_player::{
    MediaClock, MediaOptions, MediaSeekBar, PlayButton, use_media_player,
};
use crate::components::button::ButtonVariant;
use crate::components::media_scrubber::{presence_mark_of, use_scrub};
use crate::components::video_player::{VideoPlayer, VideoStage};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowLeftRightIcon;

const DURATION: f64 = 52_000.0;

const STEP: f64 = 0.05;

const ROOT: &str = "w-full max-w-2xl p-3";

const CUT: &str = "absolute inset-0";

const EARLY_LOOK: &str = "saturate-50 contrast-75 brightness-110";

const DIVIDER: &str =
    "group/divider absolute inset-0 z-10 cursor-ew-resize touch-none outline-none select-none";

const LINE: &str = "pointer-events-none absolute inset-y-0 w-0.5 -translate-x-1/2 bg-white shadow-[0_0_4px_rgb(0_0_0/0.4)]";

const GRIP: &str = "absolute top-1/2 left-1/2 flex size-8 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-full bg-white text-black shadow-[0_1px_4px_rgb(0_0_0/0.3)] transition-[scale] duration-150 ease-(--ease-out-strong) group-focus-visible/divider:ring-[3px] group-focus-visible/divider:ring-ring/50 group-data-dragging/divider:scale-110 motion-reduce:transition-none [&_svg]:size-4";

const NAME: &str = "pointer-events-none absolute top-3 rounded-md bg-black/60 px-2 py-0.5 text-xs font-medium text-white transition-opacity duration-150";

fn moved_share_of(key: &str, share: f64) -> Option<f64> {
    let target = match key {
        "ArrowLeft" | "ArrowDown" => share - STEP,
        "ArrowRight" | "ArrowUp" => share + STEP,
        "Home" => 0.0,
        "End" => 1.0,
        _ => return None,
    };
    let bounded = target.clamp(0.0, 1.0);
    Some(bounded)
}

fn percent_of(share: f64) -> f64 {
    let percent = share * 100.0;
    percent.round()
}

fn clip_style_of(share: f64) -> String {
    let hidden = (1.0 - share) * 100.0;
    format!("clip-path:inset(0 {hidden}% 0 0)")
}

fn line_style_of(share: f64) -> String {
    let left = share * 100.0;
    format!("left:{left}%")
}

fn name_tone_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "opacity-100";
    }
    "opacity-0"
}

fn split_words_of(share: f64) -> String {
    let percent = percent_of(share);
    format!("{percent}% first cut")
}

#[component]
pub fn VideoPlayer08() -> Element {
    let player = use_media_player(MediaOptions::simulated(DURATION));
    let mut share = use_signal(|| 0.5_f64);
    let set_share = use_callback(move |next: f64| share.set(next));
    let scrub = use_scrub(set_share);
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let Some(next) = moved_share_of(&key, share()) else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        share.set(next);
    };
    let has_first = share() > 0.2;
    let has_final = share() < 0.8;
    rsx! {
        div { class: cn(&[CARD, ROOT]),
            VideoPlayer { player, label: "Compare two cuts", class: "rounded-lg",
                VideoStage { player, shows_play: false,
                    div { class: CUT,
                        Scene { kind: SceneKind::Coast, time: player.position() }
                    }
                    div { class: CUT, style: clip_style_of(share()),
                        Scene {
                            kind: SceneKind::Coast,
                            time: player.position(),
                            class: EARLY_LOOK,
                        }
                    }
                }
                div {
                    role: "slider",
                    tabindex: "0",
                    "aria-label": "Divider between the two cuts",
                    "aria-valuemin": "0",
                    "aria-valuemax": "100",
                    "aria-valuenow": "{percent_of(share())}",
                    "aria-valuetext": split_words_of(share()),
                    "data-dragging": presence_mark_of(scrub.is_dragging()),
                    class: DIVIDER,
                    onmounted: move |event| scrub.mount(event),
                    onpointerenter: move |event| scrub.enter(event),
                    onpointerdown: move |event| scrub.press(event),
                    onpointermove: move |event| scrub.follow(event),
                    onpointerup: move |event| scrub.release(event),
                    onpointercancel: move |event| scrub.release(event),
                    onpointerleave: move |event| scrub.leave(event),
                    onkeydown: press_key,
                    span { class: cn(&[NAME, "start-3", name_tone_of(has_first)]), "First cut" }
                    span { class: cn(&[NAME, "end-3", name_tone_of(has_final)]), "Final cut" }
                    span { class: LINE, style: line_style_of(share()),
                        span { class: GRIP,
                            ArrowLeftRightIcon {}
                        }
                    }
                }
            }
            div { class: "flex items-center gap-2 pt-2",
                PlayButton { player, variant: ButtonVariant::Ghost }
                MediaSeekBar { player, label: "Seek in both cuts" }
                MediaClock { player }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
