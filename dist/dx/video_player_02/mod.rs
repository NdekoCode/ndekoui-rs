use self::parts::control_row::ControlRow;
use self::parts::scene::{Scene, SceneKind};
use crate::components::media_clock::format_clock;
use crate::components::audio_player::{
    MediaOptions, MediaSeekBar, SpeedButton, use_media_player,
};
use crate::components::media_scrubber::{Chapter, chapter_index_at};
use crate::components::video_player::{VideoControls, VideoPlayer, VideoStage};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const DURATION: f64 = 184_000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    start: f64,
    title: &'static str,
    scene: SceneKind,
}

const PARTS: [Part; 4] = [
    Part {
        start: 0.0,
        title: "Leaving the city",
        scene: SceneKind::City,
    },
    Part {
        start: 42_000.0,
        title: "Along the coast",
        scene: SceneKind::Coast,
    },
    Part {
        start: 98_000.0,
        title: "Up with the wind",
        scene: SceneKind::Balloon,
    },
    Part {
        start: 146_000.0,
        title: "Reading the map",
        scene: SceneKind::Lesson,
    },
];

const PREVIEW: &str =
    "hairline-ring ring-foreground/20 block aspect-video w-36 overflow-hidden rounded-md";

const CARD_BUTTON: &str = "group/part focus-visible:ring-ring/25 hover:bg-foreground/[0.04] flex w-full flex-col gap-2 rounded-lg p-1.5 text-start transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const CURRENT_CARD: &str = "bg-primary/10 hover:bg-primary/10";

const THUMB: &str =
    "hairline-ring ring-foreground/10 block aspect-video w-full overflow-hidden rounded-sm";

fn chapters() -> Vec<Chapter> {
    PARTS
        .into_iter()
        .map(|part| Chapter::new(part.start, part.title))
        .collect()
}

fn scene_at(position: f64) -> SceneKind {
    let part = PARTS.iter().rfind(|part| part.start <= position);
    part.map(|part| part.scene).unwrap_or_default()
}

fn card_class_of(is_current: bool) -> &'static str {
    if is_current {
        return CURRENT_CARD;
    }
    ""
}

#[component]
pub fn VideoPlayer02() -> Element {
    let player = use_media_player(MediaOptions::simulated(DURATION));
    let current = chapter_index_at(&chapters(), player.position());
    let preview = use_callback(move |time: f64| {
        rsx! {
            span { class: PREVIEW,
                Scene { kind: scene_at(time), time }
            }
        }
    });
    let jump_to = move |start: f64| {
        player.seek(start);
        player.play();
    };
    rsx! {
        div { class: "@container flex w-full max-w-3xl flex-col gap-3",
            VideoPlayer { player, label: "A slow way north",
                VideoStage { player,
                    Scene { kind: scene_at(player.position()), time: player.position() }
                }
                VideoControls { player,
                    MediaSeekBar {
                        player,
                        chapters: chapters(),
                        preview,
                        label: "Seek in the video",
                    }
                    ControlRow { player,
                        SpeedButton { player }
                    }
                }
            }
            ol { class: "grid grid-cols-2 gap-1 @xl:grid-cols-4", "aria-label": "Chapters",
                for (index , part) in PARTS.into_iter().enumerate() {
                    li { key: "{part.title}",
                        button {
                            r#type: "button",
                            class: cn(&[CARD_BUTTON, card_class_of(current == Some(index))]),
                            "aria-current": (current == Some(index)).then_some("true"),
                            onclick: move |_| jump_to(part.start),
                            span { class: THUMB,
                                Scene { kind: part.scene, time: part.start }
                            }
                            span { class: "flex min-w-0 items-baseline justify-between gap-2 px-0.5",
                                span { class: "truncate text-[13px] font-medium", "{part.title}" }
                                span { class: "text-muted-foreground text-xs tabular-nums",
                                    {format_clock(part.start)}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
