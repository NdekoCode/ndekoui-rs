use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    AudioPlayer, MediaClock, MediaControls, MediaOptions, MediaSeekBar, PlayButton, SkipButton,
    SpeedButton, use_media_player,
};
use crate::components::ui::media_scrubber::{Chapter, chapter_index_at};

use super::parts::cover_art::{Cover, CoverArt};
use super::parts::tracks::card_look;

const DURATION: f64 = 1_864_000.0;

const START: f64 = 412_000.0;

const SOUND: &str = "/audio/three-men-in-a-boat.m4a";

const BACK: f64 = -10_000.0;

fn root_look() -> Look {
    Look::new().w_full().max_w(rems(28.0)).p_4()
}

const CHAPTERS: [(f64, &str); 6] = [
    (0.0, "Household duties"),
    (324_000.0, "The old river hand"),
    (521_800.0, "Rafts and first boats"),
    (959_400.0, "The old boatman"),
    (1_126_700.0, "Punting"),
    (1_514_200.0, "Sailing with Hector"),
];

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn current_row_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.bg(theme().primary.opacity(0.1)))
}

fn chapters() -> Vec<Chapter> {
    CHAPTERS
        .into_iter()
        .map(|(start, title)| Chapter::new(start, title))
        .collect()
}

fn row_look_of(is_current: bool) -> Look {
    if is_current {
        return current_row_look();
    }
    Look::new()
}

fn time_left_of(position: f64, duration: f64, speed: f64) -> String {
    let left = (duration - position) / speed;
    let clock = format_clock(left);
    format!("{clock} left at {speed}x")
}

pub struct AudioPlayer05 {
    key: Key,
}

component!(AudioPlayer05);
ndekoui_gpui::default_new!(AudioPlayer05);

#[allow(dead_code)]
impl AudioPlayer05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AudioPlayer05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = MediaOptions::source(SOUND)
            .or_silent(DURATION)
            .starting_at(START);
        let player = use_media_player(window, cx, options);
        let chapters = use_hook(window, cx, chapters);
        let current = chapter_index_at(&chapters, player.position());
        let speed = *player.speed.read();
        let time_left = time_left_of(player.position(), player.duration(), speed);
        let jump_to = {
            let player = player.clone();
            move |start: f64| {
                player.seek(start);
                player.play();
            }
        };
        AudioPlayer::new()
            .look(cn([card_look(), root_look()]))
            .player(player)
            .label("Three Men in a Boat, chapter 15")
            .child(
                MediaControls::new()
                    .look(Look::new().flex().flex_col().gap_4())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_3())
                            .child(CoverArt::new(Cover::Harbour).look(Look::new().size_16()))
                            .child(
                                div()
                                    .look(Look::new().min_w_0())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Work, rafts and punts"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Three Men in a Boat, chapter 15"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .mt_1()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(time_left),
                                    ),
                            ),
                    )
                    .child(
                        MediaSeekBar::new()
                            .player(player)
                            .chapters(chapters.clone())
                            .label("Seek in the episode"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .child(MediaClock::new().player(player))
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1())
                                    .child(SkipButton::new().player(player).distance(BACK))
                                    .child(PlayButton::new().player(player))
                                    .child(SkipButton::new().player(player)),
                            )
                            .child(SpeedButton::new().player(player)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .role(Role::List)
                            .aria_label("Chapters")
                            .children(chapters.into_iter().enumerate().map(|(index, chapter)| {
                                div().id(index).child(
                                    html::button()
                                        .look(cn([row_look(), row_look_of(current == Some(index))]))
                                        .when(current == Some(index), |parent| {
                                            parent.aria_current("true")
                                        })
                                        .on_click({
                                            let chapter = chapter.clone();
                                            let jump_to = jump_to.clone();
                                            move |_| jump_to(chapter.start)
                                        })
                                        .child(
                                            div()
                                                .look(Look::new().min_w_0().flex_1().truncate())
                                                .child(chapter.title.clone()),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(format_clock(chapter.start)),
                                        ),
                                )
                            })),
                    ),
            )
    }
}
