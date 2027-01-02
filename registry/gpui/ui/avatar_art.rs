#![allow(dead_code, reason = "a screen uses only some of the parts")]

use gpui::Role;
use ndekoui_gpui::paint::picture;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::seeded::hash_of;

const SIDE: f64 = 100.0;

const SKINS: [&str; 6] = [
    "#F6D3BD", "#EBB994", "#D49A6E", "#AC7349", "#82502F", "#58351F",
];

const HAIRS: [&str; 7] = [
    "#26211F", "#5A3825", "#96552C", "#D59E4C", "#B9482F", "#8C8C96", "#3F4C8F",
];

const LINE_INK: &str = "#2A2422";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArtStyle {
    #[default]
    Face,
    Critter,
    Rings,
    Tiles,
    Initials,
    Pixel,
}

impl ArtStyle {
    pub const ALL: [Self; 6] = [
        Self::Face,
        Self::Critter,
        Self::Rings,
        Self::Tiles,
        Self::Initials,
        Self::Pixel,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Face => "Face",
            Self::Critter => "Critter",
            Self::Rings => "Rings",
            Self::Tiles => "Tiles",
            Self::Initials => "Initials",
            Self::Pixel => "Pixel",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArtPalette {
    pub name: &'static str,
    pub ground: &'static str,
    pub colors: [&'static str; 4],
}

pub static PALETTES: [ArtPalette; 6] = [
    ArtPalette {
        name: "Harbour",
        ground: "#DCE6F2",
        colors: ["#27446E", "#4F7CAC", "#E2A24B", "#C9583F"],
    },
    ArtPalette {
        name: "Orchard",
        ground: "#E3EBD5",
        colors: ["#36543B", "#76975A", "#D9893F", "#B5443C"],
    },
    ArtPalette {
        name: "Clay",
        ground: "#F2E0D3",
        colors: ["#6D3B2E", "#C46F4C", "#E3AE67", "#4E7271"],
    },
    ArtPalette {
        name: "Heather",
        ground: "#E8E1F0",
        colors: ["#4B3C73", "#8A74B8", "#D88C9A", "#5E8C94"],
    },
    ArtPalette {
        name: "Slate",
        ground: "#E2E4E8",
        colors: ["#2E3440", "#6A7385", "#9FA8B8", "#C0713F"],
    },
    ArtPalette {
        name: "Lagoon",
        ground: "#D6ECE8",
        colors: ["#1E5659", "#3F9490", "#E6B455", "#D0614F"],
    },
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArtShape {
    #[default]
    Circle,
    Rounded,
    Square,
}

impl ArtShape {
    fn radius(self) -> u32 {
        match self {
            Self::Circle => 50,
            Self::Rounded => 22,
            Self::Square => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FaceFeature {
    Skin,
    Hair,
    HairColor,
    Eyes,
    Mouth,
    Extra,
}

impl FaceFeature {
    pub const ALL: [Self; 6] = [
        Self::Skin,
        Self::Hair,
        Self::HairColor,
        Self::Eyes,
        Self::Mouth,
        Self::Extra,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Skin => "Skin",
            Self::Hair => "Hair",
            Self::HairColor => "Hair color",
            Self::Eyes => "Eyes",
            Self::Mouth => "Mouth",
            Self::Extra => "Extra",
        }
    }

    pub fn choices(self) -> &'static [&'static str] {
        match self {
            Self::Skin => &[
                "Porcelain",
                "Sand",
                "Honey",
                "Amber",
                "Chestnut",
                "Espresso",
            ],
            Self::Hair => &["Short", "Bob", "Curls", "Bun", "Buzz cut", "Long"],
            Self::HairColor => &["Black", "Brown", "Auburn", "Blond", "Red", "Grey", "Blue"],
            Self::Eyes => &["Dots", "Happy", "Wide", "Wink"],
            Self::Mouth => &["Smile", "Laugh", "Calm", "Smirk"],
            Self::Extra => &["None", "Glasses", "Earrings", "Freckles", "Beard"],
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Skin => 0,
            Self::Hair => 1,
            Self::HairColor => 2,
            Self::Eyes => 3,
            Self::Mouth => 4,
            Self::Extra => 5,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FaceChoices {
    chosen: [Option<usize>; 6],
}

impl FaceChoices {
    pub fn with(mut self, feature: FaceFeature, choice: usize) -> Self {
        self.chosen[feature.index()] = Some(choice);
        self
    }

    pub fn of(self, feature: FaceFeature, seed: &str) -> usize {
        let count = feature.choices().len();
        let chosen = self.chosen[feature.index()];
        let drawn = || picked(seed, feature.label(), count);
        chosen.unwrap_or_else(drawn).min(count - 1)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArtOptions {
    pub seed: String,
    pub style: ArtStyle,
    pub palette: Option<usize>,
    pub shape: ArtShape,
    pub face: FaceChoices,
}

impl ArtOptions {
    pub fn new(seed: impl Into<String>, style: ArtStyle) -> Self {
        Self {
            seed: seed.into(),
            style,
            ..Self::default()
        }
    }

    pub fn with_palette(self, palette: usize) -> Self {
        Self {
            palette: Some(palette),
            ..self
        }
    }

    pub fn with_shape(self, shape: ArtShape) -> Self {
        Self { shape, ..self }
    }

    pub fn with_face(self, face: FaceChoices) -> Self {
        Self { face, ..self }
    }

    pub fn palette_index(&self) -> usize {
        let count = PALETTES.len();
        let drawn = || picked(&self.seed, "palette", count);
        self.palette.unwrap_or_else(drawn).min(count - 1)
    }
}

fn picked(seed: &str, part: &str, count: usize) -> usize {
    let key = format!("{part}/{seed}/{part}");
    let hash = hash_of(&key);
    let mixed = hash ^ (hash >> 15);
    let spread = mixed.wrapping_mul(2_246_822_519);
    let settled = spread ^ (spread >> 13);
    settled as usize % count.max(1)
}

fn color_at(palette: &ArtPalette, index: usize) -> &'static str {
    palette.colors[index % palette.colors.len()]
}

pub fn initials_of(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next().and_then(|word| word.chars().next());
    let last = words.next_back().and_then(|word| word.chars().next());
    let letters = [first, last];
    let shown = letters.into_iter().flatten();
    shown.flat_map(char::to_uppercase).collect()
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn hair_behind(style: usize, color: &str) -> String {
    match style {
        1 => format!(
            "<path fill=\"{color}\" d=\"M25 46C23 22 37 14 50 14S77 22 75 46L76 63C76 71 66 71 64 65H36C34 71 24 71 24 63Z\"/>"
        ),
        3 => format!("<circle fill=\"{color}\" cx=\"50\" cy=\"14\" r=\"9\"/>"),
        5 => format!(
            "<path fill=\"{color}\" d=\"M24 48C21 22 36 13 50 13S79 22 76 48L80 84C72 90 62 88 60 80H40C38 88 28 90 20 84Z\"/>"
        ),
        _ => String::new(),
    }
}

fn hair_in_front(style: usize, color: &str) -> String {
    match style {
        0 | 3 => format!(
            "<path fill=\"{color}\" d=\"M28 45C25 24 38 17 52 17S75 26 72 45C70 37 65 33 58 31 47 35 36 33 32 35 30 38 29 41 28 45Z\"/>"
        ),
        1 => format!(
            "<path fill=\"{color}\" d=\"M29 43C28 26 39 20 50 20S72 26 71 43C63 42 56 37 51 30 47 37 38 42 29 43Z\"/>"
        ),
        2 => {
            let curls = [
                (32, 34, 8),
                (39, 25, 9),
                (50, 21, 10),
                (61, 25, 9),
                (68, 34, 8),
            ];
            curls
                .iter()
                .map(|(x, y, r)| {
                    format!("<circle fill=\"{color}\" cx=\"{x}\" cy=\"{y}\" r=\"{r}\"/>")
                })
                .collect()
        }
        4 => format!(
            "<path fill=\"{color}\" opacity=\"0.7\" d=\"M30 41C30 27 39 22 50 22S70 27 70 41C65 33 58 30 50 30S35 33 30 41Z\"/>"
        ),
        _ => format!(
            "<path fill=\"{color}\" d=\"M28 48C27 26 38 19 50 19S73 26 72 48C66 44 57 36 50 25 43 36 34 44 28 48Z\"/>"
        ),
    }
}

fn eyes_of(style: usize) -> String {
    let happy = |x: i32| {
        let start = x - 4;
        format!(
            "<path d=\"M{start} 49Q{x} 44 {} 49\" fill=\"none\" stroke=\"{LINE_INK}\" stroke-width=\"2.2\" stroke-linecap=\"round\"/>",
            x + 4
        )
    };
    let dot = |x: i32| format!("<circle cx=\"{x}\" cy=\"48\" r=\"2.4\" fill=\"{LINE_INK}\"/>");
    let wide = |x: i32| {
        format!(
            "<circle cx=\"{x}\" cy=\"48\" r=\"4.4\" fill=\"#FFF\"/><circle cx=\"{x}\" cy=\"48.4\" r=\"2.5\" fill=\"{LINE_INK}\"/>"
        )
    };
    match style {
        0 => dot(42) + &dot(58),
        1 => happy(42) + &happy(58),
        2 => wide(42) + &wide(58),
        _ => dot(42) + &happy(58),
    }
}

fn mouth_of(style: usize) -> String {
    let line = |path: &str| {
        format!(
            "<path d=\"{path}\" fill=\"none\" stroke=\"{LINE_INK}\" stroke-width=\"2\" stroke-linecap=\"round\"/>"
        )
    };
    match style {
        0 => line("M44 58Q50 64 56 58"),
        1 => {
            "<path d=\"M43 57H57C57 63 54 66 50 66S43 63 43 57Z\" fill=\"#7A2E2B\"/><path d=\"M45 57H55V59.4H45Z\" fill=\"#FFF\"/>"
                .to_string()
        }
        2 => line("M45 60H55"),
        _ => line("M45 60Q52 62 57 57"),
    }
}

fn beard_of(color: &str) -> String {
    format!(
        "<path fill=\"{color}\" d=\"M30 48C31 58 40 55 50 55S69 58 70 48C71 64 63 72 50 72S29 64 30 48Z\"/>"
    )
}

fn extra_of(style: usize, accent: &str) -> String {
    match style {
        1 => format!(
            "<g fill=\"none\" stroke=\"{LINE_INK}\" stroke-width=\"1.8\"><circle cx=\"41.5\" cy=\"48\" r=\"7\"/><circle cx=\"58.5\" cy=\"48\" r=\"7\"/><path d=\"M48.5 47Q50 45.8 51.5 47M34.5 47L30 45.5M65.5 47L70 45.5\"/></g>"
        ),
        2 => format!(
            "<circle cx=\"29.5\" cy=\"56.5\" r=\"2.4\" fill=\"{accent}\"/><circle cx=\"70.5\" cy=\"56.5\" r=\"2.4\" fill=\"{accent}\"/>"
        ),
        3 => {
            let spots = [(36, 54), (39, 56), (42, 54), (58, 54), (61, 56), (64, 54)];
            spots
                .iter()
                .map(|(x, y)| {
                    format!(
                        "<circle cx=\"{x}\" cy=\"{y}\" r=\"0.9\" fill=\"#8A4B32\" opacity=\"0.7\"/>"
                    )
                })
                .collect()
        }
        _ => String::new(),
    }
}

fn face_of(options: &ArtOptions, palette: &ArtPalette) -> String {
    let seed = &options.seed;
    let choice = |feature: FaceFeature| options.face.of(feature, seed);
    let skin = SKINS[choice(FaceFeature::Skin)];
    let hair_color = HAIRS[choice(FaceFeature::HairColor)];
    let hair = choice(FaceFeature::Hair);
    let extra = choice(FaceFeature::Extra);
    let shirt = color_at(palette, picked(seed, "shirt", 4));
    let accent = color_at(palette, 2);
    let behind = hair_behind(hair, hair_color);
    let body = format!(
        "<path fill=\"{shirt}\" d=\"M15 100C15 82 32 77 50 77S85 82 85 100Z\"/><path fill=\"{skin}\" d=\"M43 62H57V77A7 7 0 0 1 43 77Z\"/><path d=\"M43 69Q50 75 57 69V72Q50 78 43 72Z\" fill=\"#000\" opacity=\"0.1\"/>"
    );
    let head = format!(
        "<circle fill=\"{skin}\" cx=\"29.5\" cy=\"49\" r=\"4.5\"/><circle fill=\"{skin}\" cx=\"70.5\" cy=\"49\" r=\"4.5\"/><path fill=\"{skin}\" d=\"M30 42C30 28 38 22 50 22S70 28 70 42V50C70 64 61 71 50 71S30 64 30 50Z\"/>"
    );
    let has_beard = extra == 4;
    let beard = if has_beard {
        beard_of(hair_color)
    } else {
        String::new()
    };
    let front = hair_in_front(hair, hair_color);
    let nose = "<path d=\"M50 50V54.5\" stroke=\"#000\" stroke-opacity=\"0.18\" stroke-width=\"2\" stroke-linecap=\"round\"/>";
    let eyes = eyes_of(choice(FaceFeature::Eyes));
    let mouth = mouth_of(choice(FaceFeature::Mouth));
    let extras = extra_of(extra, accent);
    [
        behind.as_str(),
        body.as_str(),
        head.as_str(),
        beard.as_str(),
        front.as_str(),
        nose,
        eyes.as_str(),
        mouth.as_str(),
        extras.as_str(),
    ]
    .concat()
}

fn ears_of(style: usize, color: &str) -> String {
    match style {
        0 => format!("<path fill=\"{color}\" d=\"M22 46L25 17 45 34ZM78 46L75 17 55 34Z\"/>"),
        1 => format!(
            "<circle fill=\"{color}\" cx=\"28\" cy=\"31\" r=\"11\"/><circle fill=\"{color}\" cx=\"72\" cy=\"31\" r=\"11\"/>"
        ),
        2 => format!(
            "<ellipse fill=\"{color}\" cx=\"36\" cy=\"21\" rx=\"7\" ry=\"18\" transform=\"rotate(-10 36 21)\"/><ellipse fill=\"{color}\" cx=\"64\" cy=\"21\" rx=\"7\" ry=\"18\" transform=\"rotate(10 64 21)\"/>"
        ),
        _ => format!(
            "<path d=\"M50 34V17\" stroke=\"{color}\" stroke-width=\"4\" stroke-linecap=\"round\"/><circle fill=\"{color}\" cx=\"50\" cy=\"14\" r=\"6\"/>"
        ),
    }
}

fn critter_of(seed: &str, palette: &ArtPalette) -> String {
    let main = picked(seed, "coat", 4);
    let coat = color_at(palette, main);
    let ears = ears_of(picked(seed, "ears", 4), coat);
    let belly = palette.ground;
    let body = format!(
        "<path fill=\"{coat}\" d=\"M16 100C14 52 28 30 50 30S86 52 84 100Z\"/><ellipse cx=\"50\" cy=\"67\" rx=\"20\" ry=\"14\" fill=\"{belly}\"/>"
    );
    let gap = 11 + picked(seed, "gap", 5);
    let left = 50 - gap;
    let right = 50 + gap;
    let eye = |x: usize| {
        format!(
            "<circle cx=\"{x}\" cy=\"51\" r=\"5.5\" fill=\"#FFF\"/><circle cx=\"{x}\" cy=\"51.6\" r=\"3\" fill=\"{LINE_INK}\"/>"
        )
    };
    let smile = match picked(seed, "smile", 3) {
        0 => "M44 69Q50 75 56 69",
        1 => "M43 70Q46.5 74 50 70Q53.5 74 57 70",
        _ => "M46 71H54",
    };
    let muzzle = format!(
        "<path d=\"M46.5 62H53.5L50 66Z\" fill=\"{LINE_INK}\" stroke=\"{LINE_INK}\" stroke-width=\"1.5\" stroke-linejoin=\"round\"/><path d=\"{smile}\" fill=\"none\" stroke=\"{LINE_INK}\" stroke-width=\"2\" stroke-linecap=\"round\"/>"
    );
    [ears, body, eye(left), eye(right), muzzle].concat()
}

fn rings_of(seed: &str, palette: &ArtPalette) -> String {
    let radii = [40.0_f64, 29.0, 18.0];
    let arcs = radii.iter().enumerate().map(|(index, radius)| {
        let part = format!("ring-{index}");
        let color = color_at(palette, picked(seed, &part, 4) + index);
        let length = std::f64::consts::TAU * radius;
        let share = 0.4 + picked(seed, &format!("{part}-share"), 5) as f64 * 0.1;
        let drawn = length * share;
        let rest = length - drawn;
        let turn = picked(seed, &format!("{part}-turn"), 12) * 30;
        format!(
            "<circle cx=\"50\" cy=\"50\" r=\"{radius}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"8\" stroke-linecap=\"round\" stroke-dasharray=\"{drawn:.1} {rest:.1}\" transform=\"rotate({turn} 50 50)\"/>"
        )
    });
    let rings: String = arcs.collect();
    let core = color_at(palette, picked(seed, "core", 4));
    format!("{rings}<circle cx=\"50\" cy=\"50\" r=\"7\" fill=\"{core}\"/>")
}

fn tile_of(shape: usize, color: &str, x: f64, y: f64, side: f64) -> String {
    let end_x = x + side;
    let end_y = y + side;
    let half = side / 2.0;
    let middle_x = x + half;
    let middle_y = y + half;
    match shape {
        0 => format!(
            "<path fill=\"{color}\" d=\"M{x} {y}H{end_x}A{side} {side} 0 0 1 {x} {end_y}Z\"/>"
        ),
        1 => format!(
            "<path fill=\"{color}\" d=\"M{end_x} {end_y}H{x}A{side} {side} 0 0 1 {end_x} {y}Z\"/>"
        ),
        2 => format!("<circle fill=\"{color}\" cx=\"{middle_x}\" cy=\"{middle_y}\" r=\"{half}\"/>"),
        3 => format!("<path fill=\"{color}\" d=\"M{x} {y}H{end_x}V{middle_y}H{x}Z\"/>"),
        4 => format!("<path fill=\"{color}\" d=\"M{x} {y}H{end_x}L{x} {end_y}Z\"/>"),
        _ => String::new(),
    }
}

fn tiles_of(seed: &str, palette: &ArtPalette) -> String {
    let side = SIDE / 3.0;
    let mut tiles = String::new();
    for index in 0..9 {
        let column = index % 3;
        let row = index / 3;
        let shape = picked(seed, &format!("tile-{index}"), 6);
        let color = color_at(palette, picked(seed, &format!("paint-{index}"), 4));
        let x = f64::from(column) * side;
        let y = f64::from(row) * side;
        tiles.push_str(&tile_of(shape, color, x, y, side));
    }
    tiles
}

fn pattern_of(style: usize, color: &str) -> String {
    match style {
        0 => (0..8)
            .map(|index| {
                let start = index * 24 - 60;
                let end = start + 100;
                format!("<path d=\"M{start} 100L{end} 0\" stroke=\"{color}\" stroke-width=\"8\"/>")
            })
            .collect(),
        1 => (0..5)
            .map(|index| {
                let y = index * 24 + 2;
                format!(
                    "<path d=\"M-10 {y}Q5 {} 20 {y}T50 {y}T80 {y}T110 {y}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"6\"/>",
                    y - 12
                )
            })
            .collect(),
        2 => (1..5)
            .map(|index| {
                let radius = index * 22;
                format!(
                    "<circle cx=\"0\" cy=\"100\" r=\"{radius}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"8\"/>"
                )
            })
            .collect(),
        _ => format!("<path fill=\"{color}\" d=\"M0 0H100L0 100Z\"/>"),
    }
}

fn initials_art_of(seed: &str, palette: &ArtPalette) -> String {
    let ground = color_at(palette, picked(seed, "ground", 2));
    let pattern = pattern_of(picked(seed, "pattern", 4), "#FFFFFF");
    let letters = escaped(&initials_of(seed));
    format!(
        "<path fill=\"{ground}\" d=\"M0 0H100V100H0Z\"/><g opacity=\"0.12\">{pattern}</g><text x=\"50\" y=\"51\" fill=\"#FFF\" font-family=\"ui-sans-serif,system-ui,sans-serif\" font-size=\"40\" font-weight=\"600\" text-anchor=\"middle\" dominant-baseline=\"central\">{letters}</text>"
    )
}

fn pixels_of(seed: &str, palette: &ArtPalette) -> String {
    let main = color_at(palette, picked(seed, "main", 4));
    let second = color_at(palette, picked(seed, "main", 4) + 1);
    let side = 12;
    let mut pixels = String::new();
    for index in 0..18 {
        let column = index % 3;
        let row = index / 3;
        let roll = picked(seed, &format!("pixel-{index}"), 5);
        let fill = match roll {
            0 | 1 => main,
            2 => second,
            _ => continue,
        };
        let y = 14 + row * side;
        let left = 14 + column * side;
        let right = 14 + (5 - column) * side;
        for x in [left, right] {
            let pixel = format!("<path fill=\"{fill}\" d=\"M{x} {y}h12v12h-12Z\"/>");
            pixels.push_str(&pixel);
        }
    }
    format!("<g shape-rendering=\"crispEdges\">{pixels}</g>")
}

fn drawing_of(options: &ArtOptions, palette: &ArtPalette) -> String {
    let seed = options.seed.as_str();
    match options.style {
        ArtStyle::Face => face_of(options, palette),
        ArtStyle::Critter => critter_of(seed, palette),
        ArtStyle::Rings => rings_of(seed, palette),
        ArtStyle::Tiles => tiles_of(seed, palette),
        ArtStyle::Initials => initials_art_of(seed, palette),
        ArtStyle::Pixel => pixels_of(seed, palette),
    }
}

pub fn avatar_svg(options: &ArtOptions, size: u32) -> String {
    let palette = &PALETTES[options.palette_index()];
    let ground = palette.ground;
    let drawing = drawing_of(options, palette);
    let radius = options.shape.radius();
    let clip = format!("art-{radius}");
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 100 100\" width=\"{size}\" height=\"{size}\"><clipPath id=\"{clip}\"><rect width=\"100\" height=\"100\" rx=\"{radius}\"/></clipPath><g clip-path=\"url(#{clip})\"><path fill=\"{ground}\" d=\"M0 0H100V100H0Z\"/>{drawing}</g></svg>"
    )
}

pub fn avatar_data_url(options: &ArtOptions, size: u32) -> String {
    let svg = avatar_svg(options, size);
    let encoded = svg
        .replace('%', "%25")
        .replace('#', "%23")
        .replace('"', "'")
        .replace('<', "%3C")
        .replace('>', "%3E");
    format!("data:image/svg+xml;charset=utf-8,{encoded}")
}

fn art(shape: ArtShape) -> Look {
    let art = Look::new().size_16().flex_shrink_0();
    if shape == ArtShape::Circle {
        return art.rounded_full();
    }
    art
}

pub struct AvatarArt {
    key: Key,
    options: ArtOptions,
    label: Option<SharedString>,
    look: Look,
}

component!(AvatarArt);
ndekoui_gpui::default_new!(AvatarArt);

impl AvatarArt {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            options: ArtOptions::default(),
            label: None,
            look: Look::new(),
        }
    }

    pub fn options(mut self, options: ArtOptions) -> Self {
        self.options = options;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for AvatarArt {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = cn([art(self.options.shape), self.look]);
        let options = self.options;
        let drawing = picture(move |size, _| {
            let side = f32::from(size.width).round();
            avatar_svg(&options, side as u32)
        });
        div()
            .id("avatar-art")
            .look(look)
            .when_some(self.label, |art, label| {
                art.role(Role::Image).aria_label(label)
            })
            .child(drawing)
    }
}
