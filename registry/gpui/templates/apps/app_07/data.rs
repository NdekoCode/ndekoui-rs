use super::model::{Item, Kind};

pub const STORAGE_KB: u32 = 15_000_000;

pub const HOME: u32 = 0;

#[derive(Clone)]
pub struct Arrival {
    pub name: &'static str,
    pub kind: Kind,
    pub size: u32,
}

pub static ARRIVALS: [Arrival; 3] = [
    Arrival {
        name: "Orchard at dusk.jpg",
        kind: Kind::Image,
        size: 8_400,
    },
    Arrival {
        name: "Interview with Hanne.m4a",
        kind: Kind::Audio,
        size: 21_600,
    },
    Arrival {
        name: "Budget draft.xlsx",
        kind: Kind::Sheet,
        size: 640,
    },
];

fn folder(id: u32, parent: u32, name: &str, changed: &'static str) -> Item {
    Item {
        id,
        parent,
        name: name.to_string(),
        kind: Kind::Folder,
        size: 0,
        changed,
        excerpt: "",
        is_starred: false,
    }
}

fn file(id: u32, parent: u32, name: &str, kind: Kind, size: u32, changed: &'static str) -> Item {
    Item {
        kind,
        size,
        ..folder(id, parent, name, changed)
    }
}

fn starred(item: Item) -> Item {
    Item {
        is_starred: true,
        ..item
    }
}

fn written(item: Item, excerpt: &'static str) -> Item {
    Item { excerpt, ..item }
}

pub fn first_items() -> Vec<Item> {
    vec![
        folder(1, HOME, "Orchard film", "Today"),
        folder(2, HOME, "Workshops", "Yesterday"),
        folder(3, HOME, "Invoices", "12 Nov"),
        folder(4, 1, "Stills", "Today"),
        folder(5, 1, "Sound", "Yesterday"),
        folder(6, 2, "Handouts", "9 Nov"),
        starred(written(
            file(10, HOME, "Reading list.txt", Kind::Document, 12, "Today"),
            "Books to borrow before winter. Start with the two on pruning, then the field guide to old apple varieties.",
        )),
        file(
            11,
            HOME,
            "Barn from the north.jpg",
            Kind::Image,
            6_200,
            "Yesterday",
        ),
        file(12, HOME, "Seed orders.xlsx", Kind::Sheet, 420, "14 Nov"),
        file(
            13,
            HOME,
            "Welcome message.m4a",
            Kind::Audio,
            3_100,
            "10 Nov",
        ),
        starred(written(
            file(20, 1, "Shooting plan.pdf", Kind::Document, 1_900, "Today"),
            "Day one starts in the lower orchard at first light. Hanne speaks first, then we walk up to the press house.",
        )),
        file(21, 1, "Rough cut.mp4", Kind::Video, 2_840_000, "Today"),
        file(22, 1, "Opening shot.mp4", Kind::Video, 960_000, "Yesterday"),
        starred(file(
            30,
            4,
            "Ladder and light.jpg",
            Kind::Image,
            9_800,
            "Today",
        )),
        file(31, 4, "Press house.jpg", Kind::Image, 7_300, "Today"),
        file(32, 4, "First apples.jpg", Kind::Image, 8_900, "Yesterday"),
        file(33, 4, "Hands at work.jpg", Kind::Image, 7_700, "Yesterday"),
        file(
            34,
            4,
            "Fog on the lower field.jpg",
            Kind::Image,
            6_900,
            "13 Nov",
        ),
        file(
            40,
            5,
            "Wind in the leaves.wav",
            Kind::Audio,
            184_000,
            "Yesterday",
        ),
        file(41, 5, "The old press.wav", Kind::Audio, 232_000, "11 Nov"),
        written(
            file(
                50,
                2,
                "Grafting day outline.docx",
                Kind::Document,
                88,
                "Yesterday",
            ),
            "Ten people at most. Bring gloves and a sharp knife. We finish with soup in the barn.",
        ),
        file(51, 2, "Sign ups.xlsx", Kind::Sheet, 96, "9 Nov"),
        written(
            file(
                60,
                6,
                "Pruning in five steps.pdf",
                Kind::Document,
                2_400,
                "9 Nov",
            ),
            "Look at the whole tree first. Take out what is dead, then what crosses, and stop earlier than you think.",
        ),
        written(
            file(70, 3, "Invoice 0214.pdf", Kind::Document, 140, "12 Nov"),
            "Two workshops in October, paid by transfer. An illustrative invoice.",
        ),
        written(
            file(71, 3, "Invoice 0215.pdf", Kind::Document, 138, "12 Nov"),
            "Forty saplings delivered to the school garden. An illustrative invoice.",
        ),
    ]
}
