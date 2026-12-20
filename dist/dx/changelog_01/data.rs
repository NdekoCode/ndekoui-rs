#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeTag {
    New,
    Improved,
    Fixed,
}

pub struct TagStyle {
    pub label: &'static str,
    pub color: &'static str,
}

/// The chip a kind of change shows.
pub fn tag_style_of(tag: ChangeTag) -> TagStyle {
    match tag {
        ChangeTag::New => TagStyle {
            label: "New",
            color: "var(--primary)",
        },
        ChangeTag::Improved => TagStyle {
            label: "Improved",
            color: "var(--info)",
        },
        ChangeTag::Fixed => TagStyle {
            label: "Fixed",
            color: "var(--success)",
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Release {
    pub version: &'static str,
    pub date: &'static str,
    pub title: &'static str,
    pub tags: &'static [ChangeTag],
    pub summary: &'static str,
    pub changes: &'static [&'static str],
}

pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
}

pub const SECTION: Section = Section {
    title: "Changelog",
    description: "What changed in Loomboard, newest first",
};

pub const PAGE_SIZE: usize = 3;

pub const RELEASES: [Release; 8] = [
    Release {
        version: "4.12",
        date: "2026-10-28",
        title: "Dependencies on the timeline",
        tags: &[ChangeTag::New, ChangeTag::Improved],
        summary: "Link two cards and the second one moves when the first one slips. The timeline draws the link and warns you before a date collides.",
        changes: &[
            "Drag from the edge of a bar to another bar to link them",
            "Moving a card shifts every card that depends on it",
            "The board shows a small mark on cards that wait for another",
        ],
    },
    Release {
        version: "4.11",
        date: "2026-10-14",
        title: "Quieter notifications",
        tags: &[ChangeTag::Improved],
        summary: "Notifications about the same card are grouped, and nothing arrives outside the working hours you set in your profile.",
        changes: &[
            "One notification per card instead of one per change",
            "Working hours per person, with a catch-up summary in the morning",
        ],
    },
    Release {
        version: "4.10.2",
        date: "2026-10-03",
        title: "Fixes for shared boards",
        tags: &[ChangeTag::Fixed],
        summary: "Guests invited to a single board could see the names of other boards in the search. They now only see the board they were invited to.",
        changes: &[
            "Search results respect board access for guests",
            "Archived lanes no longer reappear after a page refresh",
        ],
    },
    Release {
        version: "4.10",
        date: "2026-09-22",
        title: "Rules that post to a channel",
        tags: &[ChangeTag::New],
        summary: "An automation can now post a message in a team channel when a card reaches a lane, with the card title and its owner.",
        changes: &[
            "New action: post in a channel",
            "Pick which card fields appear in the message",
        ],
    },
    Release {
        version: "4.9",
        date: "2026-09-08",
        title: "Weekly report by person",
        tags: &[ChangeTag::New, ChangeTag::Improved],
        summary: "The weekly report splits the hours by person as well as by board, and exports to CSV with the same columns.",
        changes: &[
            "A person filter on every report",
            "CSV export keeps the grouping you see on screen",
        ],
    },
    Release {
        version: "4.8.1",
        date: "2026-08-25",
        title: "Keyboard fixes",
        tags: &[ChangeTag::Fixed],
        summary: "Moving a card with the keyboard skipped empty lanes. Arrow keys now stop on every lane, empty or not.",
        changes: &[
            "Arrow keys stop on empty lanes",
            "Escape closes the card panel",
        ],
    },
    Release {
        version: "4.8",
        date: "2026-08-11",
        title: "Templates for recurring work",
        tags: &[ChangeTag::New],
        summary: "Save a board as a template and start the next sprint, launch or onboarding from it with the lanes and rules already in place.",
        changes: &[
            "Save any board as a template",
            "Templates keep lanes, labels and automations",
        ],
    },
    Release {
        version: "4.7",
        date: "2026-07-28",
        title: "Faster boards with many cards",
        tags: &[ChangeTag::Improved],
        summary: "Boards with several hundred cards open and scroll without the delay some teams reported on large launches.",
        changes: &[
            "Lanes load the cards you can see first",
            "Dragging stays smooth on long lanes",
        ],
    },
];
