pub struct Person {
    pub name: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplyStatus {
    Thinking,
    Streaming,
    Done,
    Stopped,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UserTurn {
    pub id: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AssistantTurn {
    pub id: String,
    pub text: String,
    pub status: ReplyStatus,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatTurn {
    User(UserTurn),
    Assistant(AssistantTurn),
}

impl ChatTurn {
    pub fn id(&self) -> &str {
        match self {
            Self::User(turn) => &turn.id,
            Self::Assistant(turn) => &turn.id,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feedback {
    Helpful,
    NotHelpful,
}

pub const READER: Person = Person {
    name: "Amara Diallo",
};

pub struct Page {
    pub title: &'static str,
    pub space: &'static str,
}

pub const PAGE: Page = Page {
    title: "Onboarding guide",
    space: "People team",
};

pub fn seed_turns() -> Vec<ChatTurn> {
    vec![
        ChatTurn::User(UserTurn {
            id: "turn-1".to_string(),
            text: "The intro of the onboarding guide runs long. Can you tighten it without losing the part about buddies?".to_string(),
        }),
        ChatTurn::Assistant(AssistantTurn {
            id: "turn-2".to_string(),
            status: ReplyStatus::Done,
            text: "Here is a tighter intro, down from 182 words to 74:\n\nWelcome to Fernhill. Your first two weeks are about meeting people, not shipping. Each new teammate gets a buddy who has been here at least a year. They book your first coffee and answer the questions you would rather not ask in a channel.\n\nI moved the paragraph on laptops and accounts to the Setup section, where people already look for it.".to_string(),
        }),
    ]
}

pub const REPLIES: [&str; 3] = [
    "A title that says what the page is for: \"Your first two weeks at Fernhill\". It matches how the other guides in People team are named, and it reads well in search.\n\nI can also write a one-line summary under it, so the link preview in chat says something useful.",
    "Done. The buddy paragraph is now second, since it is what most new people ask about, and the history of the office is a single sentence that links to the About page.\n\nThe intro fits on one phone screen now. The rest of the guide is unchanged.",
    "Three sections repeat the same advice about the calendar: Day one, Meetings and Tools. I would keep it in Meetings and link to it from the other two.\n\nWant me to make that change and leave a comment for Jonas, who owns the Tools section?",
];

pub const THINKING_MS: u64 = 700;

pub const WORD_DELAY_MS: u32 = 45;
