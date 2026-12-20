/// A kind of cookie the visitor may refuse.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OptionalCategoryId {
    Preferences,
    Analytics,
    Marketing,
}

/// A kind of cookie that cannot be refused.
pub struct Category {
    pub name: &'static str,
    pub line: &'static str,
}

/// A kind of cookie the visitor may refuse, with what it does.
pub struct OptionalCategory {
    pub id: OptionalCategoryId,
    pub name: &'static str,
    pub line: &'static str,
}

pub struct Article {
    pub section: &'static str,
    pub title: &'static str,
    pub meta: &'static str,
    pub paragraphs: &'static [&'static str],
}

pub const SITE_NAME: &str = "Brightloom";

pub const NECESSARY: Category = Category {
    name: "Necessary",
    line: "Keep you signed in, protect the forms and remember this choice. The site does not work without them, so they stay on.",
};

pub const OPTIONAL_CATEGORIES: &[OptionalCategory] = &[
    OptionalCategory {
        id: OptionalCategoryId::Preferences,
        name: "Preferences",
        line: "Remember your language, your text size and the guides you saved",
    },
    OptionalCategory {
        id: OptionalCategoryId::Analytics,
        name: "Analytics",
        line: "Count visits and the pages people leave from, without your name",
    },
    OptionalCategory {
        id: OptionalCategoryId::Marketing,
        name: "Marketing",
        line: "Let partners show you ads based on what you read here",
    },
];

pub const ARTICLE: Article = Article {
    section: "Guides",
    title: "Plan the week on one board",
    meta: "Nov 10, 2026 · 4 min read",
    paragraphs: &[
        "A week that starts on a Monday morning meeting tends to end on a Friday list of what slipped. A board that the whole team can see turns that list into something you watch move, one card at a time.",
        "Start with three lanes and nothing else: what is waiting, what someone holds right now, and what is done. Each card carries one owner and one sentence that says what done means. When a lane holds more cards than the people working it, that is the conversation to have before anything new comes in.",
        "Keep the board where the work happens. A link pinned in the team channel gets opened; a board in a folder gets forgotten by Wednesday.",
        "On Friday, read the done lane out loud. It takes two minutes and it is the only status update most teams need.",
    ],
};
