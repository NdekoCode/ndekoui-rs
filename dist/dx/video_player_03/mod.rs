use self::parts::control_row::{CARD, ControlRow};
use self::parts::scene::{Scene, SceneKind};
use crate::components::audio_player::{MediaOptions, MediaSeekBar, use_media_player};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;
use crate::components::segments::{Segment, Segments};
use crate::components::switch::Switch;
use crate::components::video_player::{
    CaptionCue, CaptionsButton, VideoCaptions, VideoControls, VideoPlayer, VideoStage,
};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::SettingsIcon;
use ndekoui_dioxus::use_id;

const DURATION: f64 = 40_000.0;

const ROOT: &str = "w-full max-w-2xl overflow-hidden";

const PANEL: &str = "grid gap-x-6 gap-y-3 p-4 sm:grid-cols-2";

const FIELD: &str = "flex flex-wrap items-center justify-between gap-2 text-[13px]";

type Line = (f64, f64, &'static str);

const ENGLISH: [Line; 5] = [
    (0.0, 6_000.0, "We tied the basket down twice"),
    (7_000.0, 14_000.0, "Then the valley let go of us"),
    (15_000.0, 22_000.0, "You can hear dogs from up here"),
    (23_000.0, 31_000.0, "And bells, if the wind is kind"),
    (32_000.0, 40_000.0, "Nobody wanted to land"),
];

const FRENCH: [Line; 5] = [
    (0.0, 6_000.0, "On a attaché la nacelle deux fois"),
    (7_000.0, 14_000.0, "Puis la vallée nous a laissés partir"),
    (15_000.0, 22_000.0, "D'ici, on entend les chiens"),
    (23_000.0, 31_000.0, "Et les cloches, si le vent veut bien"),
    (32_000.0, 40_000.0, "Personne ne voulait atterrir"),
];

const LANGUAGES: [(&str, &str); 2] = [("en", "English"), ("fr", "Français")];

const SIZES: [(&str, &str); 3] = [("small", "Small"), ("medium", "Medium"), ("large", "Large")];

const PLACES: [(&str, &str); 2] = [("top", "Top"), ("bottom", "Bottom")];

fn segments_of(options: &[(&str, &str)]) -> Vec<Segment> {
    options
        .iter()
        .map(|(value, label)| Segment::new(*value, *label))
        .collect()
}

fn cues_of(language: &str) -> Vec<CaptionCue> {
    let lines = match language {
        "fr" => FRENCH,
        _ => ENGLISH,
    };
    lines
        .into_iter()
        .map(|(start, end, text)| CaptionCue::new(start, end, text))
        .collect()
}

fn size_class_of(size: &str) -> &'static str {
    match size {
        "small" => "text-xs sm:text-xs",
        "large" => "text-base sm:text-xl",
        _ => "text-[13px] sm:text-sm",
    }
}

fn backdrop_class_of(has_backdrop: bool) -> &'static str {
    if has_backdrop {
        return "";
    }
    "bg-transparent [text-shadow:0_1px_2px_rgb(0_0_0/0.9)]"
}

fn place_class_of(place: &str) -> &'static str {
    match place {
        "top" => "top-4 bottom-auto",
        _ => "",
    }
}

#[component]
pub fn VideoPlayer03() -> Element {
    let player = use_media_player(MediaOptions::simulated(DURATION));
    let panel_id = use_id();
    let switch_id = use_id();
    let mut has_captions = use_signal(|| true);
    let mut is_open = use_signal(|| true);
    let mut language = use_signal(|| "en".to_string());
    let mut size = use_signal(|| "medium".to_string());
    let mut place = use_signal(|| "bottom".to_string());
    let mut has_backdrop = use_signal(|| true);
    let text_class = cn(&[size_class_of(&size()), backdrop_class_of(has_backdrop())]);
    rsx! {
        div { class: cn(&[CARD, ROOT]),
            VideoPlayer {
                player,
                label: "Over the valley",
                class: "rounded-b-none",
                VideoStage { player,
                    Scene { kind: SceneKind::Balloon, time: player.position() }
                }
                VideoCaptions {
                    player,
                    cues: cues_of(&language()),
                    is_shown: has_captions(),
                    class: place_class_of(&place()),
                    text_class,
                }
                VideoControls { player,
                    MediaSeekBar { player, label: "Seek in the video" }
                    ControlRow { player,
                        CaptionsButton {
                            is_shown: has_captions(),
                            on_shown_change: move |next| has_captions.set(next),
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            "aria-label": "Caption settings",
                            "aria-expanded": "{is_open}",
                            "aria-controls": panel_id.clone(),
                            title: "Caption settings",
                            onclick: move |_| is_open.toggle(),
                            SettingsIcon {}
                        }
                    }
                }
            }
            Fold { open: is_open(), id: panel_id,
                div { class: PANEL,
                    div { class: FIELD,
                        "Language"
                        Segments {
                            value: language(),
                            segments: segments_of(&LANGUAGES),
                            on_value_change: move |next| language.set(next),
                            label: "Caption language",
                        }
                    }
                    div { class: FIELD,
                        "Text size"
                        Segments {
                            value: size(),
                            segments: segments_of(&SIZES),
                            on_value_change: move |next| size.set(next),
                            label: "Caption size",
                        }
                    }
                    div { class: FIELD,
                        "Position"
                        Segments {
                            value: place(),
                            segments: segments_of(&PLACES),
                            on_value_change: move |next| place.set(next),
                            label: "Caption position",
                        }
                    }
                    div { class: FIELD,
                        label { r#for: switch_id.clone(), "Dark background" }
                        Switch {
                            id: switch_id.clone(),
                            checked: has_backdrop(),
                            on_checked_change: move |next| has_backdrop.set(next),
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
