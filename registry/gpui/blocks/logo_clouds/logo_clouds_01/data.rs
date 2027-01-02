#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShapeId {
    Orbit,
    Peaks,
    Stack,
    Petals,
    Arch,
    Hexagon,
    Split,
    Tiles,
}

#[derive(Clone)]
pub struct PlaceholderMark {
    pub name: &'static str,
    pub shape: ShapeId,
}

#[derive(Clone)]
pub struct Section {
    pub title: &'static str,
    pub note: &'static str,
}

pub const SECTION: Section = Section {
    title: "Teams that plan their week on Loomboard",
    note: "Example marks with fictional names, to replace with logos you have permission to show",
};

pub const MARKS: &[PlaceholderMark] = &[
    PlaceholderMark {
        name: "Basalt & Pine",
        shape: ShapeId::Peaks,
    },
    PlaceholderMark {
        name: "Cinderwell",
        shape: ShapeId::Orbit,
    },
    PlaceholderMark {
        name: "Oxbow Studio",
        shape: ShapeId::Arch,
    },
    PlaceholderMark {
        name: "Marrow Lane",
        shape: ShapeId::Stack,
    },
    PlaceholderMark {
        name: "Quietfield",
        shape: ShapeId::Petals,
    },
    PlaceholderMark {
        name: "Tern Assembly",
        shape: ShapeId::Hexagon,
    },
    PlaceholderMark {
        name: "Halcyon Row",
        shape: ShapeId::Split,
    },
    PlaceholderMark {
        name: "Lindqvist Ade",
        shape: ShapeId::Tiles,
    },
];
