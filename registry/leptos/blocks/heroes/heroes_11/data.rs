#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MarkId {
    Plan,
    Agent,
    #[allow(dead_code, reason = "listed by React's type, never built here")]
    Review,
}

pub struct WordToken {
    #[allow(dead_code, reason = "React reads it, this flavour does not")]
    pub id: &'static str,
    pub text: &'static str,
}

pub struct MarkToken {
    #[allow(dead_code, reason = "React reads it, this flavour does not")]
    pub id: &'static str,
    pub mark: MarkId,
}

pub enum Token {
    Word(WordToken),
    Mark(MarkToken),
}

impl Token {
    #[allow(dead_code, reason = "React reads it, this flavour does not")]
    pub fn id(&self) -> &'static str {
        match self {
            Token::Word(word) => word.id,
            Token::Mark(mark) => mark.id,
        }
    }

    pub fn as_word(&self) -> Option<&WordToken> {
        match self {
            Token::Word(word) => Some(word),
            _ => None,
        }
    }

    pub fn as_mark(&self) -> Option<&MarkToken> {
        match self {
            Token::Mark(mark) => Some(mark),
            _ => None,
        }
    }
}

pub struct Hero {
    pub description: &'static str,
    pub primary_action: &'static str,
    pub secondary_action: &'static str,
}

pub const HERO: Hero = Hero {
    description: "Describe the outcome you want. Agents break it into steps, do the work in the open, and stop for your approval before anything leaves your workspace.",
    primary_action: "Start a project",
    secondary_action: "Watch a run",
};

pub const TOKENS: &[Token] = &[
    Token::Word(WordToken {
        id: "plan",
        text: "Plan",
    }),
    Token::Word(WordToken {
        id: "the",
        text: "the",
    }),
    Token::Word(WordToken {
        id: "work",
        text: "work",
    }),
    Token::Mark(MarkToken {
        id: "plan-mark",
        mark: MarkId::Plan,
    }),
    Token::Word(WordToken {
        id: "hand",
        text: "hand",
    }),
    Token::Word(WordToken {
        id: "it",
        text: "it",
    }),
    Token::Word(WordToken {
        id: "to",
        text: "to",
    }),
    Token::Word(WordToken {
        id: "an",
        text: "an",
    }),
    Token::Word(WordToken {
        id: "agent",
        text: "agent",
    }),
    Token::Mark(MarkToken {
        id: "agent-mark",
        mark: MarkId::Agent,
    }),
    Token::Word(WordToken {
        id: "review",
        text: "review",
    }),
    Token::Word(WordToken {
        id: "what",
        text: "what",
    }),
    Token::Word(WordToken {
        id: "ships",
        text: "ships",
    }),
];
