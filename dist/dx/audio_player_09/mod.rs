use self::parts::tracks::CARD;
use crate::components::audio_player::{
    AudioPlayer, MediaClock, MediaControls, MediaOptions, PlayButton, use_media_player,
};
use crate::components::segments::{Segment, Segments};
use crate::components::switch::Switch;
use crate::components::waveform::{Waveform, sketched_samples};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::use_id;

const DURATION: f64 = 96_000.0;

const BAR_COUNT: usize = 80;

const SEED: f64 = 11.0;

const ROUGH_LEVEL: f64 = 0.55;

const ROOT: &str = "w-full max-w-xl p-4";

const MIX: &str =
    "flex items-center gap-3 rounded-lg p-2 transition-[background-color,color] duration-200";

const HEARD_MIX: &str = "bg-foreground/[0.04]";

const SILENT_MIX: &str = "text-muted-foreground [&>[role=slider]]:opacity-50";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mix {
    Before,
    After,
}

impl Mix {
    fn id(self) -> &'static str {
        match self {
            Self::Before => "before",
            Self::After => "after",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Before => "Before",
            Self::After => "After",
        }
    }

    fn from_id(id: &str) -> Self {
        if id == "after" {
            return Self::After;
        }
        Self::Before
    }
}

const MIXES: [Mix; 2] = [Mix::Before, Mix::After];

fn segments() -> Vec<Segment> {
    MIXES
        .into_iter()
        .map(|mix| Segment::new(mix.id(), mix.label()))
        .collect()
}

fn samples_of(mix: Mix, is_matched: bool) -> Vec<f64> {
    let samples = sketched_samples(BAR_COUNT, SEED);
    if mix == Mix::After {
        return samples;
    }
    if is_matched {
        return samples.into_iter().map(f64::sqrt).collect();
    }
    let quieter = samples.into_iter().map(|sample| sample * ROUGH_LEVEL);
    quieter.collect()
}

fn mix_class_of(is_heard: bool) -> &'static str {
    if is_heard {
        return HEARD_MIX;
    }
    SILENT_MIX
}

fn level_words_of(is_matched: bool) -> &'static str {
    if is_matched {
        return "Both mixes play at the same loudness";
    }
    "After plays 3.2 dB louder. Illustrative"
}

#[component]
pub fn AudioPlayer09() -> Element {
    let player = use_media_player(MediaOptions::simulated(DURATION));
    let switch_id = use_id();
    let mut heard = use_signal(|| Mix::Before);
    let mut is_matched = use_signal(|| true);
    rsx! {
        div { class: cn(&[CARD, ROOT]),
            AudioPlayer { player, label: "Compare two mixes of Paper lanterns", class: "rounded-lg",
                MediaControls { class: "flex flex-col gap-3",
                    div { class: "flex flex-wrap items-center gap-3",
                        PlayButton { player }
                        div { class: "min-w-0 flex-1",
                            h3 { class: "truncate text-sm font-medium", "Paper lanterns" }
                            MediaClock { player }
                        }
                        Segments {
                            value: heard().id(),
                            segments: segments(),
                            on_value_change: move |id: String| heard.set(Mix::from_id(&id)),
                            label: "Mix you hear",
                        }
                    }
                    for mix in MIXES {
                        div {
                            key: "{mix.id()}",
                            class: cn(&[MIX, mix_class_of(heard() == mix)]),
                            span { class: "w-11 shrink-0 text-xs font-medium", {mix.label()} }
                            Waveform {
                                samples: samples_of(mix, is_matched()),
                                position: player.position(),
                                duration: player.duration(),
                                on_seek: move |target| player.seek(target),
                                label: "Seek in the {mix.id()} mix",
                            }
                        }
                    }
                }
            }
            div { class: "mt-3 flex items-center gap-3 px-2",
                label { r#for: switch_id.clone(), class: "min-w-0 flex-1",
                    span { class: "block text-[13px] font-medium", "Match loudness" }
                    span { class: "text-muted-foreground block text-xs",
                        {level_words_of(is_matched())}
                    }
                }
                Switch {
                    id: switch_id.clone(),
                    checked: is_matched(),
                    on_checked_change: move |next| is_matched.set(next),
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
