use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{Orientation, html};

use crate::components::ui::audio_player::{
    AudioPlayer, MediaControls, PlayButton, use_media_player,
};
use crate::components::ui::level_bars::LevelBars;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;
use crate::components::ui::switch::Switch;

use super::parts::cover_art::CoverArt;
use super::parts::equaliser::equalised_level_of;
use super::parts::tracks::{TRACKS, Track, TrackLabel, card_look, options_of};

const TRACK: Track = TRACKS[5];

fn root_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .max_w(rems(28.0))
        .flex_col()
        .gap_4()
        .p_4()
}

const RANGE: f64 = 12.0;

const BAND_COUNT: usize = 6;

type Gains = [f64; BAND_COUNT];

const BANDS: [(&str, &str); BAND_COUNT] = [
    ("60", "60 hertz"),
    ("250", "250 hertz"),
    ("1k", "1 kilohertz"),
    ("4k", "4 kilohertz"),
    ("8k", "8 kilohertz"),
    ("16k", "16 kilohertz"),
];

const PRESETS: [(&str, Gains); 4] = [
    ("Flat", [0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("Warm", [5.0, 4.0, 1.0, -1.0, -2.0, -3.0]),
    ("Voice", [-5.0, -1.0, 4.0, 5.0, 1.0, -2.0]),
    ("Bright", [-1.0, -1.0, 0.0, 3.0, 5.0, 6.0]),
];

fn board_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .grid()
        .grid_cols(6)
        .gap_1()
        .rounded(theme().radius_lg)
        .px_2()
        .py_3()
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn segments() -> Vec<Segment> {
    PRESETS
        .into_iter()
        .map(|(name, _)| Segment::new(name, name))
        .collect()
}

fn preset_name_of(gains: Gains) -> &'static str {
    let preset = PRESETS.into_iter().find(|(_, preset)| *preset == gains);
    preset.map(|(name, _)| name).unwrap_or_default()
}

fn gains_of(name: &str) -> Gains {
    let preset = PRESETS.into_iter().find(|(preset, _)| *preset == name);
    preset.map(|(_, gains)| gains).unwrap_or_default()
}

fn gain_text_of(gain: f64) -> String {
    if gain > 0.0 {
        return format!("+{gain}");
    }
    format!("{gain}")
}

fn status_of(is_on: bool, gains: Gains) -> &'static str {
    if !is_on {
        return "Off, the track plays as it was mixed";
    }
    let name = preset_name_of(gains);
    if name.is_empty() {
        return "Your own setting";
    }
    "Preset"
}

fn heard_gains_of(is_on: bool, gains: Gains) -> Vec<f64> {
    if is_on {
        return gains.to_vec();
    }
    vec![0.0; BAND_COUNT]
}

fn board_tone_of(is_on: bool) -> Look {
    if is_on {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.6)
}

fn with_gain(mut gains: Gains, index: usize, values: &[f64]) -> Gains {
    let next = values.first().copied();
    let slot = gains.get_mut(index);
    if let (Some(slot), Some(next)) = (slot, next) {
        *slot = next;
    }
    gains
}

pub struct AudioPlayer12 {
    key: Key,
}

component!(AudioPlayer12);
ndekoui_gpui::default_new!(AudioPlayer12);

#[allow(dead_code)]
impl AudioPlayer12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AudioPlayer12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, options_of(TRACK));
        let switch_id = use_id(window, cx);
        let gains = use_signal(window, cx, || gains_of("Warm"));
        let is_on = use_signal(window, cx, || true);
        let heard_gains = use_memo(window, cx, move || heard_gains_of(is_on(), gains()));
        let level = use_callback(window, cx, move |_: ()| {
            let position = *player.position.peek();
            equalised_level_of(position, &heard_gains.peek())
        });
        div()
            .look(cn([card_look(), root_look()]))
            .child(
                AudioPlayer::new()
                    .look(Look::new().rounded(theme().radius_lg))
                    .player(player)
                    .label("Orchard in March by Ines Okafor")
                    .child(
                        MediaControls::new()
                            .look(Look::new().flex().items_center().gap_3())
                            .child(CoverArt::new(TRACK.cover).look(Look::new().size_12()))
                            .child(TrackLabel::new(TRACK).look(Look::new().flex_1()))
                            .child(
                                LevelBars::new()
                                    .is_active(player.is_playing())
                                    .count(5)
                                    .level(move |event| level.call(event)),
                            )
                            .child(PlayButton::new().player(player)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        html::label()
                            .look(Look::new().min_w_0().flex_1())
                            .r#for(switch_id.clone())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .block()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Equaliser"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .block()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(status_of(is_on(), gains())),
                            ),
                    )
                    .child(
                        Switch::new()
                            .id(switch_id.clone())
                            .checked(is_on())
                            .on_checked_change(move |next| is_on.set(next)),
                    ),
            )
            .child(
                Segments::new()
                    .value(preset_name_of(gains()))
                    .segments(segments())
                    .on_value_change(move |name: String| {
                        gains.set(gains_of(&name));
                        is_on.set(true);
                    })
                    .label("Preset"),
            )
            .child(
                div()
                    .look(cn([board_look(), board_tone_of(is_on())]))
                    .children(
                        BANDS
                            .into_iter()
                            .enumerate()
                            .map(|(index, (short, spoken))| {
                                div()
                                    .id(short)
                                    .look(Look::new().flex().flex_col().items_center().gap_1p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(gain_text_of(gains()[index])),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().h_40().justify_center())
                                            .child(
                                                Slider::new()
                                                    .orientation(Orientation::Vertical)
                                                    .min(-RANGE)
                                                    .max(RANGE)
                                                    .large_step(3.0)
                                                    .value(vec![gains()[index]])
                                                    .disabled(!is_on())
                                                    .thumb_labels(vec![format!("Gain at {spoken}")])
                                                    .on_value_change(move |values: Vec<f64>| {
                                                        gains.set(with_gain(
                                                            gains(),
                                                            index,
                                                            &values,
                                                        ));
                                                    }),
                                            ),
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
                                            .child(short),
                                    )
                            }),
                    ),
            )
    }
}
