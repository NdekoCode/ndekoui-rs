use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FireIcon, HeartIcon, SmileIcon, ThumbsUpIcon, UndoIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::media_clock::spoken_clock_of;
use crate::components::ui::audio_player::{
    MediaClock, MediaOptions, MediaSeekBar, PlayButton, SpeedButton, use_media_player,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::video_player::{VideoControls, VideoPlayer, VideoStage};

use super::parts::control_row::{card_look, mark_style_of};
use super::parts::scene::{Scene, SceneKind};

const DURATION: f64 = 38_000.0;

const ECHO: f64 = 1_600.0;

fn root_look() -> Look {
    Look::new().w_full().max_w_96().p_3()
}

fn rail_look() -> Look {
    Look::new().container().relative().h_6()
}

fn mark_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .flex()
        .size_6()
        .translate_x(relative(-0.5))
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(black().opacity(0.6))
        .text_color(white())
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
        .hover(|look| look.scale(1.1))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.scale(0.95).opacity(0.0))
        .svg_look(|look| look.size_3p5())
}

fn echoed_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .right_4()
        .top_4()
        .z(10)
        .flex()
        .size_12()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(black().opacity(0.6))
        .text_color(white())
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.scale(0.95).opacity(0.0))
        .svg_look(|look| look.size_6())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reaction {
    Heart,
    Thumb,
    Smile,
    Fire,
}

const REACTIONS: [Reaction; 4] = [
    Reaction::Heart,
    Reaction::Thumb,
    Reaction::Smile,
    Reaction::Fire,
];

impl Reaction {
    fn label(self) -> &'static str {
        match self {
            Self::Heart => "Love",
            Self::Thumb => "Agree",
            Self::Smile => "Smile",
            Self::Fire => "Fire",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    id: u32,
    at: f64,
    reaction: Reaction,
    is_mine: bool,
}

const FIRST_MARKS: [Mark; 2] = [
    Mark {
        id: 1,
        at: 7_000.0,
        reaction: Reaction::Smile,
        is_mine: false,
    },
    Mark {
        id: 2,
        at: 24_000.0,
        reaction: Reaction::Thumb,
        is_mine: false,
    },
];

fn echo_at(marks: &[Mark], position: f64) -> Option<Mark> {
    let recent = marks.iter().rfind(|mark| {
        let since = position - mark.at;
        (0.0..ECHO).contains(&since)
    });
    recent.copied()
}

fn next_id_of(marks: &[Mark]) -> u32 {
    let highest = marks.iter().map(|mark| mark.id).max();
    highest.unwrap_or_default() + 1
}

fn with_mark(marks: &[Mark], reaction: Reaction, at: f64) -> Vec<Mark> {
    let mark = Mark {
        id: next_id_of(marks),
        at,
        reaction,
        is_mine: true,
    };
    let mut next = marks.to_vec();
    next.push(mark);
    next
}

fn without_last_of_mine(marks: &[Mark]) -> Vec<Mark> {
    let mut next = marks.to_vec();
    let index = next.iter().rposition(|mark| mark.is_mine);
    if let Some(index) = index {
        next.remove(index);
    }
    next
}

fn mark_label_of(mark: Mark) -> String {
    let label = mark.reaction.label();
    let clock = spoken_clock_of(mark.at);
    format!("{label} at {clock}, go there")
}

fn added_words_of(reaction: Reaction, at: f64) -> String {
    let label = reaction.label();
    let clock = spoken_clock_of(at);
    format!("{label} added at {clock}")
}

fn glyph_of(reaction: Reaction) -> AnyElement {
    match reaction {
        Reaction::Heart => HeartIcon::new().into_any_element(),
        Reaction::Thumb => ThumbsUpIcon::new().into_any_element(),
        Reaction::Smile => SmileIcon::new().into_any_element(),
        Reaction::Fire => FireIcon::new().into_any_element(),
    }
}

pub struct VideoPlayer05 {
    key: Key,
}

component!(VideoPlayer05);
ndekoui_gpui::default_new!(VideoPlayer05);

#[allow(dead_code)]
impl VideoPlayer05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for VideoPlayer05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, MediaOptions::simulated(DURATION));
        let marks = use_signal(window, cx, || FIRST_MARKS.to_vec());
        let message = use_signal(window, cx, String::new);
        let echo = echo_at(&marks(), player.position());
        let has_mine = marks().iter().any(|mark| mark.is_mine);
        let react = {
            let marks = marks.clone();
            let message = message.clone();
            let player = player.clone();
            move |reaction: Reaction| {
                let at = *player.position.peek();
                let next = with_mark(&marks(), reaction, at);
                marks.set(next);
                message.set(added_words_of(reaction, at));
            }
        };
        let undo = {
            let marks = marks.clone();
            let message = message.clone();
            move |_| {
                let next = without_last_of_mine(&marks());
                marks.set(next);
                message.set("Reaction removed".to_string());
            }
        };
        div()
            .look(cn([card_look(), root_look()]))
            .child(LiveRegion::new().message(message()))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5().pb_3())
                    .child(Avatar::new().look(Look::new().size_8()).seed("Noor Haddad"))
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
                                    .child("Noor Haddad"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Sent today at 09:42"),
                            ),
                    ),
            )
            .child(
                VideoPlayer::new()
                    .look(Look::new().aspect_square().rounded(theme().radius_lg))
                    .player(player)
                    .label("Video message from Noor Haddad")
                    .child(
                        VideoStage::new()
                            .player(player)
                            .child(Scene::new(SceneKind::Person).time(player.position())),
                    )
                    .when_some(echo, |parent, echo| {
                        parent.child(
                            div()
                                .id(echo.id.to_string())
                                .look(echoed_look())
                                .data("aria-hidden", true)
                                .child(glyph_of(echo.reaction)),
                        )
                    })
                    .child(
                        VideoControls::new()
                            .player(player)
                            .is_pinned(true)
                            .child(div().look(rail_look()).children(marks().into_iter().map(
                                |mark| {
                                    html::button()
                                        .key(mark.id.to_string())
                                        .look(cn([mark_look(), mark_style_of(mark.at, DURATION)]))
                                        .aria_label(mark_label_of(mark))
                                        .on_click({
                                            let mark = mark.clone();
                                            let player = player.clone();
                                            move |_| player.seek(mark.at)
                                        })
                                        .child(glyph_of(mark.reaction))
                                },
                            )))
                            .child(
                                MediaSeekBar::new()
                                    .player(player)
                                    .label("Seek in the message"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1())
                                    .child(
                                        PlayButton::new()
                                            .player(player)
                                            .variant(ButtonVariant::Ghost),
                                    )
                                    .child(
                                        MediaClock::new()
                                            .look(Look::new().using(|look, _| {
                                                look.text_color(theme().foreground)
                                            }))
                                            .player(player),
                                    )
                                    .child(
                                        SpeedButton::new()
                                            .look(Look::new().ml_auto())
                                            .player(player),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1().pt_2())
                    .children(REACTIONS.into_iter().map(|reaction| {
                        Button::new()
                            .key(reaction.label())
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label(format!("{} at this moment", reaction.label()))
                            .title(reaction.label())
                            .on_click({
                                let react = react.clone();
                                let reaction = reaction.clone();
                                move |_| react(reaction)
                            })
                            .child(glyph_of(reaction))
                    }))
                    .child(
                        Button::new()
                            .look(Look::new().ml_auto())
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .disabled(!has_mine)
                            .on_click(undo)
                            .child(UndoIcon::new())
                            .child("Undo reaction"),
                    ),
            )
    }
}
