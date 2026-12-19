//! The emoji of the picker, the search over them, and the hexagonal spiral
//! that places them in the field.

/// An emoji of the field: its character, its name and the words that find
/// it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmojiItem {
    pub glyph: &'static str,
    pub name: &'static str,
    pub keywords: &'static str,
}

/// A point of the field, in pixels from its centre.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cell {
    pub x: f64,
    pub y: f64,
}

/// The emoji whose name or keywords hold the query, all of them for an
/// empty one.
pub fn matching_emoji(query: &str) -> Vec<EmojiItem> {
    let trimmed = query.trim();
    let needle = trimmed.to_lowercase();
    if needle.is_empty() {
        return EMOJI.to_vec();
    }
    let matching = EMOJI.into_iter().filter(|item| {
        let words = format!("{} {}", item.name, item.keywords);
        let haystack = words.to_lowercase();
        haystack.contains(&needle)
    });
    matching.collect()
}

/// A hexagon of the grid, in axial coordinates.
#[derive(Clone, Copy)]
struct Axial {
    q: i32,
    r: i32,
}

const SIDES: [Axial; 6] = [
    Axial { q: 1, r: 0 },
    Axial { q: 1, r: -1 },
    Axial { q: 0, r: -1 },
    Axial { q: -1, r: 0 },
    Axial { q: -1, r: 1 },
    Axial { q: 0, r: 1 },
];

/// The hexagons `radius` steps from the centre, walked round the ring.
fn ring_of(radius: i32) -> Vec<Axial> {
    let mut cells = Vec::new();
    let mut q = -radius;
    let mut r = radius;
    for side in SIDES {
        for _ in 0..radius {
            cells.push(Axial { q, r });
            q += side.q;
            r += side.r;
        }
    }
    cells
}

fn pixel_of(cell: Axial, spacing: f64) -> Cell {
    let row_height = 3.0_f64.sqrt() / 2.0 * spacing;
    let q = f64::from(cell.q);
    let r = f64::from(cell.r);
    Cell {
        x: spacing * (q + r / 2.0),
        y: row_height * r,
    }
}

/// `count` places spiralling out from the centre, `spacing` pixels apart.
pub fn hex_spiral_of(count: usize, spacing: f64) -> Vec<Cell> {
    let mut axials = vec![Axial { q: 0, r: 0 }];
    let mut radius = 1;
    while axials.len() < count {
        let ring = ring_of(radius);
        axials.extend(ring);
        radius += 1;
    }
    axials.truncate(count);
    let cells = axials.into_iter().map(|cell| pixel_of(cell, spacing));
    cells.collect()
}

/// How far the farthest place lies from the centre.
pub fn reach_of(cells: &[Cell]) -> f64 {
    let reaches = cells.iter().map(|cell| cell.x.hypot(cell.y));
    reaches.fold(0.0, f64::max)
}

/// The place nearest `from` in the direction given, if one lies that way.
pub fn neighbor_index_of(
    cells: &[Cell],
    from: usize,
    direction_x: f64,
    direction_y: f64,
) -> Option<usize> {
    let origin = cells.get(from)?;
    let mut best = None;
    let mut best_score = f64::INFINITY;
    for (index, cell) in cells.iter().enumerate() {
        if index == from {
            continue;
        }
        let dx = cell.x - origin.x;
        let dy = cell.y - origin.y;
        let distance = dx.hypot(dy);
        let alignment = (dx * direction_x + dy * direction_y) / distance;
        if alignment < 0.45 {
            continue;
        }
        let score = distance * (2.0 - alignment);
        if score < best_score {
            best_score = score;
            best = Some(index);
        }
    }
    best
}

const EMOJI: [EmojiItem; 62] = [
    EmojiItem {
        glyph: "\u{1F600}",
        name: "Grinning face",
        keywords: "happy smile",
    },
    EmojiItem {
        glyph: "\u{1F602}",
        name: "Laughing",
        keywords: "joy funny tears",
    },
    EmojiItem {
        glyph: "\u{1F60A}",
        name: "Smiling face",
        keywords: "happy blush",
    },
    EmojiItem {
        glyph: "\u{1F60D}",
        name: "Heart eyes",
        keywords: "love heart adore",
    },
    EmojiItem {
        glyph: "\u{1F60E}",
        name: "Cool",
        keywords: "sunglasses",
    },
    EmojiItem {
        glyph: "\u{1F914}",
        name: "Thinking",
        keywords: "hmm wonder",
    },
    EmojiItem {
        glyph: "\u{1F62E}",
        name: "Surprised",
        keywords: "wow shock",
    },
    EmojiItem {
        glyph: "\u{1F622}",
        name: "Crying",
        keywords: "sad tear",
    },
    EmojiItem {
        glyph: "\u{1F634}",
        name: "Sleepy",
        keywords: "tired zzz",
    },
    EmojiItem {
        glyph: "\u{1F973}",
        name: "Partying face",
        keywords: "party celebrate",
    },
    EmojiItem {
        glyph: "\u{1F643}",
        name: "Upside down face",
        keywords: "silly irony",
    },
    EmojiItem {
        glyph: "\u{1F607}",
        name: "Angel",
        keywords: "innocent halo",
    },
    EmojiItem {
        glyph: "\u{1F44D}",
        name: "Thumbs up",
        keywords: "yes ok approve",
    },
    EmojiItem {
        glyph: "\u{1F44F}",
        name: "Clapping",
        keywords: "applause bravo",
    },
    EmojiItem {
        glyph: "\u{1F64C}",
        name: "Raised hands",
        keywords: "hooray praise",
    },
    EmojiItem {
        glyph: "\u{1F64F}",
        name: "Thanks",
        keywords: "please pray",
    },
    EmojiItem {
        glyph: "\u{1F440}",
        name: "Eyes",
        keywords: "look watch",
    },
    EmojiItem {
        glyph: "\u{1F4AA}",
        name: "Strong",
        keywords: "muscle power",
    },
    EmojiItem {
        glyph: "\u{1F44B}",
        name: "Waving hand",
        keywords: "hello bye hi",
    },
    EmojiItem {
        glyph: "\u{270C}\u{FE0F}",
        name: "Peace",
        keywords: "victory",
    },
    EmojiItem {
        glyph: "\u{2764}\u{FE0F}",
        name: "Red heart",
        keywords: "love heart",
    },
    EmojiItem {
        glyph: "\u{1F525}",
        name: "Fire",
        keywords: "hot lit",
    },
    EmojiItem {
        glyph: "\u{2B50}",
        name: "Star",
        keywords: "favorite",
    },
    EmojiItem {
        glyph: "\u{1F4AF}",
        name: "Hundred",
        keywords: "perfect score",
    },
    EmojiItem {
        glyph: "\u{2705}",
        name: "Check",
        keywords: "done yes",
    },
    EmojiItem {
        glyph: "\u{274C}",
        name: "Cross",
        keywords: "no wrong",
    },
    EmojiItem {
        glyph: "\u{26A1}",
        name: "Lightning",
        keywords: "fast zap power",
    },
    EmojiItem {
        glyph: "\u{1F4A1}",
        name: "Idea",
        keywords: "light bulb",
    },
    EmojiItem {
        glyph: "\u{1F3AF}",
        name: "Target",
        keywords: "goal bullseye",
    },
    EmojiItem {
        glyph: "\u{1F680}",
        name: "Rocket",
        keywords: "launch ship",
    },
    EmojiItem {
        glyph: "\u{1F389}",
        name: "Party popper",
        keywords: "tada celebrate party",
    },
    EmojiItem {
        glyph: "\u{1F3C6}",
        name: "Trophy",
        keywords: "win prize",
    },
    EmojiItem {
        glyph: "\u{1F4C5}",
        name: "Calendar",
        keywords: "date schedule",
    },
    EmojiItem {
        glyph: "\u{1F4CC}",
        name: "Pin",
        keywords: "pushpin save",
    },
    EmojiItem {
        glyph: "\u{1F4CE}",
        name: "Paperclip",
        keywords: "attach",
    },
    EmojiItem {
        glyph: "\u{1F4AC}",
        name: "Speech bubble",
        keywords: "chat comment",
    },
    EmojiItem {
        glyph: "\u{1F4C8}",
        name: "Chart up",
        keywords: "growth rise",
    },
    EmojiItem {
        glyph: "\u{1F514}",
        name: "Bell",
        keywords: "notify alert",
    },
    EmojiItem {
        glyph: "\u{1F512}",
        name: "Lock",
        keywords: "secure private",
    },
    EmojiItem {
        glyph: "\u{1F6E0}\u{FE0F}",
        name: "Tools",
        keywords: "fix build",
    },
    EmojiItem {
        glyph: "\u{1F4E6}",
        name: "Package",
        keywords: "box ship delivery",
    },
    EmojiItem {
        glyph: "\u{2615}",
        name: "Coffee",
        keywords: "tea break",
    },
    EmojiItem {
        glyph: "\u{1F355}",
        name: "Pizza",
        keywords: "food lunch",
    },
    EmojiItem {
        glyph: "\u{1F382}",
        name: "Birthday cake",
        keywords: "party sweet",
    },
    EmojiItem {
        glyph: "\u{1F30D}",
        name: "Earth",
        keywords: "world globe africa",
    },
    EmojiItem {
        glyph: "\u{1F31E}",
        name: "Sun",
        keywords: "bright day",
    },
    EmojiItem {
        glyph: "\u{1F319}",
        name: "Moon",
        keywords: "night",
    },
    EmojiItem {
        glyph: "\u{1F308}",
        name: "Rainbow",
        keywords: "colour pride",
    },
    EmojiItem {
        glyph: "\u{1F331}",
        name: "Seedling",
        keywords: "grow plant",
    },
    EmojiItem {
        glyph: "\u{1F333}",
        name: "Tree",
        keywords: "nature forest",
    },
    EmojiItem {
        glyph: "\u{1F418}",
        name: "Elephant",
        keywords: "animal",
    },
    EmojiItem {
        glyph: "\u{1F981}",
        name: "Lion",
        keywords: "animal brave",
    },
    EmojiItem {
        glyph: "\u{1F422}",
        name: "Turtle",
        keywords: "slow animal",
    },
    EmojiItem {
        glyph: "\u{2708}\u{FE0F}",
        name: "Plane",
        keywords: "travel flight",
    },
    EmojiItem {
        glyph: "\u{1F6B2}",
        name: "Bicycle",
        keywords: "bike ride",
    },
    EmojiItem {
        glyph: "\u{26BD}",
        name: "Football",
        keywords: "soccer sport",
    },
    EmojiItem {
        glyph: "\u{1F3B5}",
        name: "Music",
        keywords: "note song",
    },
    EmojiItem {
        glyph: "\u{1F4F7}",
        name: "Camera",
        keywords: "photo picture",
    },
    EmojiItem {
        glyph: "\u{1F381}",
        name: "Gift",
        keywords: "present surprise",
    },
    EmojiItem {
        glyph: "\u{1F9E0}",
        name: "Brain",
        keywords: "smart mind",
    },
    EmojiItem {
        glyph: "\u{1F91D}",
        name: "Handshake",
        keywords: "deal agree",
    },
    EmojiItem {
        glyph: "\u{1F642}",
        name: "Slight smile",
        keywords: "calm fine",
    },
];
