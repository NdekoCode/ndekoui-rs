use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    MediaOptions, MediaSeekBar, SpeedButton, use_media_player,
};
use crate::components::ui::media_scrubber::{Chapter, chapter_index_at};
use crate::components::ui::video_player::{VideoControls, VideoPlayer, VideoStage};

use super::parts::control_row::ControlRow;
use super::parts::scene::{Scene, SceneKind};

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

fn preview_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.2))
        .block()
        .aspect_ratio(16.0 / 9.0)
        .w(rems(9.0))
        .overflow_hidden()
        .rounded(theme().radius_md)
}

fn card_button_look() -> Look {
    Look::new()
        .group("part")
        .flex()
        .w_full()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_lg)
        .p_1p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn current_card_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .hover(|look| look.bg(theme().primary.opacity(0.1)))
}

fn thumb_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .block()
        .aspect_ratio(16.0 / 9.0)
        .w_full()
        .overflow_hidden()
        .rounded(theme().radius_sm)
}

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

fn card_look_of(is_current: bool) -> Look {
    if is_current {
        return current_card_look();
    }
    Look::new()
}

pub struct VideoPlayer02 {
    key: Key,
}

component!(VideoPlayer02);
ndekoui_gpui::default_new!(VideoPlayer02);

#[allow(dead_code)]
impl VideoPlayer02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for VideoPlayer02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, MediaOptions::simulated(DURATION));
        let current = chapter_index_at(&chapters(), player.position());
        let preview = use_callback(window, cx, move |time: f64| {
            div()
                .look(preview_look())
                .child(Scene::new(scene_at(time)).time(time))
                .into_any_element()
        });
        let jump_to = {
            let player = player.clone();
            move |start: f64| {
                player.seek(start);
                player.play();
            }
        };
        div()
            .look(
                Look::new()
                    .container()
                    .flex()
                    .w_full()
                    .max_w(rems(48.0))
                    .flex_col()
                    .gap_3(),
            )
            .child(
                VideoPlayer::new()
                    .player(player)
                    .label("A slow way north")
                    .child(
                        VideoStage::new()
                            .player(player)
                            .child(Scene::new(scene_at(player.position())).time(player.position())),
                    )
                    .child(
                        VideoControls::new()
                            .player(player)
                            .child(
                                MediaSeekBar::new()
                                    .player(player)
                                    .chapters(chapters())
                                    .preview(move |event| preview.call(event))
                                    .label("Seek in the video"),
                            )
                            .child(
                                ControlRow::new(player).child(SpeedButton::new().player(player)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(2)
                            .gap_1()
                            .at_container(px(576.0), |look| look.grid_cols(4)),
                    )
                    .role(Role::List)
                    .aria_label("Chapters")
                    .children(PARTS.into_iter().enumerate().map(|(index, part)| {
                        div().id(part.title).child(
                            html::button()
                                .look(cn([
                                    card_button_look(),
                                    card_look_of(current == Some(index)),
                                ]))
                                .when(current == Some(index), |parent| parent.aria_current("true"))
                                .on_click({
                                    let jump_to = jump_to.clone();
                                    let part = part.clone();
                                    move |_| jump_to(part.start)
                                })
                                .child(
                                    div()
                                        .look(thumb_look())
                                        .child(Scene::new(part.scene).time(part.start)),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .min_w_0()
                                                .items_baseline()
                                                .justify_between()
                                                .gap_2()
                                                .px_0p5(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .truncate()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(part.title),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(format_clock(part.start)),
                                        ),
                                ),
                        )
                    })),
            )
    }
}
