use ndekoui_gpui::html;
use ndekoui_gpui::icons::SettingsIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::{MediaOptions, MediaSeekBar, use_media_player};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;
use crate::components::ui::video_player::{
    CaptionCue, CaptionsButton, VideoCaptions, VideoControls, VideoPlayer, VideoStage,
};

use super::parts::control_row::{ControlRow, card_look};
use super::parts::scene::{Scene, SceneKind};

const DURATION: f64 = 40_000.0;

fn root_look() -> Look {
    Look::new().w_full().max_w(rems(42.0)).overflow_hidden()
}

fn panel_look() -> Look {
    Look::new()
        .grid()
        .gap_x_6()
        .gap_y_3()
        .p_4()
        .sm(|look| look.grid_cols(2))
}

fn field_look() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_2()
        .text_size(px(13.0))
}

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

fn size_look_of(size: &str) -> Look {
    match size {
        "small" => Look::new()
            .text_xs()
            .line_height(rems(1.0))
            .sm(|look| look.text_xs().line_height(rems(1.0))),
        "large" => Look::new()
            .text_base()
            .line_height(rems(1.5))
            .sm(|look| look.text_xl().line_height(rems(1.75))),
        _ => Look::new()
            .text_size(px(13.0))
            .sm(|look| look.text_sm().line_height(rems(1.25))),
    }
}

fn backdrop_look_of(has_backdrop: bool) -> Look {
    if has_backdrop {
        return Look::new();
    }
    Look::new().bg(transparent_black())
}

fn place_look_of(place: &str) -> Look {
    match place {
        "top" => Look::new().top_4().bottom_auto(),
        _ => Look::new(),
    }
}

pub struct VideoPlayer03 {
    key: Key,
}

component!(VideoPlayer03);
ndekoui_gpui::default_new!(VideoPlayer03);

#[allow(dead_code)]
impl VideoPlayer03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for VideoPlayer03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, MediaOptions::simulated(DURATION));
        let panel_id = use_id(window, cx);
        let switch_id = use_id(window, cx);
        let has_captions = use_signal(window, cx, || true);
        let is_open = use_signal(window, cx, || true);
        let language = use_signal(window, cx, || "en".to_string());
        let size = use_signal(window, cx, || "medium".to_string());
        let place = use_signal(window, cx, || "bottom".to_string());
        let has_backdrop = use_signal(window, cx, || true);
        let text_look = cn([size_look_of(&size()), backdrop_look_of(has_backdrop())]);
        div()
            .look(cn([card_look(), root_look()]))
            .child(
                VideoPlayer::new()
                    .look(Look::new().rounded_b_none())
                    .player(player)
                    .label("Over the valley")
                    .child(
                        VideoStage::new()
                            .player(player)
                            .child(Scene::new(SceneKind::Balloon).time(player.position())),
                    )
                    .child(
                        VideoCaptions::new()
                            .look(place_look_of(&place()))
                            .player(player)
                            .cues(cues_of(&language()))
                            .is_shown(has_captions())
                            .text_look(text_look),
                    )
                    .child(
                        VideoControls::new()
                            .player(player)
                            .child(
                                MediaSeekBar::new()
                                    .player(player)
                                    .label("Seek in the video"),
                            )
                            .child(
                                ControlRow::new(player)
                                    .child(
                                        CaptionsButton::new()
                                            .is_shown(has_captions())
                                            .on_shown_change(move |next| has_captions.set(next)),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Icon)
                                            .aria_label("Caption settings")
                                            .aria_expanded(is_open())
                                            .title("Caption settings")
                                            .on_click({
                                                let is_open = is_open.clone();
                                                move |_| is_open.toggle()
                                            })
                                            .child(SettingsIcon::new()),
                                    ),
                            ),
                    ),
            )
            .child(
                Fold::new().open(is_open()).id(panel_id).child(
                    div()
                        .look(panel_look())
                        .child(
                            div().look(field_look()).child("Language").child(
                                Segments::new()
                                    .value(language())
                                    .segments(segments_of(&LANGUAGES))
                                    .on_value_change(move |next| language.set(next))
                                    .label("Caption language"),
                            ),
                        )
                        .child(
                            div().look(field_look()).child("Text size").child(
                                Segments::new()
                                    .value(size())
                                    .segments(segments_of(&SIZES))
                                    .on_value_change(move |next| size.set(next))
                                    .label("Caption size"),
                            ),
                        )
                        .child(
                            div().look(field_look()).child("Position").child(
                                Segments::new()
                                    .value(place())
                                    .segments(segments_of(&PLACES))
                                    .on_value_change(move |next| place.set(next))
                                    .label("Caption position"),
                            ),
                        )
                        .child(
                            div()
                                .look(field_look())
                                .child(
                                    html::label()
                                        .r#for(switch_id.clone())
                                        .child("Dark background"),
                                )
                                .child(
                                    Switch::new()
                                        .id(switch_id.clone())
                                        .checked(has_backdrop())
                                        .on_checked_change(move |next| has_backdrop.set(next)),
                                ),
                        ),
                ),
            )
    }
}
