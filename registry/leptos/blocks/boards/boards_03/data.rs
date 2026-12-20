/// A column of the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnId {
    Todo,
    Doing,
    Review,
    Done,
}

impl ColumnId {
    /// The column's id, as the page writes it.
    pub fn value(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::Doing => "doing",
            Self::Review => "review",
            Self::Done => "done",
        }
    }
}

/// A person of the team.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PersonId {
    Amara,
    Lucas,
    Priya,
}

impl PersonId {
    /// The person's id, as the page writes it.
    pub fn value(self) -> &'static str {
        match self {
            Self::Amara => "amara",
            Self::Lucas => "lucas",
            Self::Priya => "priya",
        }
    }
}

/// A lane of the swimlanes: a person, or `None` for the cards nobody holds
/// yet.
pub type LaneId = Option<PersonId>;

#[derive(Debug, PartialEq)]
pub struct Column {
    pub id: ColumnId,
    pub name: &'static str,
    /// How many cards the column should hold at most, or `None` when it has
    /// no limit.
    pub limit: Option<usize>,
    /// The dot before the name: what the column means, never how full it
    /// is.
    pub dot: &'static str,
}

#[derive(Debug, PartialEq)]
pub struct Person {
    pub id: PersonId,
    pub name: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub id: String,
    pub number: String,
    pub title: String,
    pub column: ColumnId,
    pub assignee: Option<PersonId>,
    /// Counts the drops: a dropped card lands where it was let go, it does
    /// not travel from its column.
    pub drops: u32,
}

pub const BOARD_NAME: &str = "Product board";

const CARD_PREFIX: &str = "TW";

pub const TITLE_MAX_LENGTH: usize = 80;

pub static COLUMNS: [Column; 4] = [
    Column {
        id: ColumnId::Todo,
        name: "Todo",
        limit: None,
        dot: "bg-muted-foreground",
    },
    Column {
        id: ColumnId::Doing,
        name: "In progress",
        limit: Some(3),
        dot: "bg-info",
    },
    Column {
        id: ColumnId::Review,
        name: "In review",
        limit: Some(2),
        dot: "bg-primary",
    },
    Column {
        id: ColumnId::Done,
        name: "Done",
        limit: None,
        dot: "bg-success",
    },
];

pub static PEOPLE: [Person; 3] = [
    Person {
        id: PersonId::Amara,
        name: "Amara Okafor",
    },
    Person {
        id: PersonId::Lucas,
        name: "Lucas Moreau",
    },
    Person {
        id: PersonId::Priya,
        name: "Priya Raman",
    },
];

/// A card of the board, numbered `number`.
pub fn new_card(number: u32, title: &str, column: ColumnId, assignee: Option<PersonId>) -> Card {
    Card {
        id: format!("tw-{number}"),
        number: format!("{CARD_PREFIX}-{number}"),
        title: title.to_string(),
        column,
        assignee,
        drops: 0,
    }
}

/// The cards of the board when the page loads, in the order they show in
/// their column.
pub fn first_cards() -> Vec<Card> {
    vec![
        new_card(
            131,
            "Write the release notes for 2.4",
            ColumnId::Todo,
            Some(PersonId::Priya),
        ),
        new_card(
            129,
            "Fix the focus ring of the date picker",
            ColumnId::Todo,
            Some(PersonId::Lucas),
        ),
        new_card(
            127,
            "Interview two pilot teams about planning",
            ColumnId::Todo,
            Some(PersonId::Amara),
        ),
        new_card(
            124,
            "Export timesheets as CSV",
            ColumnId::Doing,
            Some(PersonId::Lucas),
        ),
        new_card(
            122,
            "Redraw the onboarding checklist for phones",
            ColumnId::Doing,
            Some(PersonId::Amara),
        ),
        new_card(
            121,
            "Paginate the invoices endpoint",
            ColumnId::Doing,
            Some(PersonId::Priya),
        ),
        new_card(
            118,
            "Empty state for a project without tasks",
            ColumnId::Review,
            Some(PersonId::Amara),
        ),
        new_card(
            115,
            "Audit the contrast of the status chips",
            ColumnId::Done,
            Some(PersonId::Priya),
        ),
        new_card(
            112,
            "Plan the reports beta with two customers",
            ColumnId::Done,
            Some(PersonId::Lucas),
        ),
    ]
}
