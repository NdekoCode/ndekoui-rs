#[derive(Clone)]
pub struct Question {
    pub id: &'static str,
    pub question: &'static str,
    pub answer: &'static str,
}

#[derive(Clone)]
pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
}

pub const SECTION: Section = Section {
    title: "Questions about Fernpost",
    description: "What writers ask most before sending their first issue",
};

pub const QUESTIONS: &[Question] = &[
    Question {
        id: "import",
        question: "Can I bring my subscribers from another service?",
        answer: "Yes. Upload a CSV or connect your old account. Subscribers keep their sign-up date, and anyone who unsubscribed before stays unsubscribed.",
    },
    Question {
        id: "domain",
        question: "Do issues go out from my own domain?",
        answer: "On both plans. Add two DNS records and Fernpost checks them for you. Until then, issues are sent from a shared Fernpost address.",
    },
    Question {
        id: "paid",
        question: "Can readers pay for some issues?",
        answer: "On Studio. Mark an issue as paid and free subscribers receive a preview with a link to subscribe.",
    },
    Question {
        id: "archive",
        question: "Is there a public archive?",
        answer: "Every newsletter gets a web archive you can turn off. Paid issues stay behind the subscription there too.",
    },
    Question {
        id: "leave",
        question: "What happens if I leave?",
        answer: "Export your subscribers and every issue as HTML at any time. Nothing is deleted until you close the account yourself.",
    },
];

#[derive(Clone)]
pub struct ContactPerson {
    pub name: &'static str,
}

pub struct Contact {
    pub person: ContactPerson,
    pub lead: &'static str,
    pub link_label: &'static str,
    pub href: &'static str,
    pub tail: &'static str,
}

pub const CONTACT: Contact = Contact {
    person: ContactPerson {
        name: "Lucia Ferro",
    },
    lead: "Still wondering about something?",
    link_label: "Write to hello@fernpost.example",
    href: "mailto:hello@fernpost.example",
    tail: "and a person from the team answers.",
};
