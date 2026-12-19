use crate::components::lib::agent_run::SeriesSlot;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TopicId {
    Engineering,
    Product,
    Design,
    Field,
    Company,
}

pub struct Topic {
    pub id: TopicId,
    pub label: &'static str,
    pub series: SeriesSlot,
}

#[derive(PartialEq)]
pub struct Post {
    pub id: &'static str,
    pub title: &'static str,
    pub excerpt: &'static str,
    pub topic: TopicId,
    pub author: &'static str,
    pub date: &'static str,
    pub iso_date: &'static str,
    pub minutes: u32,
    pub href: &'static str,
}

pub struct Blog {
    pub company: &'static str,
    pub name: &'static str,
    pub lead: &'static str,
}

pub const BLOG: Blog = Blog {
    company: "Saltmarsh",
    name: "Field notes",
    lead: "What we learn building Saltmarsh, and what surveyors teach us on the way",
};

pub const TOPICS: &[Topic] = &[
    Topic {
        id: TopicId::Engineering,
        label: "Engineering",
        series: SeriesSlot::One,
    },
    Topic {
        id: TopicId::Product,
        label: "Product",
        series: SeriesSlot::Two,
    },
    Topic {
        id: TopicId::Design,
        label: "Design",
        series: SeriesSlot::Three,
    },
    Topic {
        id: TopicId::Field,
        label: "Field stories",
        series: SeriesSlot::Four,
    },
    Topic {
        id: TopicId::Company,
        label: "Company",
        series: SeriesSlot::Five,
    },
];

pub const POSTS: &[Post] = &[
    Post {
        id: "offline-sync",
        title: "Offline sync that survives a week without signal",
        excerpt: "Surveyors spend days on islands with no network. We rebuilt sync around a log of small changes that merge cleanly when the boat gets back to the harbour.",
        topic: TopicId::Engineering,
        author: "Ines Duarte",
        date: "4 Nov 2026",
        iso_date: "2026-11-04",
        minutes: 9,
        href: "#offline-sync",
    },
    Post {
        id: "gloved-picker",
        title: "A species picker for gloved hands",
        excerpt: "Targets twice the usual size, the last five species one tap away, and no gesture that needs two fingers on a cold morning.",
        topic: TopicId::Design,
        author: "Maarten de Vries",
        date: "28 Oct 2026",
        iso_date: "2026-10-28",
        minutes: 6,
        href: "#gloved-picker",
    },
    Post {
        id: "photo-pins",
        title: "Photos that keep their place on the map",
        excerpt: "Every photo now carries the point it was taken from, so a quadrat shot in May lines up with the same quadrat in September.",
        topic: TopicId::Product,
        author: "Hannah Okafor",
        date: "21 Oct 2026",
        iso_date: "2026-10-21",
        minutes: 4,
        href: "#photo-pins",
    },
    Post {
        id: "curlews",
        title: "Counting curlews at dawn on the estuary",
        excerpt: "A volunteer team logged their winter counts on one shared form. What worked, what the tide got wrong, and what we changed after.",
        topic: TopicId::Field,
        author: "Rhys Morgan",
        date: "14 Oct 2026",
        iso_date: "2026-10-14",
        minutes: 7,
        href: "#curlews",
    },
    Post {
        id: "search-on-phone",
        title: "Why we moved search into the phone",
        excerpt: "Looking up a species should not wait for a server. The whole checklist now ships with the app and answers in a few milliseconds.",
        topic: TopicId::Engineering,
        author: "Ines Duarte",
        date: "7 Oct 2026",
        iso_date: "2026-10-07",
        minutes: 8,
        href: "#search-on-phone",
    },
    Post {
        id: "shared-forms",
        title: "Shared survey forms, without the spreadsheet",
        excerpt: "Build a form once, send it to the whole team, and see every visit arrive in one table instead of twelve attachments.",
        topic: TopicId::Product,
        author: "Hannah Okafor",
        date: "30 Sep 2026",
        iso_date: "2026-09-30",
        minutes: 5,
        href: "#shared-forms",
    },
    Post {
        id: "full-sun",
        title: "Colours you can read in full sun",
        excerpt: "We took the app to a salt flat at noon and changed half the palette. Contrast numbers on a desk do not survive the glare.",
        topic: TopicId::Design,
        author: "Maarten de Vries",
        date: "23 Sep 2026",
        iso_date: "2026-09-23",
        minutes: 5,
        href: "#full-sun",
    },
    Post {
        id: "bat-battery",
        title: "What a bat survey taught us about battery life",
        excerpt: "Night transects run for hours with the screen dimmed. We found the three things that drained phones before midnight.",
        topic: TopicId::Engineering,
        author: "Tobias Lind",
        date: "16 Sep 2026",
        iso_date: "2026-09-16",
        minutes: 6,
        href: "#bat-battery",
    },
    Post {
        id: "export-format",
        title: "Exporting to the national records format",
        excerpt: "One button now turns a season of visits into a file the records centre accepts, with grid references in the shape they expect.",
        topic: TopicId::Product,
        author: "Hannah Okafor",
        date: "9 Sep 2026",
        iso_date: "2026-09-09",
        minutes: 3,
        href: "#export-format",
    },
    Post {
        id: "seabirds",
        title: "Two seasons on the seabird count",
        excerpt: "Cliff ledges, sea fog and a ferry that runs twice a week. A field lead on planning a count around the weather.",
        topic: TopicId::Field,
        author: "Rhys Morgan",
        date: "2 Sep 2026",
        iso_date: "2026-09-02",
        minutes: 8,
        href: "#seabirds",
    },
    Post {
        id: "first-year",
        title: "Our first year as a team of nine",
        excerpt: "Why we still answer every support message ourselves, and the two hires we would make again tomorrow.",
        topic: TopicId::Company,
        author: "Clara Benn",
        date: "26 Aug 2026",
        iso_date: "2026-08-26",
        minutes: 4,
        href: "#first-year",
    },
    Post {
        id: "boat-testing",
        title: "Testing the app on a boat, on purpose",
        excerpt: "Spray, gloves and a horizon that will not hold still. The test day that now opens every release.",
        topic: TopicId::Engineering,
        author: "Tobias Lind",
        date: "19 Aug 2026",
        iso_date: "2026-08-19",
        minutes: 5,
        href: "#boat-testing",
    },
];

/// The id a topic has in the page's markup and in the demonstration's presses.
pub const fn topic_key_of(id: TopicId) -> &'static str {
    match id {
        TopicId::Engineering => "engineering",
        TopicId::Product => "product",
        TopicId::Design => "design",
        TopicId::Field => "field",
        TopicId::Company => "company",
    }
}

pub fn topic_of(id: TopicId) -> &'static Topic {
    let topic = TOPICS.iter().find(|candidate| candidate.id == id);
    topic.unwrap_or(&TOPICS[0])
}
