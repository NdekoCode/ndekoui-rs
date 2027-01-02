#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShapeId {
    Leaf,
    Wave,
    Bolt,
    Ring,
    Quarter,
    Diamond,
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
    title: "Studios that send their invoices with Tallyfold",
    note: "Example marks with fictional names",
};

pub const MARKS: &[PlaceholderMark] = &[
    PlaceholderMark {
        name: "Fenwick Hall",
        shape: ShapeId::Leaf,
    },
    PlaceholderMark {
        name: "Saltmarsh & Co",
        shape: ShapeId::Wave,
    },
    PlaceholderMark {
        name: "Ninefold Press",
        shape: ShapeId::Bolt,
    },
    PlaceholderMark {
        name: "Arden Vale",
        shape: ShapeId::Ring,
    },
    PlaceholderMark {
        name: "Kiln Works",
        shape: ShapeId::Quarter,
    },
    PlaceholderMark {
        name: "Pellucid",
        shape: ShapeId::Diamond,
    },
];
