#[derive(Clone, Copy, PartialEq)]
pub struct Person {
    pub name: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
pub struct BoardCard {
    pub id: &'static str,
    pub title: &'static str,
    pub label: &'static str,
    pub owner: Person,
}

#[derive(PartialEq)]
pub struct Lane {
    pub id: &'static str,
    pub title: &'static str,
    pub cards: &'static [BoardCard],
}

#[derive(Clone)]
pub struct Board {
    pub title: &'static str,
    pub week: &'static str,
}

#[derive(Clone)]
pub struct Rule {
    pub trigger: &'static str,
    pub waiting: &'static str,
    pub done: &'static str,
}

#[derive(Clone)]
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
        id: "todo",
        title: "To do",
        cards: &[
            BoardCard {
                id: "pricing-copy",
                title: "Pricing page copy",
                label: "Copy",
                owner: LUCIA,
            },
            BoardCard {
                id: "launch-photos",
                title: "Book launch photos",
                label: "Design",
                owner: JONAS,
            },
        ],
    },
    Lane {
        id: "doing",
        title: "In progress",
        cards: &[BoardCard {
            id: "onboarding",
            title: "Onboarding checklist",
            label: "Product",
            owner: DEV,
        }],
    },
    Lane {
        id: "done",
        title: "Done",
        cards: &[BoardCard {
            id: "beta-notes",
            title: "Beta feedback notes",
            label: "Research",
            owner: AMA,
        }],
    },
];

pub const MOVING_CARD: BoardCard = BoardCard {
    id: "launch-email",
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
