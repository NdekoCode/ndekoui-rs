pub enum ArticleBlock {
    Paragraph {
        text: &'static str,
    },
    Steps {
        items: &'static [&'static str],
    },
    Note {
        text: &'static str,
        link_label: &'static str,
        href: &'static str,
    },
}

pub struct ArticleSection {
    pub title: &'static str,
    pub blocks: &'static [ArticleBlock],
}

#[derive(Clone)]
pub struct RelatedArticle {
    pub title: &'static str,
    pub href: &'static str,
}

#[derive(Clone)]
pub struct Site {
    pub name: &'static str,
    pub home_href: &'static str,
    pub help_href: &'static str,
    pub topic_href: &'static str,
}

#[derive(Clone)]
pub struct Article {
    pub title: &'static str,
    pub topic: &'static str,
    pub updated: &'static str,
    pub minutes: u32,
    pub lead: &'static str,
}

#[derive(Clone)]
pub struct Contact {
    pub person: &'static str,
    pub role: &'static str,
    pub lead: &'static str,
    pub chat_href: &'static str,
    pub email_href: &'static str,
}

pub const SITE: Site = Site {
    name: "Pennywort",
    home_href: "#",
    help_href: "#help",
    topic_href: "#running-payroll",
};

pub const ARTICLE: Article = Article {
    title: "Correct a payslip after it was sent",
    topic: "Running payroll",
    updated: "Updated 3 Nov 2026",
    minutes: 4,
    lead: "A payslip that has gone out cannot be edited, but you can correct it on the next run or with a short correction run of its own. Both keep the history your accountant needs.",
};

pub const SECTIONS: &[ArticleSection] = &[
    ArticleSection {
        title: "Before you start",
        blocks: &[
            ArticleBlock::Paragraph {
                text: "Check whether payday has passed. If the money has not left your bank yet, it is quicker to undo the run and run it again with the right figures.",
            },
            ArticleBlock::Note {
                text: "Payday has not passed yet?",
                link_label: "Undo a payroll run before payday",
                href: "#undo-run",
            },
        ],
    },
    ArticleSection {
        title: "Correct it on the next run",
        blocks: &[ArticleBlock::Steps {
            items: &[
                "Open Payroll and choose the next run.",
                "Select the employee, then choose Add a correction.",
                "Enter the amount that was missing, or the amount paid too much as a negative figure.",
                "Add a note. It is printed on the payslip, so write it for the employee.",
                "Approve the run as usual.",
            ],
        }],
    },
    ArticleSection {
        title: "Pay the difference now",
        blocks: &[ArticleBlock::Paragraph {
            text: "When someone cannot wait for the next payday, start a correction run from the payslip itself. It pays only the difference, files it with the tax office and sends a short payslip that points to the original.",
        }],
    },
    ArticleSection {
        title: "What the employee sees",
        blocks: &[ArticleBlock::Paragraph {
            text: "The original payslip stays as it was. The correction appears on the next payslip, or as a payslip of its own, with your note beside the amount.",
        }],
    },
];

pub const RELATED: &[RelatedArticle] = &[
    RelatedArticle {
        title: "Undo a payroll run before payday",
        href: "#undo-run",
    },
    RelatedArticle {
        title: "Recover an overpayment",
        href: "#overpayment",
    },
    RelatedArticle {
        title: "Pay a bonus outside the usual run",
        href: "#pay-bonus",
    },
    RelatedArticle {
        title: "Preview payslips before you approve a run",
        href: "#preview-payslips",
    },
];

pub const CONTACT: Contact = Contact {
    person: "Dana Whitfield",
    role: "Support lead",
    lead: "Dana and the support team answer within one working day.",
    chat_href: "#chat",
    email_href: "mailto:help@pennywort.example",
};
