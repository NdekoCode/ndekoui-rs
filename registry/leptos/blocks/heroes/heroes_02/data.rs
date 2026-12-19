#[derive(Clone, Copy)]
pub struct Person {
    pub name: &'static str,
}

#[derive(Clone, Copy)]
pub struct BoardCard {
    pub title: &'static str,
    pub label: &'static str,
    pub owner: Person,
}

pub struct Lane {
    pub title: &'static str,
    pub cards: &'static [BoardCard],
}

pub struct Board {
    pub title: &'static str,
    pub week: &'static str,
}

pub struct Rule {
    pub trigger: &'static str,
    pub waiting: &'static str,
    pub done: &'static str,
}

pub struct Hero {
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub primary_action: &'static str,
    pub secondary_action: &'static str,
}

const AMA: Person = Person { name: "Ama Mensah" };
const JONAS: Person = Person { name: "Jonas Berg" };
const LUCIA: Person = Person {
    name: "Lucia Ferro",
};
const DEV: Person = Person { name: "Dev Raman" };

pub const PEOPLE: &[Person] = &[AMA, JONAS, LUCIA, DEV];

pub const LANES: &[Lane] = &[
    Lane {
        title: "To do",
        cards: &[
            BoardCard {
                title: "Pricing page copy",
                label: "Copy",
                owner: LUCIA,
            },
            BoardCard {
                title: "Book launch photos",
                label: "Design",
                owner: JONAS,
            },
        ],
    },
    Lane {
        title: "In progress",
        cards: &[BoardCard {
            title: "Onboarding checklist",
            label: "Product",
            owner: DEV,
        }],
    },
    Lane {
        title: "Done",
        cards: &[BoardCard {
            title: "Beta feedback notes",
            label: "Research",
            owner: AMA,
        }],
    },
];

pub const MOVING_CARD: BoardCard = BoardCard {
    title: "Write the launch email",
    label: "Copy",
    owner: AMA,
};

pub const BOARD: Board = Board {
    title: "Launch plan",
    week: "Week 46",
};

pub const RULE: Rule = Rule {
    trigger: "When a card reaches Done",
    waiting: "Waiting for the next card",
    done: "Posted in #launch",
};

pub const HERO: Hero = Hero {
    eyebrow: "Boards, timelines and reports",
    title: "Plan the week on one board, with every card, date and owner",
    description: "Lanes, timelines and reports read the same cards, so Monday planning fits in one meeting instead of three threads.",
    primary_action: "Start planning",
    secondary_action: "Browse templates",
};
