use leptos::prelude::*;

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
pub fn Theatre(course: RwSignal<Course>, player: MediaPlayer) -> impl IntoView {
    let lesson = Memo::new(move |_| course.with(Course::lesson));
    let title = Signal::derive(move || lesson.get().title.to_string());
    let scene = Signal::derive(move || lesson.get().scene);
    let cues = Signal::derive(move || cues_of(&lesson.get()));
    let has_captions = Signal::derive(move || course.with(|course| course.has_captions));
    view! {
        <VideoPlayer player=player label=title>
            <VideoStage player=player>
                <Scene player=player kind=scene />
            </VideoStage>
            <VideoCaptions
                player=player
                cues=cues
                is_shown=has_captions
                class="max-@xl:top-3 max-@xl:bottom-auto"
            />
            <VideoControls player=player>
                <MediaSeekBar player=player label="Seek in the lesson" />
                <div class="flex items-center gap-1">
                    <PlayButton player=player variant=ButtonVariant::Ghost />
                    <MuteButton player=player />
                    <MediaClock player=player class="ms-1" />
                    <div class="ms-auto flex items-center gap-1">
                        <SpeedButton player=player />
                        <CaptionsButton
                            is_shown=has_captions
                            on_shown_change=move |next: bool| {
                                course.update(|course| course.has_captions = next);
                            }
                        />
                        <FullscreenButton player=player />
                    </div>
                </div>
            </VideoControls>
        </VideoPlayer>
    }
}
