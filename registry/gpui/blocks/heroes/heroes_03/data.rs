#[derive(Clone)]
pub struct Hero {
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub note: &'static str,
}

#[derive(Clone)]
pub struct Author {
    pub name: &'static str,
}

pub struct Issue {
    pub author: Author,
    pub publication: &'static str,
    pub number: &'static str,
    pub subject: &'static str,
    pub excerpt: &'static str,
    pub status: &'static str,
    pub sends_at: &'static str,
}

pub const HERO: Hero = Hero {
    eyebrow: "Private beta",
    title: "You write the issue, Fernpost sends it to every reader",
    description: "Drafts, schedules and subscriber lists in one quiet editor. Leave your address and we send an invite as soon as a seat opens.",
    note: "One email when your invite is ready, nothing else until you sign in",
};

pub const ISSUE: Issue = Issue {
    author: Author { name: "Ama Mensah" },
    publication: "Notes from the reading room",
    number: "Issue 48",
    subject: "Three books about rivers, and one about leaving",
    excerpt: "This week I read slowly on purpose. Here is what stayed with me, and the passage I copied into the margin of my notebook.",
    status: "Scheduled",
    sends_at: "Tue 07:00",
};
