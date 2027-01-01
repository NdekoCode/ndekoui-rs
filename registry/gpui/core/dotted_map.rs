use std::sync::OnceLock;

use gpui::{BoxShadow, FontWeight, Role};
use ndekoui_gpui::icons::ink;
use ndekoui_gpui::look::Animation;
use ndekoui_gpui::prelude::*;

use crate::components::core::dotted_map_points::{
    DOTTED_MAP_BOUNDS, DOTTED_MAP_HEIGHT, DOTTED_MAP_PATH, DOTTED_MAP_WIDTH,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DottedMapMarker {
    pub lat: f64,
    pub lng: f64,
    pub label: Option<String>,
    pub pulse: Option<bool>,
}

struct PlacedMarker {
    marker: DottedMapMarker,
    x: f64,
    y: f64,
}

const EDGE: f64 = 0.5;

const VIEW_WIDTH: f64 = DOTTED_MAP_WIDTH + EDGE * 2.0;

const VIEW_HEIGHT: f64 = DOTTED_MAP_HEIGHT + EDGE * 2.0;

const DEFAULT_DOT_SIZE: f64 = 0.5;

const DEFAULT_MARKER_SIZE: f64 = 1.1;

const LONGITUDE_SPAN: f64 = DOTTED_MAP_BOUNDS.lng_max - DOTTED_MAP_BOUNDS.lng_min;

const LATITUDE_SPAN: f64 = DOTTED_MAP_BOUNDS.lat_max - DOTTED_MAP_BOUNDS.lat_min;

const PULSE_MS: u64 = 2400;

const PULSE_STAGGER_MS: usize = 450;

const PULSE_OPACITY: f32 = 0.45;

static DOTS: OnceLock<String> = OnceLock::new();

fn dots_look() -> Look {
    Look::new().text_color(theme().foreground.opacity(0.2))
}

fn label_look() -> Look {
    let theme = theme();
    let shade = gpui::black().opacity(0.06);
    let shadow = BoxShadow::new(px(0.0), px(1.0), shade).blur_radius(px(2.0));
    Look::new()
        .absolute()
        .bottom(px(8.0))
        .rounded(theme.radius_md)
        .bg(theme.popover)
        .text_color(theme.popover_foreground)
        .ring(theme.hairline, theme.border)
        .shadow_css(&[shadow])
        .px(px(6.0))
        .py(px(2.0))
        .text_size(px(11.0))
        .line_height(px(16.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .translate_x(relative(-0.5))
}

fn share_of(value: f64, span: f64) -> f32 {
    let share = (value + EDGE) / span;
    share as f32
}

fn placed(marker: DottedMapMarker) -> PlacedMarker {
    let from_west = marker.lng - DOTTED_MAP_BOUNDS.lng_min;
    let from_north = DOTTED_MAP_BOUNDS.lat_max - marker.lat;
    let across = from_west / LONGITUDE_SPAN;
    let down = from_north / LATITUDE_SPAN;
    PlacedMarker {
        marker,
        x: across * DOTTED_MAP_WIDTH,
        y: down * DOTTED_MAP_HEIGHT,
    }
}

/// One dot at each whole step of a run: the drawing of the site dashes the run instead.
fn push_run(dots: &mut String, run: &str) {
    let Some((place, length)) = run.split_once('h') else {
        return;
    };
    let Some((x, y)) = place.split_once(' ') else {
        return;
    };
    let start: f64 = x.parse().unwrap_or_default();
    let steps: u32 = length.parse().unwrap_or_default();
    for step in 0..=steps {
        let x = start + f64::from(step);
        dots.push_str(&format!("M{x} {y}h.001"));
    }
}

fn dots_path() -> &'static str {
    DOTS.get_or_init(|| {
        let mut dots = String::new();
        for run in DOTTED_MAP_PATH.split('M') {
            push_run(&mut dots, run);
        }
        dots
    })
}

fn map_drawing(dot_size: f64) -> String {
    let dots = dots_path();
    let start = -EDGE;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{start} {start} {VIEW_WIDTH} {VIEW_HEIGHT}" width="{VIEW_WIDTH}" height="{VIEW_HEIGHT}"><path d="{dots}" fill="none" stroke="#000" stroke-width="{dot_size}" stroke-linecap="round"/></svg>"##
    )
}

fn pulse_look(index: usize) -> Look {
    let delay = index * PULSE_STAGGER_MS;
    Look::new()
        .size_full()
        .rounded_full()
        .bg(theme().primary.opacity(PULSE_OPACITY))
        .animate(Animation::Ping)
        .animation_duration(PULSE_MS)
        .animation_delay(delay as u64)
}

/// A box around the middle of a marker, in shares of the map.
fn marker_box(placed: &PlacedMarker, radius: f64) -> gpui::Div {
    let left = share_of(placed.x - radius, VIEW_WIDTH);
    let top = share_of(placed.y - radius, VIEW_HEIGHT);
    let width = radius * 2.0 / VIEW_WIDTH;
    let height = radius * 2.0 / VIEW_HEIGHT;
    div()
        .absolute()
        .left(relative(left))
        .top(relative(top))
        .w(relative(width as f32))
        .h(relative(height as f32))
}

fn marker_disc(placed: &PlacedMarker, radius: f64) -> gpui::Div {
    let disc = div().size_full().rounded_full().bg(theme().primary);
    marker_box(placed, radius).child(disc)
}

fn marker_pulse(placed: &PlacedMarker, radius: f64, index: usize) -> gpui::Div {
    let wave = div().look(pulse_look(index));
    marker_box(placed, radius).child(wave)
}

/// An empty point on the marker, which the label stands on.
fn marker_label(placed: &PlacedMarker, label: &str) -> gpui::Div {
    let left = share_of(placed.x, VIEW_WIDTH);
    let top = share_of(placed.y, VIEW_HEIGHT);
    let text = SharedString::from(label.to_string());
    let label = div().look(label_look()).child(text);
    div()
        .absolute()
        .left(relative(left))
        .top(relative(top))
        .child(label)
}

pub struct DottedMap {
    key: Key,
    markers: Vec<DottedMapMarker>,
    pulse: bool,
    dot_size: f64,
    marker_size: f64,
    look: Look,
    dot_look: Look,
    label: SharedString,
}

component!(DottedMap);
ndekoui_gpui::default_new!(DottedMap);

impl DottedMap {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            markers: Vec::new(),
            pulse: false,
            dot_size: DEFAULT_DOT_SIZE,
            marker_size: DEFAULT_MARKER_SIZE,
            look: Look::new(),
            dot_look: Look::new(),
            label: SharedString::from("World map"),
        }
    }

    pub fn markers(mut self, markers: Vec<DottedMapMarker>) -> Self {
        self.markers = markers;
        self
    }

    pub fn pulse(mut self, pulse: bool) -> Self {
        self.pulse = pulse;
        self
    }

    pub fn dot_size(mut self, dot_size: f64) -> Self {
        self.dot_size = dot_size;
        self
    }

    pub fn marker_size(mut self, marker_size: f64) -> Self {
        self.marker_size = marker_size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn dot_look(mut self, look: Look) -> Self {
        self.dot_look = look;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for DottedMap {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let radius = self.marker_size / 2.0;
        let ratio = VIEW_WIDTH / VIEW_HEIGHT;
        let dots = ink(&map_drawing(self.dot_size));
        let dots = div()
            .size_full()
            .look(cn([dots_look(), self.dot_look]))
            .child(dots);
        let mut map = div()
            .id("map")
            .role(Role::Image)
            .aria_label(self.label)
            .relative()
            .w_full()
            .aspect_ratio(ratio as f32)
            .child(dots);
        let mut labels = Vec::new();
        for (index, marker) in self.markers.into_iter().enumerate() {
            let placed = placed(marker);
            let is_pulsing = placed.marker.pulse.unwrap_or(self.pulse);
            if is_pulsing && !should_reduce_motion {
                map = map.child(marker_pulse(&placed, radius, index));
            }
            map = map.child(marker_disc(&placed, radius));
            if let Some(label) = &placed.marker.label {
                labels.push(marker_label(&placed, label));
            }
        }
        let root = Look::new().relative().w_full();
        div()
            .look(cn([root, self.look]))
            .child(map)
            .children(labels)
    }
}
