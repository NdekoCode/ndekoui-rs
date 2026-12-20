/// A part of a section: a paragraph, or a list of terms with what each means.
pub enum ContentBlock {
    Paragraph(&'static str),
    List(&'static [ListItem]),
}

pub struct ListItem {
    pub term: &'static str,
    pub text: &'static str,
}

pub struct LegalSection {
    pub id: &'static str,
    pub title: &'static str,
    pub blocks: &'static [ContentBlock],
}

pub struct LegalDocument {
    pub id: &'static str,
    pub title: &'static str,
    pub effective: &'static str,
    pub summary: &'static [&'static str],
    pub sections: &'static [LegalSection],
}

pub struct Page {
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub notice: &'static str,
    pub contact: &'static str,
}

pub const PAGE: Page = Page {
    eyebrow: "Legal",
    title: "Policies for Brightloom",
    description: "The terms that apply when you use Brightloom, and how we handle the data you put in it.",
    notice: "Example text for a fictional company. It is not legal advice.",
    contact: "privacy@brightloom.example",
};

pub const DOCUMENTS: &[LegalDocument] = &[
    LegalDocument {
        id: "terms",
        title: "Terms of service",
        effective: "March 1, 2026",
        summary: &[
            "You own what you put in Brightloom. We use it only to run the service for you.",
            "Paid plans renew until you cancel, and cancelling stops the next charge.",
            "We can suspend an account that breaks these terms, and we tell you why.",
        ],
        sections: &[
            LegalSection {
                id: "account",
                title: "Your account",
                blocks: &[
                    ContentBlock::Paragraph(
                        "You need an account to use Brightloom. Keep your sign-in details to yourself and tell us at once if you think someone else has used them.",
                    ),
                    ContentBlock::Paragraph(
                        "You are responsible for what happens in your workspace, including the actions of the people you invite to it.",
                    ),
                ],
            },
            LegalSection {
                id: "content",
                title: "Your content",
                blocks: &[
                    ContentBlock::Paragraph(
                        "Boards, files and comments you add stay yours. You allow us to store, copy and display them only as far as running Brightloom for you and the people you share them with requires.",
                    ),
                    ContentBlock::Paragraph(
                        "Content you delete leaves our live systems within 30 days and our backups within 90.",
                    ),
                ],
            },
            LegalSection {
                id: "payment",
                title: "Plans and payment",
                blocks: &[
                    ContentBlock::Paragraph(
                        "Paid plans are billed in advance, monthly or yearly. The price, with the taxes we have to collect, is shown before you pay.",
                    ),
                    ContentBlock::Paragraph(
                        "If a payment fails, we try again for 14 days before moving the workspace to the free plan. Nothing is deleted when that happens.",
                    ),
                ],
            },
            LegalSection {
                id: "use",
                title: "Acceptable use",
                blocks: &[ContentBlock::Paragraph(
                    "Do not use Brightloom to break the law, to send unsolicited messages in bulk, to probe or overload our systems, or to store material you have no right to share. We may remove content that breaks this section.",
                )],
            },
            LegalSection {
                id: "ending",
                title: "Ending the agreement",
                blocks: &[ContentBlock::Paragraph(
                    "You can close your workspace at any time from its settings. We may suspend or close an account that seriously or repeatedly breaks these terms. We will tell you why and, where we can, give you time to export your data first.",
                )],
            },
            LegalSection {
                id: "changes",
                title: "Changes to these terms",
                blocks: &[ContentBlock::Paragraph(
                    "When a change affects you, we email workspace owners at least 30 days before it takes effect. The date at the top of this page always shows the version in force.",
                )],
            },
        ],
    },
    LegalDocument {
        id: "privacy",
        title: "Privacy policy",
        effective: "February 12, 2026",
        summary: &[
            "We collect what you give us and what the service needs to run. Nothing is sold.",
            "A workspace’s content stays in the region its owner picked.",
            "You can export or delete your data whenever you want.",
        ],
        sections: &[
            LegalSection {
                id: "collect",
                title: "What we collect",
                blocks: &[ContentBlock::List(&[
                    ListItem {
                        term: "Account details",
                        text: "your name, your email address and your password, stored as a salted hash.",
                    },
                    ListItem {
                        term: "Workspace content",
                        text: "the boards, cards, files and comments you create.",
                    },
                    ListItem {
                        term: "Usage data",
                        text: "pages visited, features used, device type and an approximate location from your IP address.",
                    },
                    ListItem {
                        term: "Billing details",
                        text: "handled by our payment processor. We keep the last four digits and the expiry date only.",
                    },
                ])],
            },
            LegalSection {
                id: "purpose",
                title: "How we use it",
                blocks: &[
                    ContentBlock::Paragraph(
                        "To run and secure Brightloom, to answer support requests, to send the emails you asked for and the ones the service needs, such as receipts and security alerts, and to learn which features are used so we can improve them.",
                    ),
                    ContentBlock::Paragraph(
                        "We do not sell personal data and we do not use workspace content to train models.",
                    ),
                ],
            },
            LegalSection {
                id: "sharing",
                title: "Who we share it with",
                blocks: &[ContentBlock::Paragraph(
                    "A short list of processors that host, email and bill on our behalf, each bound by a data processing agreement. The current list, with what each one does and where, is available on request.",
                )],
            },
            LegalSection {
                id: "storage",
                title: "Where it is stored",
                blocks: &[ContentBlock::Paragraph(
                    "Owners choose the European Union or the United States when they create a workspace, and its content stays in that region. Support staff can reach it from elsewhere only with your permission, for the length of one support request.",
                )],
            },
            LegalSection {
                id: "retention",
                title: "How long we keep it",
                blocks: &[ContentBlock::Paragraph(
                    "As long as your account is open. After you close it, content is deleted within 30 days and backups within 90. Invoices are kept for as long as tax law requires.",
                )],
            },
            LegalSection {
                id: "rights",
                title: "Your rights",
                blocks: &[ContentBlock::Paragraph(
                    "You can see, correct, export or delete your personal data from your account settings, or by writing to the address below. We answer within 30 days. You can also complain to your local data protection authority.",
                )],
            },
        ],
    },
    LegalDocument {
        id: "cookies",
        title: "Cookie policy",
        effective: "February 12, 2026",
        summary: &[
            "The app sets only the cookies it needs to keep you signed in.",
            "The marketing site asks before it measures anything.",
        ],
        sections: &[
            LegalSection {
                id: "needed",
                title: "Cookies we always set",
                blocks: &[ContentBlock::Paragraph(
                    "A session cookie keeps you signed in, and a security cookie protects forms from forged requests. Both expire when you sign out or after 30 days, and turning them off breaks sign-in.",
                )],
            },
            LegalSection {
                id: "optional",
                title: "Cookies you can refuse",
                blocks: &[ContentBlock::Paragraph(
                    "On the marketing site only, an audience measurement cookie counts visits without identifying you. It is set after you accept it in the banner, and you can change that choice from the link at the bottom of every page.",
                )],
            },
            LegalSection {
                id: "removing",
                title: "Removing cookies",
                blocks: &[ContentBlock::Paragraph(
                    "Your browser can list and delete cookies at any time. Deleting the session cookie signs you out.",
                )],
            },
        ],
    },
];
