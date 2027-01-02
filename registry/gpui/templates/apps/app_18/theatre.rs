use ndekoui_gpui::prelude::*;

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

pub struct Theatre {
    key: Key,
    course: Signal<Course>,
    player: MediaPlayer,
}

component!(Theatre);

#[allow(dead_code)]
impl Theatre {
    #[track_caller]
    pub fn new(course: Signal<Course>, player: MediaPlayer) -> Self {
        Self {
            key: Key::here(),
            course,
            player,
        }
    }
}

impl RenderOnce for Theatre {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { course, player, .. } = self;

        let course = course;
        let lesson = course.read().lesson();
        let has_captions = course.read().has_captions;
        VideoPlayer::new()
            .player(player)
            .label(lesson.title)
            .child(
                VideoStage::new()
                    .player(player)
                    .child(Scene::new(player, lesson.scene)),
            )
            .child(
                VideoCaptions::new()
                    .look(Look::new().below_container(px(576.0), |look| look.top_3().bottom_auto()))
                    .player(player)
                    .cues(cues_of(&lesson))
                    .is_shown(has_captions),
            )
            .child(
                VideoControls::new()
                    .player(player)
                    .child(
                        MediaSeekBar::new()
                            .player(player)
                            .label("Seek in the lesson"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1())
                            .child(
                                PlayButton::new()
                                    .player(player)
                                    .variant(ButtonVariant::Ghost),
                            )
                            .child(MuteButton::new().player(player))
                            .child(MediaClock::new().look(Look::new().ml_1()).player(player))
                            .child(
                                div()
                                    .look(Look::new().ml_auto().flex().items_center().gap_1())
                                    .child(SpeedButton::new().player(player))
                                    .child(
                                        CaptionsButton::new()
                                            .is_shown(has_captions)
                                            .on_shown_change(move |next: bool| {
                                                course.write().has_captions = next;
                                            }),
                                    )
                                    .child(FullscreenButton::new().player(player)),
                            ),
                    ),
            )
    }
}
