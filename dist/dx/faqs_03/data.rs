/// The filter that shows the questions of every topic.
pub const ALL_TOPICS: &str = "all";

pub struct Topic {
    /// `all`, or the topic of some questions.
    pub id: &'static str,
    pub label: &'static str,
}

#[derive(PartialEq)]
pub struct Question {
    pub id: &'static str,
    pub topic: &'static str,
    pub question: &'static str,
    pub answer: &'static str,
}

pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
    pub search_label: &'static str,
    pub search_placeholder: &'static str,
}

pub struct Person {
    pub name: &'static str,
    pub first_name: &'static str,
    pub role: &'static str,
    pub href: &'static str,
}

pub const SECTION: Section = Section {
    title: "Questions shop owners ask before switching",
    description: "Search by a word, narrow by topic and copy the link to any answer.",
    search_label: "Search the questions",
    search_placeholder: "Search the questions",
};

pub const TOPICS: &[Topic] = &[
    Topic {
        id: ALL_TOPICS,
        label: "All",
    },
    Topic {
        id: "start",
        label: "Getting started",
    },
    Topic {
        id: "payments",
        label: "Payments",
    },
    Topic {
        id: "hardware",
        label: "Hardware",
    },
    Topic {
        id: "data",
        label: "Your data",
    },
];

pub const PERSON: Person = Person {
    name: "Grace Mbuyi",
    first_name: "Grace",
    role: "Support lead at Tallymark",
    href: "mailto:support@tallymark.example",
};

pub const QUESTIONS: &[Question] = &[
    Question {
        id: "setup",
        topic: "start",
        question: "How long does it take to set up a shop?",
        answer: "Most shops sell the same afternoon. Add your products from a spreadsheet, pick a receipt layout and invite the people who work the till.",
    },
    Question {
        id: "split",
        topic: "start",
        question: "Can a café split one bill between guests?",
        answer: "Yes. Open the table, choose Split and share the items by guest or in equal parts. Each guest pays their own way and gets their own receipt.",
    },
    Question {
        id: "import",
        topic: "start",
        question: "Can I import my products from a spreadsheet?",
        answer: "Yes. Upload a CSV with a name, a price and an optional barcode. Tallymark shows what it understood before anything is added.",
    },
    Question {
        id: "currencies",
        topic: "payments",
        question: "Can I take payments in Congolese francs?",
        answer: "Yes. Prices can be set in francs, dollars or both, and the rate of the day is kept on every receipt. A shop in Kinshasa or Lubumbashi can show both on one screen.",
    },
    Question {
        id: "refunds",
        topic: "payments",
        question: "How do refunds work?",
        answer: "Open the sale, choose Refund and pick the items. The money goes back the way it came in, and the stock is added back if you ask for it.",
    },
    Question {
        id: "fees",
        topic: "payments",
        question: "Does Tallymark charge for card payments?",
        answer: "Tallymark adds no fee of its own. The fees of your card provider apply, and each sale lists them.",
    },
    Question {
        id: "readers",
        topic: "hardware",
        question: "Which card readers work with it?",
        answer: "Any reader that speaks the standard protocol of your provider. The setup screen lists the ones it finds nearby.",
    },
    Question {
        id: "offline",
        topic: "hardware",
        question: "Does the till work without internet?",
        answer: "Yes. Sales are saved on the device and sent when the connection returns. Cash and stored-value sales never wait for a signal.",
    },
    Question {
        id: "printers",
        topic: "hardware",
        question: "Can I print receipts on a thermal printer?",
        answer: "Yes, over Bluetooth or a cable. A receipt can also go to the guest by email or message.",
    },
    Question {
        id: "export",
        topic: "data",
        question: "Can I take my sales history with me?",
        answer: "Yes. Export every sale as a CSV or a spreadsheet at any time, with no waiting period.",
    },
    Question {
        id: "region",
        topic: "data",
        question: "Where is my data kept?",
        answer: "In the region you pick when you create the shop. Backups stay in the same region.",
    },
    Question {
        id: "staff",
        topic: "data",
        question: "Can I limit what my staff see?",
        answer: "Yes. Give each person a role: they can sell, refund up to a limit or manage the stock. Reports stay with the owner.",
    },
];
