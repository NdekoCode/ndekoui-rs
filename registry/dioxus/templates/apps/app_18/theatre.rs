use dioxus::prelude::*;

use crate::components::ui::audio_player::{
    MediaClock, MediaPlayer, MediaSeekBar, MuteButton, PlayButton, SpeedButton,
};
use crate::components::ui::button::ButtonVariant;
use crate::components::ui::video_player::{
    CaptionCue, CaptionsButton, FullscreenButton, VideoCaptions, VideoControls, VideoPlayer,
    VideoStage,
};

use super::model::{Course, Lesson};
use super::scene::Scene;

pub fn cues_of(lesson: &Lesson) -> Vec<CaptionCue> {
    let step = lesson.duration / lesson.lines.len() as f64;
    let lines = lesson.lines.into_iter().enumerate();
    let cues = lines.map(|(index, line)| {
        let start = index as f64 * step;
        CaptionCue::new(start, start + step * 0.9, line)
    });
    cues.collect()
}

#[component]
pub fn Theatre(course: Signal<Course>, player: MediaPlayer) -> Element {
    let mut course = course;
    let lesson = course.read().lesson();
    let has_captions = course.read().has_captions;
    rsx! {
        VideoPlayer { player, label: lesson.title,
            VideoStage { player,
                Scene { player, kind: lesson.scene }
            }
            VideoCaptions {
                player,
                cues: cues_of(&lesson),
                is_shown: has_captions,
                class: "max-@xl:top-3 max-@xl:bottom-auto",
            }
            VideoControls { player,
                MediaSeekBar { player, label: "Seek in the lesson" }
                div { class: "flex items-center gap-1",
                    PlayButton { player, variant: ButtonVariant::Ghost }
                    MuteButton { player }
                    MediaClock { player, class: "ms-1" }
                    div { class: "ms-auto flex items-center gap-1",
                        SpeedButton { player }
                        CaptionsButton {
                            is_shown: has_captions,
                            on_shown_change: move |next: bool| course.write().has_captions = next,
                        }
                        FullscreenButton { player }
                    }
                }
            }
        }
    }
}
