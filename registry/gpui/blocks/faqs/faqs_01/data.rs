#[derive(Clone)]
pub struct Question {
    pub id: &'static str,
    pub question: &'static str,
    pub answer: &'static str,
}

pub struct QuestionGroup {
    pub id: &'static str,
    pub title: &'static str,
    pub questions: &'static [Question],
}

#[derive(Clone)]
pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
    pub contact_label: &'static str,
    pub contact_href: &'static str,
}

pub const SECTION: Section = Section {
    title: "Questions teams ask before switching",
    description: "Short answers about moving to Driftdesk. If yours is missing, the support team answers it by email.",
    contact_label: "Write to support",
    contact_href: "mailto:support@driftdesk.example",
};

pub const QUESTION_GROUPS: &[QuestionGroup] = &[
    QuestionGroup {
        id: "faqs-01-getting-started",
        title: "Getting started",
        questions: &[
            Question {
                id: "import",
                question: "Can we bring our old conversations with us?",
                answer: "Yes. Connect your current inbox and Driftdesk imports the last twelve months of conversations, with their tags and their authors.",
            },
            Question {
                id: "setup",
                question: "How long does the setup take?",
                answer: "Forwarding your support address and inviting the team is enough to start. Routing rules and saved replies can come later.",
            },
            Question {
                id: "channels",
                question: "Which channels can we answer from Driftdesk?",
                answer: "Email, the chat widget on your site and contact forms. Each conversation keeps its channel, so replies leave the way the message came in.",
            },
        ],
    },
    QuestionGroup {
        id: "faqs-01-billing",
        title: "Billing",
        questions: &[
            Question {
                id: "seats",
                question: "Do we pay for people who only read?",
                answer: "No. A seat is someone who replies to customers. Teammates who read conversations and leave private notes are free.",
            },
            Question {
                id: "cancel",
                question: "What happens to our data if we cancel?",
                answer: "You can export every conversation as CSV or JSON for thirty days after cancelling. After that the workspace is deleted.",
            },
        ],
    },
    QuestionGroup {
        id: "faqs-01-security",
        title: "Data and security",
        questions: &[
            Question {
                id: "storage",
                question: "Where are conversations stored?",
                answer: "In the region you pick when you create the workspace. Attachments stay in the same region as the messages they belong to.",
            },
            Question {
                id: "access",
                question: "Can we limit who sees which inbox?",
                answer: "Yes. Each inbox has its own members, and an admin can hide an inbox from everyone who is not on it.",
            },
        ],
    },
];
