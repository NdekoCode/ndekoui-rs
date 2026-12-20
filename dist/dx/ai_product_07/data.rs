pub struct Section {
    pub label: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
}

pub const SECTION: Section = Section {
    label: "New project",
    title: "Start from a direction",
    lead: "Pick the one that feels closest. It becomes a brief you can edit before anything is generated.",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectionId {
    Paper,
    Signal,
    Harbour,
    Kasai,
}

impl DirectionId {
    pub fn key(self) -> &'static str {
        match self {
            Self::Paper => "paper",
            Self::Signal => "signal",
            Self::Harbour => "harbour",
            Self::Kasai => "kasai",
        }
    }

    /// The control the demonstration presses to pick this direction.
    pub fn press(self) -> &'static str {
        match self {
            Self::Paper => "tile-paper",
            Self::Signal => "tile-signal",
            Self::Harbour => "tile-harbour",
            Self::Kasai => "tile-kasai",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKind {
    Circle,
    Square,
    Triangle,
    Arch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontKind {
    Serif,
    Sans,
    Mono,
    Rounded,
}

impl FontKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Serif => "Serif",
            Self::Sans => "Sans",
            Self::Mono => "Mono",
            Self::Rounded => "Rounded",
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::Serif => "font-serif",
            Self::Sans => "font-sans",
            Self::Mono => "font-mono",
            Self::Rounded => "font-[ui-rounded,system-ui,sans-serif]",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Swatch {
    pub name: &'static str,
    pub color: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Direction {
    pub id: DirectionId,
    pub name: &'static str,
    pub line: &'static str,
    /// Background, ink, accent, soft accent. They are the content of the
    /// sample, so they do not follow the theme.
    pub swatches: [Swatch; 4],
    pub display: FontKind,
    pub text: FontKind,
    pub shapes: [ShapeKind; 2],
    pub keywords: [&'static str; 3],
}

pub static DIRECTIONS: [Direction; 4] = [
    Direction {
        id: DirectionId::Paper,
        name: "Quiet paper",
        line: "Warm paper, dark ink and one clay accent",
        swatches: [
            Swatch {
                name: "Paper",
                color: "hsl(42 38% 93%)",
            },
            Swatch {
                name: "Ink",
                color: "hsl(25 20% 16%)",
            },
            Swatch {
                name: "Clay",
                color: "hsl(14 52% 52%)",
            },
            Swatch {
                name: "Sand",
                color: "hsl(38 45% 72%)",
            },
        ],
        display: FontKind::Serif,
        text: FontKind::Sans,
        shapes: [ShapeKind::Circle, ShapeKind::Square],
        keywords: ["calm", "editorial", "warm"],
    },
    Direction {
        id: DirectionId::Signal,
        name: "Signal",
        line: "Night blue, chalk text and two loud accents",
        swatches: [
            Swatch {
                name: "Night",
                color: "hsl(230 25% 10%)",
            },
            Swatch {
                name: "Chalk",
                color: "hsl(60 15% 92%)",
            },
            Swatch {
                name: "Volt",
                color: "hsl(72 90% 55%)",
            },
            Swatch {
                name: "Coral",
                color: "hsl(8 85% 62%)",
            },
        ],
        display: FontKind::Mono,
        text: FontKind::Sans,
        shapes: [ShapeKind::Triangle, ShapeKind::Square],
        keywords: ["sharp", "technical", "fast"],
    },
    Direction {
        id: DirectionId::Harbour,
        name: "Harbour",
        line: "Deep water, pale foam and a bright tide",
        swatches: [
            Swatch {
                name: "Deep",
                color: "hsl(215 55% 22%)",
            },
            Swatch {
                name: "Foam",
                color: "hsl(200 30% 94%)",
            },
            Swatch {
                name: "Tide",
                color: "hsl(195 60% 48%)",
            },
            Swatch {
                name: "Shell",
                color: "hsl(30 70% 80%)",
            },
        ],
        display: FontKind::Rounded,
        text: FontKind::Sans,
        shapes: [ShapeKind::Arch, ShapeKind::Circle],
        keywords: ["open", "friendly", "steady"],
    },
    Direction {
        id: DirectionId::Kasai,
        name: "Kasai cloth",
        line: "Raffia, soot and the reds of woven cloth",
        swatches: [
            Swatch {
                name: "Raffia",
                color: "hsl(38 55% 82%)",
            },
            Swatch {
                name: "Soot",
                color: "hsl(20 18% 14%)",
            },
            Swatch {
                name: "Rust",
                color: "hsl(12 65% 42%)",
            },
            Swatch {
                name: "Ochre",
                color: "hsl(40 80% 50%)",
            },
        ],
        display: FontKind::Sans,
        text: FontKind::Serif,
        shapes: [ShapeKind::Triangle, ShapeKind::Arch],
        keywords: ["woven", "bold", "rooted"],
    },
];

pub const RESULT_COUNT: usize = 6;

pub const DEMO_PICK: DirectionId = DirectionId::Kasai;

pub struct DemoKeyword {
    pub index: usize,
    pub text: &'static str,
}

pub const DEMO_KEYWORD: DemoKeyword = DemoKeyword {
    index: 1,
    text: "patterned",
};

/// The direction with `id`, or the first one when none has it.
pub fn direction_of(id: DirectionId) -> &'static Direction {
    let found = DIRECTIONS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&DIRECTIONS[0])
}
