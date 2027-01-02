use ndekoui_gpui::css::css_color;
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Cutout,
    Orbit,
    Weave,
    Skyline,
}

pub const STYLES: [Style; 4] = [Style::Cutout, Style::Orbit, Style::Weave, Style::Skyline];

impl Style {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cutout => "Cutout",
            Self::Orbit => "Orbit",
            Self::Weave => "Weave",
            Self::Skyline => "Skyline",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ratio {
    Square,
    Wide,
    Tall,
}

pub const RATIOS: [Ratio; 3] = [Ratio::Square, Ratio::Wide, Ratio::Tall];

impl Ratio {
    pub fn id(self) -> &'static str {
        match self {
            Self::Square => "1:1",
            Self::Wide => "4:3",
            Self::Tall => "3:4",
        }
    }

    pub fn size(self) -> (u32, u32) {
        match self {
            Self::Square => (120, 120),
            Self::Wide => (160, 120),
            Self::Tall => (120, 160),
        }
    }
}

pub static PALETTES: [(&str, [&str; 3]); 4] = [
    (
        "Harbour",
        ["var(--series-1)", "var(--series-2)", "var(--series-5)"],
    ),
    (
        "Orchard",
        ["var(--series-3)", "var(--series-4)", "var(--series-2)"],
    ),
    (
        "Dusk",
        ["var(--series-5)", "var(--series-1)", "var(--series-4)"],
    ),
    (
        "Market",
        ["var(--series-4)", "var(--series-2)", "var(--series-3)"],
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub style: Style,
    pub ratio: Ratio,
    pub palette: usize,
    pub detail: u32,
}

#[derive(Clone)]
pub struct Shape {
    pub path: String,
    pub fill: Look,
}

#[derive(Clone)]
struct Dice {
    state: u32,
}

impl Dice {
    fn new(seed: u32) -> Self {
        let state = seed.wrapping_mul(2_654_435_761).wrapping_add(97);
        Self { state }
    }

    fn roll(&mut self, below: u32) -> u32 {
        let mut value = self.state.wrapping_add(1_831_565_813);
        self.state = value;
        value = (value ^ (value >> 15)).wrapping_mul(value | 1);
        value ^= value.wrapping_add((value ^ (value >> 7)).wrapping_mul(value | 61));
        let mixed = value ^ (value >> 14);
        mixed % below.max(1)
    }

    fn between(&mut self, low: u32, high: u32) -> f64 {
        let span = high.saturating_sub(low) + 1;
        f64::from(low + self.roll(span))
    }

    fn tone(&mut self, recipe: &Recipe) -> Look {
        let color = PALETTES[recipe.palette].1[self.roll(3) as usize];
        let strength = [90, 65, 42, 26][self.roll(4) as usize];
        tint_of(color, strength)
    }
}

fn tint_of(color: &str, percent: u32) -> Look {
    let share = percent as f32 / 100.0;
    Look::new().fill(mix(css_color(color), theme().card, share))
}

fn box_path(x: f64, y: f64, width: f64, height: f64) -> String {
    format!("M{x:.1} {y:.1}h{width:.1}v{height:.1}h-{width:.1}Z")
}

fn disc_path(x: f64, y: f64, radius: f64) -> String {
    let left = x - radius;
    let across = radius * 2.0;
    format!(
        "M{left:.1} {y:.1}a{radius:.1} {radius:.1} 0 1 0 {across:.1} 0a{radius:.1} {radius:.1} 0 1 0 -{across:.1} 0Z"
    )
}

fn leaf_path(dice: &mut Dice, x: f64, y: f64, reach: f64) -> String {
    let corners = 6 + dice.roll(3);
    let turn = std::f64::consts::TAU / f64::from(corners);
    let mut points = Vec::new();
    for corner in 0..corners {
        let angle = turn * f64::from(corner);
        let share = dice.between(62, 118) / 100.0;
        let px = x + angle.cos() * reach * share;
        let py = y + angle.sin() * reach * share;
        points.push((px, py));
    }
    let count = points.len();
    let start = middle_of(points[count - 1], points[0]);
    let mut path = format!("M{:.1} {:.1}", start.0, start.1);
    for index in 0..count {
        let corner = points[index];
        let next = points[(index + 1) % count];
        let end = middle_of(corner, next);
        let curve = format!("Q{:.1} {:.1} {:.1} {:.1}", corner.0, corner.1, end.0, end.1);
        path.push_str(&curve);
    }
    path.push('Z');
    path
}

fn middle_of(first: (f64, f64), second: (f64, f64)) -> (f64, f64) {
    let x = f64::midpoint(first.0, second.0);
    let y = f64::midpoint(first.1, second.1);
    (x, y)
}

pub fn shapes_of(seed: u32, recipe: &Recipe) -> Vec<Shape> {
    let mut dice = Dice::new(seed);
    let (width, height) = recipe.ratio.size();
    let ground = PALETTES[recipe.palette].1[dice.roll(3) as usize];
    let mut shapes = vec![Shape {
        path: box_path(0.0, 0.0, f64::from(width), f64::from(height)),
        fill: tint_of(ground, 14),
    }];
    let drawn = match recipe.style {
        Style::Cutout => cutout_of(&mut dice, recipe),
        Style::Orbit => orbit_of(&mut dice, recipe),
        Style::Weave => weave_of(&mut dice, recipe),
        Style::Skyline => skyline_of(&mut dice, recipe),
    };
    shapes.extend(drawn);
    shapes
}

fn cutout_of(dice: &mut Dice, recipe: &Recipe) -> Vec<Shape> {
    let (width, height) = recipe.ratio.size();
    let count = 3 + recipe.detail;
    let mut shapes = Vec::new();
    for place in 0..count {
        let x = dice.between(0, width);
        let y = dice.between(0, height);
        let most = 58_u32.saturating_sub(place * 5).max(12);
        let reach = dice.between(most / 2, most);
        shapes.push(Shape {
            path: leaf_path(dice, x, y, reach),
            fill: dice.tone(recipe),
        });
    }
    shapes
}

fn orbit_of(dice: &mut Dice, recipe: &Recipe) -> Vec<Shape> {
    let (width, height) = recipe.ratio.size();
    let x = dice.between(width / 4, width * 3 / 4);
    let y = dice.between(height / 4, height * 3 / 4);
    let rings = 4 + recipe.detail / 2;
    let widest = f64::from(width.max(height)) * 0.62;
    let mut shapes = Vec::new();
    for ring in 0..rings {
        let share = 1.0 - f64::from(ring) / f64::from(rings);
        shapes.push(Shape {
            path: disc_path(x, y, widest * share),
            fill: dice.tone(recipe),
        });
    }
    for _ in 0..recipe.detail {
        let moon_x = dice.between(6, width - 6);
        let moon_y = dice.between(6, height - 6);
        let radius = dice.between(2, 9);
        shapes.push(Shape {
            path: disc_path(moon_x, moon_y, radius),
            fill: dice.tone(recipe),
        });
    }
    shapes
}

fn weave_of(dice: &mut Dice, recipe: &Recipe) -> Vec<Shape> {
    let (width, height) = recipe.ratio.size();
    let side = match recipe.detail {
        0..=3 => 40,
        4..=6 => 20,
        _ => 10,
    };
    let mut shapes = Vec::new();
    for row in 0..height / side {
        for column in 0..width / side {
            let x = f64::from(column * side);
            let y = f64::from(row * side);
            shapes.push(Shape {
                path: tile_path(dice.roll(5), x, y, f64::from(side)),
                fill: dice.tone(recipe),
            });
        }
    }
    shapes
}

fn tile_path(kind: u32, x: f64, y: f64, side: f64) -> String {
    let right = x + side;
    let bottom = y + side;
    match kind {
        0 => format!("M{x} {y}H{right}A{side} {side} 0 0 1 {x} {bottom}Z"),
        1 => format!("M{right} {y}V{bottom}A{side} {side} 0 0 1 {x} {y}Z"),
        2 => format!("M{right} {bottom}H{x}A{side} {side} 0 0 1 {right} {y}Z"),
        3 => format!("M{x} {bottom}V{y}A{side} {side} 0 0 1 {right} {bottom}Z"),
        _ => box_path(x, y, side, side),
    }
}

fn skyline_of(dice: &mut Dice, recipe: &Recipe) -> Vec<Shape> {
    let (width, height) = recipe.ratio.size();
    let sun_x = dice.between(20, width - 20);
    let sun_y = dice.between(18, height / 2);
    let sun_radius = dice.between(8, 20);
    let mut shapes = vec![Shape {
        path: disc_path(sun_x, sun_y, sun_radius),
        fill: dice.tone(recipe),
    }];
    for layer in 0..3 {
        let narrowest = 26_u32.saturating_sub(recipe.detail * 2);
        let mut x = 0.0;
        let fill = dice.tone(recipe);
        while x < f64::from(width) {
            let tower = dice.between(narrowest / 2 + 2, narrowest + 4);
            let top = height * (4 + layer * 2) / 12 + dice.roll(height / 4);
            let y = f64::from(top.min(height - 4));
            let shown = tower.min(f64::from(width) - x);
            shapes.push(Shape {
                path: box_path(x, y, shown, f64::from(height) - y),
                fill: fill.clone(),
            });
            x += tower;
        }
    }
    shapes
}
