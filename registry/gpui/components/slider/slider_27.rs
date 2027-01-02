use gpui::Role;
use ndekoui_gpui::Orientation;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::slider::{
    Slider as SliderPrimitive, SliderControl, SliderIndicator, SliderThumb, SliderTrack,
};

#[derive(Clone)]
struct Band {
    frequency: &'static str,
    name: &'static str,
    initial_gain: f64,
}

const BANDS: [Band; 5] = [
    Band {
        frequency: "60",
        name: "60 Hz",
        initial_gain: 2.0,
    },
    Band {
        frequency: "250",
        name: "250 Hz",
        initial_gain: 1.0,
    },
    Band {
        frequency: "1k",
        name: "1 kHz",
        initial_gain: -1.0,
    },
    Band {
        frequency: "4k",
        name: "4 kHz",
        initial_gain: -3.0,
    },
    Band {
        frequency: "16k",
        name: "16 kHz",
        initial_gain: 2.0,
    },
];

const MIN_GAIN: f64 = -5.0;

const MAX_GAIN: f64 = 5.0;

fn control_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_full()
        .flex_col()
        .items_center()
        .px_2()
        .select_none()
        .when_data("disabled", |look| look.opacity(0.5))
}

fn track_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.1))
        .relative()
        .h_full()
        .w_1()
        .flex_grow_1()
        .rounded_full()
}

fn thumb_look() -> Look {
    Look::new()
        .group("thumb")
        .block()
        .h_6()
        .w_4()
        .flex_shrink_0()
        .rounded(px(5.0))
        .bg(white())
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.18)).blur_radius(px(3.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .transition(Moves::MOVE | Moves::SHADOW, 150, Curve::OutStrong)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
        .when_data("dragging", |look| look.scale(1.1))
}

fn value_bubble_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .left_full()
        .top_1_2()
        .ml_2p5()
        .translate_y(relative(-0.5))
        .origin(0.0, 0.5)
        .whitespace_nowrap()
        .rounded(theme().radius_lg)
        .px_2()
        .py_1()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .text_color(theme().popover_foreground)
        .var("bubble-top", theme().popover)
        .var("bubble-bottom", mix(theme().popover, theme().primary, 0.91))
        .gradient(
            180.0,
            &[
                (theme().popover, 0.0),
                (mix(theme().popover, theme().primary, 0.91), 1.0),
            ],
        )
        .ring(theme().hairline, theme().border)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.06))
                .blur_radius(px(6.0))
                .spread_radius(px(-1.0)),
            BoxShadow::new(px(0.0), px(2.0), black().opacity(0.06))
                .blur_radius(px(4.0))
                .spread_radius(px(-2.0)),
        ])
        .scale(0.95)
        .opacity(0.0)
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .group_data("thumb", "dragging", |look| look.scale(1.0).opacity(1.0))
        .group_data("thumb", "has-focus-visible", |look| {
            look.scale(1.0).opacity(1.0)
        })
}

fn band_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .has_focus_visible(|look| look.z(10))
        .has_data("dragging", |look| look.z(10))
}

fn gain_label_of(gain: f64) -> String {
    if gain > 0.0 {
        return format!("+{gain} dB");
    }
    format!("{gain} dB")
}

fn gain_text_of((_formatted_value, gain, _index): (String, f64, usize)) -> String {
    gain_label_of(gain)
}

fn first_gain_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

impl PartialEq for Band {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

struct EqualizerBand {
    key: Key,
    band: &'static Band,
}

component!(EqualizerBand);

impl EqualizerBand {
    #[track_caller]
    pub fn new(band: &'static Band) -> Self {
        Self {
            key: Key::here(),
            band,
        }
    }
}

impl RenderOnce for EqualizerBand {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { band, .. } = self;

        let gain = use_signal(window, cx, || band.initial_gain);
        let current = gain();
        let slider_value = vec![current];
        let change_gain = move |values: Vec<f64>| {
            let next_gain = first_gain_of(&values);
            gain.set(next_gain);
        };
        let gain_label = gain_label_of(current);
        div()
            .look(band_look())
            .child(
                SliderPrimitive::new()
                    .look(Look::new().min_h_0().flex_1())
                    .value(slider_value)
                    .on_value_change(change_gain)
                    .min(MIN_GAIN)
                    .max(MAX_GAIN)
                    .orientation(Orientation::Vertical)
                    .child(
                        SliderControl::new().look(control_look()).child(
                            SliderTrack::new()
                                .look(track_look())
                                .child(
                                    SliderIndicator::new()
                                        .look(Look::new().bg(theme().primary).rounded_full()),
                                )
                                .child(
                                    SliderThumb::new()
                                        .look(thumb_look())
                                        .aria_label(band.name)
                                        .value_text(Callback::new(gain_text_of))
                                        .child(
                                            div()
                                                .look(value_bubble_look())
                                                .data("aria-hidden", true)
                                                .child(gain_label),
                                        ),
                                ),
                        ),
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
                    .data("aria-hidden", true)
                    .child(band.frequency),
            )
    }
}

pub struct Slider27 {
    key: Key,
}

component!(Slider27);
ndekoui_gpui::default_new!(Slider27);

#[allow(dead_code)]
impl Slider27 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider27 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().px_2())
            .role(Role::Group)
            .child(
                div()
                    .look(
                        Look::new()
                            .mb_4()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Equalizer"),
            )
            .child(
                div()
                    .look(Look::new().flex().h_48().justify_center().gap_8())
                    .children(
                        BANDS
                            .iter()
                            .map(|band| EqualizerBand::new(band).key(band.frequency)),
                    ),
            )
    }
}
