#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FactId {
    Laptops,
    Hourly,
    Restore,
}

#[derive(Clone)]
pub struct Phrase {
    pub fact: FactId,
    pub text: &'static str,
}

#[derive(Clone)]
pub struct Fact {
    pub id: FactId,
    pub title: &'static str,
    pub detail: &'static str,
}

#[derive(Clone)]
pub struct Hero {
    pub eyebrow: &'static str,
    pub lead: &'static str,
    pub primary_action: &'static str,
    pub secondary_action: &'static str,
    pub facts_label: &'static str,
}

pub const HERO: Hero = Hero {
    eyebrow: "Laptop backups for teams of five to five hundred",
    lead: "Keelbox copies what changed on each laptop to storage only your team can read, and puts any file back from the menu bar.",
    primary_action: "Start a 30-day trial",
    secondary_action: "See how a restore works",
    facts_label: "What the statement rests on",
};

pub const PHRASES: &[Phrase] = &[
    Phrase {
        fact: FactId::Laptops,
        text: "Every laptop,",
    },
    Phrase {
        fact: FactId::Hourly,
        text: "every hour,",
    },
    Phrase {
        fact: FactId::Restore,
        text: "back in one click.",
    },
];

pub const FACTS: &[Fact] = &[
    Fact {
        id: FactId::Laptops,
        title: "Mac, Windows and Linux",
        detail: "One small agent per laptop, installed from a link you send to the team",
    },
    Fact {
        id: FactId::Hourly,
        title: "Every hour, in the background",
        detail: "Only the parts of files that changed travel, so most backups end in under a minute",
    },
    Fact {
        id: FactId::Restore,
        title: "Restore from the menu bar",
        detail: "Pick a file, a folder or a whole laptop, and any day of the last year to bring it back from",
    },
];

pub const FIRST_FACT: FactId = FactId::Laptops;
