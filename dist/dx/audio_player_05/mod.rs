use self::parts::cover_art::{Cover, CoverArt};
use self::parts::tracks::CARD;
use crate::components::media_clock::format_clock;
use crate::components::audio_player::{
    AudioPlayer, MediaClock, MediaControls, MediaOptions, MediaSeekBar, PlayButton, SkipButton,
    SpeedButton, use_media_player,
};
use crate::components::media_scrubber::{Chapter, chapter_index_at};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const DURATION: f64 = 1_864_000.0;

const START: f64 = 412_000.0;

const SOUND: &str = "/audio/three-men-in-a-boat.m4a";

const BACK: f64 = -10_000.0;

const ROOT: &str = "w-full max-w-md p-4";

const CHAPTERS: [(f64, &str); 6] = [
    (0.0, "Household duties"),
    (324_000.0, "The old river hand"),
    (521_800.0, "Rafts and first boats"),
    (959_400.0, "The old boatman"),
    (1_126_700.0, "Punting"),
    (1_514_200.0, "Sailing with Hector"),
];

const ROW: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.04] flex w-full items-center gap-3 rounded-lg px-2 py-2 text-start text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const CURRENT_ROW: &str = "bg-primary/10 text-primary-ink hover:bg-primary/10 font-medium";

fn chapters() -> Vec<Chapter> {
    CHAPTERS
        .into_iter()
        .map(|(start, title)| Chapter::new(start, title))
        .collect()
}

fn row_class_of(is_current: bool) -> &'static str {
    if is_current {
        return CURRENT_ROW;
    }
    ""
}

fn time_left_of(position: f64, duration: f64, speed: f64) -> String {
    let left = (duration - position) / speed;
    let clock = format_clock(left);
    format!("{clock} left at {speed}x")
}

#[component]
pub fn AudioPlayer05() -> Element {
    let options = MediaOptions::source(SOUND)
        .or_silent(DURATION)
        .starting_at(START);
    let player = use_media_player(options);
    let chapters = use_hook(chapters);
    let current = chapter_index_at(&chapters, player.position());
    let speed = *player.speed.read();
    let time_left = time_left_of(player.position(), player.duration(), speed);
    let jump_to = move |start: f64| {
        player.seek(start);
        player.play();
    };
    rsx! {
        AudioPlayer { player, label: "Three Men in a Boat, chapter 15", class: cn(&[CARD, ROOT]),
            MediaControls { class: "flex flex-col gap-4",
                div { class: "flex items-center gap-3",
                    CoverArt { cover: Cover::Harbour, class: "size-16" }
                    div { class: "min-w-0",
                        h3 { class: "truncate text-sm font-medium", "Work, rafts and punts" }
                        p { class: "text-muted-foreground truncate text-xs",
                            "Three Men in a Boat, chapter 15"
                        }
                        p { class: "text-muted-foreground mt-1 text-xs tabular-nums", "{time_left}" }
                    }
                }
                MediaSeekBar { player, chapters: chapters.clone(), label: "Seek in the episode" }
                div { class: "flex items-center justify-between gap-2",
                    MediaClock { player }
                    div { class: "flex items-center gap-1",
                        SkipButton { player, distance: BACK }
                        PlayButton { player }
                        SkipButton { player }
                    }
                    SpeedButton { player }
                }
                ol { class: "flex flex-col gap-0.5", "aria-label": "Chapters",
                    for (index , chapter) in chapters.into_iter().enumerate() {
                        li { key: "{index}",
                            button {
                                r#type: "button",
                                class: cn(&[ROW, row_class_of(current == Some(index))]),
                                "aria-current": (current == Some(index)).then_some("true"),
                                onclick: move |_| jump_to(chapter.start),
                                span { class: "min-w-0 flex-1 truncate", "{chapter.title}" }
                                span { class: "text-xs tabular-nums",
                                    {format_clock(chapter.start)}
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
