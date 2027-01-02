use ndekoui_gpui::prelude::*;

use crate::components::ui::slider::Slider;

use super::data::Plan;
use super::volume_model::{
    LAST_POSITION, Notch, Zone, format_volume, notches, position_of, share_of, volume_at, zones,
};

fn zone_ink_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 200, Curve::Default)
        .when_data("current", |look| {
            look.text_color(theme().foreground)
                .font_weight(FontWeight::MEDIUM)
        })
}

fn zone_name_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .left_0()
        .translate_x(relative(-0.5))
        .text_xs()
        .line_height(rems(1.0))
        .whitespace_nowrap()
}

fn anchor_style_of(share: f64) -> Look {
    let percent = share * 100.0;
    Look::new().using(move |look, vars| look.translate_x(vars.cqw(percent as f32)))
}

fn zone_center_of(zone: &Zone) -> f64 {
    let sum = zone.from + zone.to;
    let middle = sum / 2.0;
    share_of(middle)
}

fn notch_style_of(notch: &Notch) -> Look {
    let share = share_of(notch.position);
    anchor_style_of(share)
}

fn zone_style_of(zone: &Zone) -> Look {
    let center = zone_center_of(zone);
    anchor_style_of(center)
}

fn current_of(zone: &Zone, cheapest: &Plan) -> Option<&'static str> {
    let is_current = zone.plan.id == cheapest.id;
    if is_current {
        return Some("");
    }
    None
}

struct TrackNotches {
    key: Key,
}

component!(TrackNotches);

impl TrackNotches {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TrackNotches {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .container()
                    .pointer_events_none()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top_1_2()
                    .h_3()
                    .translate_y(relative(-0.5)),
            )
            .data("aria-hidden", true)
            .children(notches().iter().map(|notch| {
                div()
                    .id(notch.volume.to_string())
                    .look(cn([
                        notch_style_of(notch),
                        Look::new().absolute().top_0().bottom_0().left_0().w_0(),
                    ]))
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.35))
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .left_0()
                                .w_px()
                                .translate_x(relative(-0.5)),
                        ),
                    )
            }))
    }
}

struct ZoneNames {
    key: Key,
    cheapest: &'static Plan,
}

component!(ZoneNames);

impl ZoneNames {
    #[track_caller]
    pub fn new(cheapest: &'static Plan) -> Self {
        Self {
            key: Key::here(),
            cheapest,
        }
    }
}

impl RenderOnce for ZoneNames {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { cheapest, .. } = self;

        let look = cn([zone_name_look(), zone_ink_look()]);
        div()
            .look(Look::new().container().relative().h_5())
            .data("aria-hidden", true)
            .children(zones().iter().map(|zone| {
                div()
                    .id(zone.from.to_string())
                    .look(cn([
                        zone_style_of(zone),
                        Look::new().absolute().top_0().left_0().w_0(),
                    ]))
                    .child(
                        div()
                            .look(look.clone())
                            .data("current", current_of(zone, cheapest).is_some())
                            .data("current=false", !current_of(zone, cheapest).is_some())
                            .data("current=true", current_of(zone, cheapest).is_some())
                            .child(zone.plan.name),
                    )
            }))
    }
}

pub struct VolumeTrack {
    key: Key,
    volume: f64,
    cheapest: &'static Plan,
    on_volume_change: EventHandler<f64>,
}

component!(VolumeTrack);

#[allow(dead_code)]
impl VolumeTrack {
    #[track_caller]
    pub fn new(cheapest: &'static Plan) -> Self {
        Self {
            key: Key::here(),
            volume: 0.0,
            cheapest,
            on_volume_change: Callback::new(|_| {}),
        }
    }

    pub fn volume(mut self, volume: f64) -> Self {
        self.volume = volume;
        self
    }

    pub fn on_volume_change(mut self, on_volume_change: impl Fn(f64) + 'static) -> Self {
        self.on_volume_change = Callback::new(on_volume_change);
        self
    }
}

impl RenderOnce for VolumeTrack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            volume,
            cheapest,
            on_volume_change,
            ..
        } = self;

        let position = position_of(volume);
        let last_position = LAST_POSITION as f64;
        let spoken_value = use_callback(window, cx, {
            let cheapest = cheapest.clone();
            move |_: (String, f64, usize)| {
                let spoken_volume = format_volume(volume);
                let name = cheapest.name;
                format!("{spoken_volume} requests a month, {name} is the cheapest")
            }
        });
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(Look::new().relative())
                    .child(TrackNotches::new())
                    .child(
                        Slider::new()
                            .value(vec![position])
                            .min(0.0)
                            .max(last_position)
                            .step(1.0)
                            .thumb_labels(vec!["Requests a month".to_string()])
                            .get_aria_value_text(Callback::new(move |event| {
                                spoken_value.call(event)
                            }))
                            .on_value_change(move |values: Vec<f64>| {
                                let Some(next_position) = values.first().copied() else {
                                    return;
                                };
                                let next = volume_at(next_position);
                                on_volume_change.call(next);
                            }),
                    ),
            )
            .child(ZoneNames::new(cheapest))
    }
}
