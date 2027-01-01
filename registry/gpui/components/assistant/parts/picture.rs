use ndekoui_gpui::css::css_color;
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

const VIEW_BOX: &str = "0 0 160 120";

fn picture_look() -> Look {
    Look::new()
        .block()
        .aspect_ratio(4.0 / 3.0)
        .w_full()
        .rounded_inherit()
}

const SERIES: [&str; 5] = [
    "var(--series-1)",
    "var(--series-2)",
    "var(--series-3)",
    "var(--series-4)",
    "var(--series-5)",
];

#[derive(Clone, PartialEq)]
struct Scene {
    sky: String,
    sun: String,
    sun_x: u32,
    sun_y: u32,
    sun_radius: u32,
    hills: [(String, String); 3],
}

fn drawn(seed: u32, salt: u32, below: u32) -> u32 {
    let mut value = seed.wrapping_mul(2_654_435_761);
    value ^= salt.wrapping_mul(2_246_822_519);
    value ^= value >> 15;
    value = value.wrapping_mul(3_266_489_917);
    value ^= value >> 13;
    value % below
}

fn tint_of(color: &str, percent: u32) -> String {
    format!("color-mix(in oklab, {color} {percent}%, var(--card))")
}

fn hill_path(seed: u32, salt: u32, base: u32) -> String {
    let left = base + drawn(seed, salt, 16);
    let first = base - drawn(seed, salt + 1, 34);
    let second = base + drawn(seed, salt + 2, 18);
    let right = base - drawn(seed, salt + 3, 14);
    format!("M0 {left} C 40 {first}, 90 {second}, 160 {right} V 120 H 0 Z")
}

fn scene_of(seed: u32) -> Scene {
    let first = drawn(seed, 1, 5) as usize;
    let gap = 1 + drawn(seed, 2, 4) as usize;
    let second = (first + gap) % SERIES.len();
    let land = SERIES[first];
    let light = SERIES[second];
    Scene {
        sky: tint_of(light, 18),
        sun: tint_of(light, 70),
        sun_x: 24 + drawn(seed, 3, 112),
        sun_y: 20 + drawn(seed, 4, 34),
        sun_radius: 8 + drawn(seed, 5, 14),
        hills: [
            (hill_path(seed, 10, 72), tint_of(land, 32)),
            (hill_path(seed, 20, 90), tint_of(land, 55)),
            (hill_path(seed, 30, 106), tint_of(land, 80)),
        ],
    }
}

fn picture_style_of(sky: &str) -> Look {
    Look::new().bg(css_color(sky))
}

pub struct Picture {
    key: Key,
    seed: u32,
    label: String,
    look: Option<Look>,
}

component!(Picture);
ndekoui_gpui::default_new!(Picture);

#[allow(dead_code)]
impl Picture {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            seed: 0,
            label: String::new(),
            look: None,
        }
    }

    pub fn seed(mut self, seed: u32) -> Self {
        self.seed = seed;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for Picture {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            seed, label, look, ..
        } = self;

        let scene = scene_of(seed);
        let extra = look.unwrap_or_default();
        paint::vector_in(VIEW_BOX)
            .look(cn([
                cn([picture_look(), extra]),
                picture_style_of(&scene.sky),
            ]))
            .aria_label(label)
            .covering()
            .shape(
                paint::circle(
                    scene.sun_x as f32,
                    scene.sun_y as f32,
                    scene.sun_radius as f32,
                )
                .look(Look::new().fill(css_color(&scene.sun))),
            )
            .shapes(
                scene
                    .hills
                    .iter()
                    .enumerate()
                    .map(|(_, (d, fill))| paint::path(d).look(Look::new().fill(css_color(&fill)))),
            )
    }
}
