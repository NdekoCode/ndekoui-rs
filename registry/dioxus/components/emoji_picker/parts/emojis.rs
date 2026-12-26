#![allow(dead_code, reason = "an item uses only some of the helpers")]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Emoji {
    pub glyph: &'static str,
    pub name: &'static str,
    pub words: &'static str,
    pub has_tone: bool,
}

pub struct Category {
    pub name: &'static str,
    pub emojis: &'static [Emoji],
}

const fn emoji(
    glyph: &'static str,
    name: &'static str,
    words: &'static str,
    has_tone: bool,
) -> Emoji {
    Emoji {
        glyph,
        name,
        words,
        has_tone,
    }
}

const SMILEYS: [Emoji; 32] = [
    emoji("😀", "grinning face", "", false),
    emoji("😃", "smiling open mouth", "", false),
    emoji("😄", "smiling open mouth and smiling eyes", "", false),
    emoji("😁", "grinning smiling eyes", "", false),
    emoji("😅", "smiling open mouth and cold sweat", "", false),
    emoji("😂", "with tears of joy", "laugh lol", false),
    emoji("🙂", "slightly smiling face", "", false),
    emoji("🙃", "upside down face", "", false),
    emoji("😉", "winking face", "", false),
    emoji("😊", "smiling smiling eyes", "", false),
    emoji("😍", "smiling heart shaped eyes", "love", false),
    emoji("😘", "throwing a kiss", "", false),
    emoji("😋", "savouring delicious food", "", false),
    emoji("😎", "smiling sunglasses", "", false),
    emoji("🤓", "nerd face", "", false),
    emoji("🤔", "thinking face", "hmm", false),
    emoji("🤨", "with one eyebrow raised", "", false),
    emoji("😐", "neutral face", "", false),
    emoji("😴", "sleeping face", "", false),
    emoji("😌", "relieved face", "", false),
    emoji("😔", "pensive face", "", false),
    emoji("😢", "crying face", "sad", false),
    emoji("😭", "loudly crying face", "sad", false),
    emoji("😤", "with look of triumph", "", false),
    emoji("😡", "pouting face", "mad angry", false),
    emoji("😱", "screaming in fear", "", false),
    emoji("🥳", "with party horn and party hat", "party", false),
    emoji("🤯", "shocked exploding head", "", false),
    emoji("🤗", "hugging face", "", false),
    emoji("🫠", "melting face", "", false),
    emoji("😬", "grimacing face", "", false),
    emoji("🤒", "with thermometer", "", false),
];

const PEOPLE: [Emoji; 24] = [
    emoji("👋", "waving hand", "", true),
    emoji("✋", "raised hand", "", true),
    emoji("👌", "ok hand", "", true),
    emoji("🤟", "i love you hand", "", true),
    emoji("🤞", "hand with index and middle fingers crossed", "", true),
    emoji("👍", "thumbs up", "yes agree like", true),
    emoji("👎", "thumbs down", "no disagree", true),
    emoji("✊", "raised fist", "", true),
    emoji("👏", "clapping hands", "clap bravo", true),
    emoji("🙌", "person raising both hands in celebration", "", true),
    emoji("🙏", "person with folded hands", "please thanks", true),
    emoji("💪", "flexed biceps", "", true),
    emoji("👀", "eyes", "look watching", false),
    emoji("🧠", "brain", "", false),
    emoji("👶", "baby", "", true),
    emoji("🧑", "adult", "", true),
    emoji("👩", "woman", "", true),
    emoji("👨", "man", "", true),
    emoji("🧓", "older adult", "", true),
    emoji("💁", "information desk person", "", true),
    emoji("🙋", "happy person raising one hand", "", true),
    emoji("🤷", "shrug", "", true),
    emoji("🏃", "runner", "", true),
    emoji("💃", "dancer", "", true),
];

const NATURE: [Emoji; 24] = [
    emoji("🐶", "dog face", "dog", false),
    emoji("🐱", "cat face", "cat", false),
    emoji("🐭", "mouse face", "", false),
    emoji("🦊", "fox face", "", false),
    emoji("🐻", "bear face", "", false),
    emoji("🐼", "panda face", "", false),
    emoji("🐸", "frog face", "", false),
    emoji("🐵", "monkey face", "", false),
    emoji("🐔", "chicken", "", false),
    emoji("🐧", "penguin", "", false),
    emoji("🦉", "owl", "", false),
    emoji("🐝", "honeybee", "", false),
    emoji("🦋", "butterfly", "", false),
    emoji("🐢", "turtle", "", false),
    emoji("🐙", "octopus", "", false),
    emoji("🐳", "spouting whale", "", false),
    emoji("🌵", "cactus", "", false),
    emoji("🌲", "evergreen tree", "", false),
    emoji("🌱", "seedling", "plant grow", false),
    emoji("🍀", "four leaf clover", "", false),
    emoji("🌻", "sunflower", "", false),
    emoji("🌙", "crescent moon", "", false),
    emoji("🌈", "rainbow", "", false),
    emoji("🔥", "fire", "hot lit", false),
];

const FOOD: [Emoji; 24] = [
    emoji("🍎", "red apple", "", false),
    emoji("🍌", "banana", "", false),
    emoji("🍇", "grapes", "", false),
    emoji("🍓", "strawberry", "", false),
    emoji("🍒", "cherries", "", false),
    emoji("🍑", "peach", "", false),
    emoji("🥑", "avocado", "", false),
    emoji("🥕", "carrot", "", false),
    emoji("🌽", "ear of maize", "", false),
    emoji("🍞", "bread", "", false),
    emoji("🧀", "cheese wedge", "", false),
    emoji("🍳", "cooking", "", false),
    emoji("🍔", "hamburger", "", false),
    emoji("🍕", "slice of pizza", "", false),
    emoji("🌮", "taco", "", false),
    emoji("🍜", "steaming bowl", "", false),
    emoji("🍣", "sushi", "", false),
    emoji("🍪", "cookie", "", false),
    emoji("🎂", "birthday cake", "cake", false),
    emoji("🍫", "chocolate bar", "", false),
    emoji("☕", "hot beverage", "coffee tea", false),
    emoji("🍵", "teacup without handle", "", false),
    emoji("🍷", "wine glass", "", false),
    emoji("🧂", "salt shaker", "", false),
];

const ACTIVITIES: [Emoji; 16] = [
    emoji("⚽", "soccer ball", "", false),
    emoji("🏀", "basketball and hoop", "", false),
    emoji("🎾", "tennis racquet and ball", "", false),
    emoji("🏐", "volleyball", "", false),
    emoji("🏆", "trophy", "", false),
    emoji("🎯", "direct hit", "", false),
    emoji("🎲", "game die", "", false),
    emoji("🎮", "video game", "", false),
    emoji("🎨", "artist palette", "", false),
    emoji("🎸", "guitar", "", false),
    emoji("🎹", "musical keyboard", "", false),
    emoji("🎧", "headphone", "", false),
    emoji("🎉", "party popper", "party tada celebrate", false),
    emoji("🎁", "wrapped present", "", false),
    emoji("🎈", "balloon", "", false),
    emoji("🧩", "jigsaw puzzle piece", "", false),
];

const TRAVEL: [Emoji; 16] = [
    emoji("🚗", "automobile", "", false),
    emoji("🚲", "bicycle", "", false),
    emoji("🚌", "bus", "", false),
    emoji("🚆", "train", "", false),
    emoji("🚀", "rocket", "ship launch", false),
    emoji("🚢", "ship", "", false),
    emoji("🏠", "house building", "", false),
    emoji("🏢", "office building", "", false),
    emoji("⛺", "tent", "", false),
    emoji("🎡", "ferris wheel", "", false),
    emoji("🏝", "desert island", "", false),
    emoji("🌋", "volcano", "", false),
    emoji("🌍", "earth globe europe africa", "", false),
    emoji("🧭", "compass", "", false),
    emoji("⛵", "sailboat", "", false),
    emoji("🛸", "flying saucer", "", false),
];

const OBJECTS: [Emoji; 24] = [
    emoji("⌚", "watch", "", false),
    emoji("📱", "mobile phone", "", false),
    emoji("💻", "personal computer", "", false),
    emoji("📷", "camera", "", false),
    emoji("💡", "electric light bulb", "idea", false),
    emoji("🔧", "wrench", "", false),
    emoji("🔨", "hammer", "", false),
    emoji("🧪", "test tube", "", false),
    emoji("📦", "package", "", false),
    emoji("📌", "pushpin", "pin", false),
    emoji("📎", "paperclip", "", false),
    emoji("📝", "memo", "", false),
    emoji("📚", "books", "", false),
    emoji("📅", "calendar", "", false),
    emoji("🔒", "lock", "", false),
    emoji("🔑", "key", "", false),
    emoji("📣", "cheering megaphone", "", false),
    emoji("💬", "speech balloon", "", false),
    emoji("💰", "money bag", "", false),
    emoji("🧾", "receipt", "", false),
    emoji("🧲", "magnet", "", false),
    emoji("🪴", "potted plant", "", false),
    emoji("🔔", "bell", "", false),
    emoji("📁", "file folder", "", false),
];

const SYMBOLS: [Emoji; 16] = [
    emoji("✅", "check", "done ok", false),
    emoji("❌", "cross", "no wrong", false),
    emoji("❓", "question", "", false),
    emoji("❗", "exclamation", "", false),
    emoji("💯", "hundred points", "hundred perfect", false),
    emoji("⭐", "white medium star", "favorite", false),
    emoji("⚡", "high voltage", "", false),
    emoji("🔴", "large red circle", "", false),
    emoji("🟠", "large orange circle", "", false),
    emoji("🟡", "large yellow circle", "", false),
    emoji("🟢", "large green circle", "", false),
    emoji("🔵", "large blue circle", "", false),
    emoji("🟣", "large purple circle", "", false),
    emoji("🖤", "black heart", "love", false),
    emoji("💚", "green heart", "love", false),
    emoji("💙", "blue heart", "love", false),
];

pub static CATEGORIES: [Category; 8] = [
    Category {
        name: "Smileys",
        emojis: &SMILEYS,
    },
    Category {
        name: "People",
        emojis: &PEOPLE,
    },
    Category {
        name: "Nature",
        emojis: &NATURE,
    },
    Category {
        name: "Food",
        emojis: &FOOD,
    },
    Category {
        name: "Activities",
        emojis: &ACTIVITIES,
    },
    Category {
        name: "Travel",
        emojis: &TRAVEL,
    },
    Category {
        name: "Objects",
        emojis: &OBJECTS,
    },
    Category {
        name: "Symbols",
        emojis: &SYMBOLS,
    },
];

pub const TONES: [(&str, &str); 6] = [
    ("Default", ""),
    ("Light", "\u{1F3FB}"),
    ("Medium light", "\u{1F3FC}"),
    ("Medium", "\u{1F3FD}"),
    ("Medium dark", "\u{1F3FE}"),
    ("Dark", "\u{1F3FF}"),
];

pub const PER_ROW: usize = 8;

pub const CELL_PX: f64 = 36.0;

pub const HEADING_PX: f64 = 28.0;

pub const VIEW_PX: f64 = 252.0;

const RECENTS_KEPT: usize = 16;

pub fn all_emojis() -> impl Iterator<Item = Emoji> {
    CATEGORIES
        .iter()
        .flat_map(|category| category.emojis.iter().copied())
}

pub fn emoji_of(glyph: &str) -> Option<Emoji> {
    all_emojis().find(|emoji| emoji.glyph == glyph)
}

pub fn name_of(glyph: &str) -> &'static str {
    let base = without_tone(glyph);
    let found = emoji_of(&base);
    found.map(|emoji| emoji.name).unwrap_or("emoji")
}

pub fn without_tone(glyph: &str) -> String {
    let kept = glyph
        .chars()
        .filter(|letter| !('\u{1F3FB}'..='\u{1F3FF}').contains(letter));
    kept.collect()
}

pub fn toned(emoji: Emoji, tone: usize) -> String {
    let (_, modifier) = TONES[tone];
    if !emoji.has_tone {
        return emoji.glyph.to_string();
    }
    format!("{}{modifier}", emoji.glyph)
}

pub fn remembered(recents: &[Emoji], emoji: Emoji) -> Vec<Emoji> {
    let others = recents.iter().copied().filter(|kept| *kept != emoji);
    let mut next = vec![emoji];
    next.extend(others);
    next.truncate(RECENTS_KEPT);
    next
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub name: &'static str,
    pub emojis: Vec<Emoji>,
}

fn matches(emoji: Emoji, query: &str) -> bool {
    let mut words = query.split_whitespace();
    words.all(|word| emoji.name.contains(word) || emoji.words.contains(word))
}

pub fn sections_of(query: &str, recents: &[Emoji]) -> Vec<Section> {
    let query = query.trim().to_lowercase();
    if !query.is_empty() {
        let found: Vec<Emoji> = all_emojis()
            .filter(|emoji| matches(*emoji, &query))
            .collect();
        if found.is_empty() {
            return Vec::new();
        }
        return vec![Section {
            name: "Results",
            emojis: found,
        }];
    }
    let mut sections = Vec::new();
    if !recents.is_empty() {
        sections.push(Section {
            name: "Recent",
            emojis: recents.to_vec(),
        });
    }
    let categories = CATEGORIES.iter().map(|category| Section {
        name: category.name,
        emojis: category.emojis.to_vec(),
    });
    sections.extend(categories);
    sections
}

fn section_height(section: &Section) -> f64 {
    let rows = section.emojis.len().div_ceil(PER_ROW);
    HEADING_PX + rows as f64 * CELL_PX
}

pub fn top_of(sections: &[Section], index: usize) -> f64 {
    sections[..index].iter().map(section_height).sum()
}

pub fn section_at(sections: &[Section], scroll_top: f64) -> usize {
    let mut starts =
        (0..sections.len()).filter(|index| top_of(sections, *index) <= scroll_top + 1.0);
    starts.next_back().unwrap_or(0)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Spot {
    pub section: usize,
    pub index: usize,
}

pub fn emoji_at(sections: &[Section], spot: Spot) -> Option<Emoji> {
    let section = sections.get(spot.section)?;
    section.emojis.get(spot.index).copied()
}

fn spot_above(sections: &[Section], spot: Spot) -> Spot {
    if spot.index >= PER_ROW {
        return Spot {
            index: spot.index - PER_ROW,
            ..spot
        };
    }
    if spot.section == 0 {
        return spot;
    }
    let section = spot.section - 1;
    let count = sections[section].emojis.len();
    let last_row = (count - 1) / PER_ROW * PER_ROW;
    let index = last_row + spot.index;
    Spot {
        section,
        index: index.min(count - 1),
    }
}

fn spot_below(sections: &[Section], spot: Spot) -> Spot {
    let count = sections[spot.section].emojis.len();
    let row = spot.index / PER_ROW;
    let last_row = (count - 1) / PER_ROW;
    if row < last_row {
        let index = spot.index + PER_ROW;
        return Spot {
            index: index.min(count - 1),
            ..spot
        };
    }
    let is_last = spot.section + 1 == sections.len();
    if is_last {
        return spot;
    }
    let section = spot.section + 1;
    let column = spot.index % PER_ROW;
    let last = sections[section].emojis.len() - 1;
    Spot {
        section,
        index: column.min(last),
    }
}

fn spot_before(sections: &[Section], spot: Spot) -> Spot {
    if spot.index > 0 {
        return Spot {
            index: spot.index - 1,
            ..spot
        };
    }
    if spot.section == 0 {
        return spot;
    }
    let section = spot.section - 1;
    Spot {
        section,
        index: sections[section].emojis.len() - 1,
    }
}

fn spot_after(sections: &[Section], spot: Spot) -> Spot {
    let count = sections[spot.section].emojis.len();
    if spot.index + 1 < count {
        return Spot {
            index: spot.index + 1,
            ..spot
        };
    }
    let is_last = spot.section + 1 == sections.len();
    if is_last {
        return spot;
    }
    Spot {
        section: spot.section + 1,
        index: 0,
    }
}

pub fn moved_spot(sections: &[Section], spot: Spot, key: &str) -> Option<Spot> {
    let is_known = emoji_at(sections, spot).is_some();
    if !is_known {
        return None;
    }
    match key {
        "ArrowUp" => Some(spot_above(sections, spot)),
        "ArrowDown" => Some(spot_below(sections, spot)),
        "ArrowLeft" => Some(spot_before(sections, spot)),
        "ArrowRight" => Some(spot_after(sections, spot)),
        _ => None,
    }
}

pub fn scroll_for(sections: &[Section], spot: Spot, scroll_top: f64) -> Option<f64> {
    let row = spot.index / PER_ROW;
    let row_top = top_of(sections, spot.section) + HEADING_PX + row as f64 * CELL_PX;
    let is_above = row_top - HEADING_PX < scroll_top;
    if is_above {
        return Some(row_top - HEADING_PX);
    }
    let row_bottom = row_top + CELL_PX;
    let is_below = row_bottom > scroll_top + VIEW_PX;
    is_below.then_some(row_bottom - VIEW_PX)
}
