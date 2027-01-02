#[derive(Clone)]
pub struct Section {
    pub label: &'static str,
}

pub const SECTION: Section = Section {
    label: "Customer story",
};

#[derive(Clone)]
pub struct QuotePerson {
    pub name: &'static str,
    pub role: &'static str,
    pub company: &'static str,
}

pub struct Quote {
    pub before: &'static str,
    pub phrase: &'static str,
    pub after: &'static str,
    pub person: QuotePerson,
}

pub const QUOTE: Quote = Quote {
    before: "Monday mornings used to go on rebuilding the same report by hand. Now ",
    phrase: "the numbers are waiting before standup",
    after: ", and the hour goes into talking about them.",
    person: QuotePerson {
        name: "Yusuf Demir",
        role: "Head of Finance",
        company: "Brightwater Ferries",
    },
};

#[derive(Clone)]
pub struct Feature {
    pub name: &'static str,
    pub text: &'static str,
    pub link_label: &'static str,
    pub href: &'static str,
}

pub const FEATURE: Feature = Feature {
    name: "Monday digest",
    text: "Ledgerline posts last week’s revenue, refunds and cash to your team channel at 8:00 every Monday, with one line on what moved and why.",
    link_label: "See how the digest works",
    href: "#",
};
