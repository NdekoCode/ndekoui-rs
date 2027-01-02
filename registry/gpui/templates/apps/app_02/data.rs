use super::model::BlockKind;

#[derive(Clone)]
pub struct FirstBlock {
    pub kind: BlockKind,
    pub text: &'static str,
    pub is_done: bool,
}

pub struct FirstNote {
    pub folder: Option<u32>,
    pub title: &'static str,
    pub edited: &'static str,
    pub tags: &'static [&'static str],
    pub is_pinned: bool,
    pub is_trashed: bool,
    pub blocks: &'static [FirstBlock],
}

const fn block(kind: BlockKind, text: &'static str) -> FirstBlock {
    FirstBlock {
        kind,
        text,
        is_done: false,
    }
}

const fn heading(text: &'static str) -> FirstBlock {
    block(BlockKind::Heading, text)
}

const fn text(text: &'static str) -> FirstBlock {
    block(BlockKind::Text, text)
}

const fn bullet(text: &'static str) -> FirstBlock {
    block(BlockKind::Bullet, text)
}

const fn todo(text: &'static str) -> FirstBlock {
    block(BlockKind::Todo, text)
}

const fn done(text: &'static str) -> FirstBlock {
    FirstBlock {
        kind: BlockKind::Todo,
        text,
        is_done: true,
    }
}

pub static FIRST_FOLDERS: [(u32, &str); 4] = [
    (1, "Greenhouse build"),
    (2, "Recipes"),
    (3, "Reading"),
    (4, "Someday"),
];

pub static FIRST_NOTES: [FirstNote; 9] = [
    FirstNote {
        folder: Some(1),
        title: "Greenhouse, week three",
        edited: "Today, 09:12",
        tags: &["build", "garden"],
        is_pinned: true,
        is_trashed: false,
        blocks: &[
            text(
                "The frame is up and square to within four millimetres. The north wall still needs its brace before the glass goes in.",
            ),
            heading("Before Saturday"),
            done("Order the last six panes"),
            done("Borrow the long level from Maren"),
            todo("Treat the cut ends of the cedar"),
            todo("Dig the drain along the path side"),
            todo("Ask about delivery to the back gate"),
            heading("Measurements to keep"),
            bullet("Bench height: 86 cm, so the watering can fits under it"),
            bullet("Door opening: 78 cm, wide enough for the barrow"),
            bullet("Roof pitch: 32 degrees"),
        ],
    },
    FirstNote {
        folder: Some(2),
        title: "Plum tart that worked",
        edited: "Yesterday",
        tags: &["baking"],
        is_pinned: false,
        is_trashed: false,
        blocks: &[
            text(
                "Third attempt, and the base stayed crisp. The trick was baking it blind for longer.",
            ),
            heading("Shopping"),
            todo("900 g plums, not too ripe"),
            todo("Ground almonds"),
            done("Butter"),
            heading("Method"),
            bullet("Rest the dough for an hour in the cold"),
            bullet("Bake blind for 22 minutes, then almonds, then fruit"),
        ],
    },
    FirstNote {
        folder: Some(1),
        title: "Questions for the glazier",
        edited: "Yesterday",
        tags: &["build"],
        is_pinned: false,
        is_trashed: false,
        blocks: &[
            bullet("Is toughened glass needed below knee height?"),
            bullet("Who carries the panes from the road?"),
            bullet("What happens if one arrives chipped?"),
        ],
    },
    FirstNote {
        folder: Some(3),
        title: "The Salt Path Atlas, chapter 4",
        edited: "Monday",
        tags: &["books", "quotes"],
        is_pinned: false,
        is_trashed: false,
        blocks: &[
            text("The author maps a coast by the names people stopped using for it."),
            heading("Worth keeping"),
            text("A map is a promise that somebody walked there first."),
        ],
    },
    FirstNote {
        folder: None,
        title: "Call with Maren",
        edited: "Monday",
        tags: &["people"],
        is_pinned: false,
        is_trashed: false,
        blocks: &[
            text("Moving in the spring. Wants the old workbench if we do not need it."),
            todo("Measure the workbench"),
            todo("Send the photo of the vice"),
        ],
    },
    FirstNote {
        folder: Some(4),
        title: "Night train ideas",
        edited: "12 November",
        tags: &["travel"],
        is_pinned: false,
        is_trashed: false,
        blocks: &[
            bullet("Two nights, one bag, no flights"),
            bullet("Leave on a Thursday so the weekend is whole"),
        ],
    },
    FirstNote {
        folder: Some(2),
        title: "Bread log",
        edited: "8 November",
        tags: &["baking"],
        is_pinned: false,
        is_trashed: false,
        blocks: &[text(
            "72% water, 11 hours on the counter. Good crumb, crust too dark on the left side of the oven.",
        )],
    },
    FirstNote {
        folder: Some(4),
        title: "Names for the boat",
        edited: "2 November",
        tags: &[],
        is_pinned: false,
        is_trashed: true,
        blocks: &[
            bullet("Second Wind"),
            bullet("Tuesday"),
            bullet("Petrichor"),
        ],
    },
    FirstNote {
        folder: None,
        title: "Parking code",
        edited: "28 October",
        tags: &[],
        is_pinned: false,
        is_trashed: true,
        blocks: &[text("Level 2, blue zone. Expired.")],
    },
];
