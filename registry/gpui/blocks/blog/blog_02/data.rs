pub enum ArticleBlock {
    Paragraph {
        text: &'static str,
    },
    Quote {
        text: &'static str,
        person: &'static str,
        role: &'static str,
    },
    List {
        items: &'static [&'static str],
    },
    Code {
        code: &'static str,
        caption: &'static str,
    },
}

pub struct Section {
    pub id: &'static str,
    pub title: &'static str,
    pub blocks: &'static [ArticleBlock],
}

#[derive(Clone)]
pub struct Neighbour {
    pub title: &'static str,
    pub href: &'static str,
}

#[derive(Clone)]
pub struct Related {
    pub title: &'static str,
    pub topic: &'static str,
    pub date: &'static str,
    pub minutes: u32,
    pub href: &'static str,
}

#[derive(Clone)]
pub struct Blog {
    pub company: &'static str,
    pub blog_href: &'static str,
    pub topic_href: &'static str,
}

#[derive(Clone)]
pub struct Post {
    pub title: &'static str,
    pub lead: &'static str,
    pub topic: &'static str,
    pub author: &'static str,
    pub date: &'static str,
    pub iso_date: &'static str,
    pub minutes: u32,
    pub link: &'static str,
}

pub const BLOG: Blog = Blog {
    company: "Saltmarsh",
    blog_href: "#blog",
    topic_href: "#blog-engineering",
};

pub const POST: Post = Post {
    title: "Offline sync that survives a week without signal",
    lead: "Surveyors spend days on islands with no network. We rebuilt sync around a log of small changes that merge cleanly when the boat gets back to the harbour.",
    topic: "Engineering",
    author: "Ines Duarte",
    date: "4 Nov 2026",
    iso_date: "2026-11-04",
    minutes: 9,
    link: "https://saltmarsh.example/blog/offline-sync",
};

pub const SECTIONS: &[Section] = &[
    Section {
        id: "week-offline",
        title: "A week without signal",
        blocks: &[
            ArticleBlock::Paragraph {
                text: "Most of the people who use Saltmarsh count things in places phones were not built for: salt marsh, sea cliffs, upland bog. A seabird team on a small island can go six days without a bar of signal, then sync everything from the ferry on the way home.",
            },
            ArticleBlock::Paragraph {
                text: "Our first sync engine sent whole records. When two people edited the same quadrat while offline, the last phone to reach a network won, and the other visit quietly disappeared. Nobody noticed until the season report.",
            },
            ArticleBlock::Quote {
                text: "We carried a paper notebook as well, because one of the phones always lost the last day.",
                person: "Rhys Morgan",
                role: "Field lead on the estuary count",
            },
        ],
    },
    Section {
        id: "small-changes",
        title: "A log of small changes",
        blocks: &[
            ArticleBlock::Paragraph {
                text: "We stopped sending records and started sending what happened to them. Every tap that changes data becomes one small entry: set the count of curlews to 14, attach this photo, move this point two metres north.",
            },
            ArticleBlock::Code {
                code: "{\n  \"device\": \"phone-7f2\",\n  \"seq\": 4182,\n  \"record\": \"visit/dee-14\",\n  \"set\": { \"curlew\": 14 }\n}",
                caption: "One entry of the log, as the phone writes it",
            },
            ArticleBlock::Paragraph {
                text: "Entries carry the phone that wrote them and a counter that only goes up. They are written to the phone first and never edited afterwards, so a crash in the middle of a count loses at most the entry being written.",
            },
        ],
    },
    Section {
        id: "merging",
        title: "Merging when the boat gets back",
        blocks: &[
            ArticleBlock::Paragraph {
                text: "When a phone finds a network it sends every entry the server has not seen, in order, and the server replays them on top of what it already holds. Two entries that touch different fields both land, which covers almost every case we saw in a season.",
            },
            ArticleBlock::List {
                items: &[
                    "Different fields: both changes are kept",
                    "Same field and same value: there is nothing to decide",
                    "Same field, different values: the field lead picks one, and nothing is thrown away",
                ],
            },
            ArticleBlock::Paragraph {
                text: "When two entries change the same field, the record is flagged instead of overwritten. The field lead sees both values side by side, with the names of the two people who entered them, and keeps one.",
            },
        ],
    },
    Section {
        id: "replayed",
        title: "Replaying last season",
        blocks: &[
            ArticleBlock::Paragraph {
                text: "Before shipping, we replayed the logs of last season through the new engine. Every visit the old engine had overwritten came back, with its conflict flagged for a person to settle.",
            },
            ArticleBlock::Paragraph {
                text: "The log is also smaller than the records were. A day of counting is a few hundred entries of a few dozen bytes each, so even a weak signal on the ferry is enough to send a week.",
            },
        ],
    },
    Section {
        id: "rollout",
        title: "Rolling it out",
        blocks: &[
            ArticleBlock::Paragraph {
                text: "The new engine ran beside the old one for a month, writing the log without using it. Once both agreed on every record for two weeks, we moved teams over one region at a time, starting with the ones that spend the longest offline.",
            },
            ArticleBlock::Paragraph {
                text: "If you lead a team, there is nothing to do: the next update moves your phones to the log. Conflicts appear in the review tab of each survey, with a dot on the tab while one waits for you.",
            },
        ],
    },
];

pub const PREVIOUS: Neighbour = Neighbour {
    title: "A species picker for gloved hands",
    href: "#gloved-picker",
};

pub const NEXT: Neighbour = Neighbour {
    title: "Planning the winter counts with three teams",
    href: "#winter-counts",
};

pub const RELATED: &[Related] = &[
    Related {
        title: "Why we moved search into the phone",
        topic: "Engineering",
        date: "7 Oct 2026",
        minutes: 8,
        href: "#search-on-phone",
    },
    Related {
        title: "What a bat survey taught us about battery life",
        topic: "Engineering",
        date: "16 Sep 2026",
        minutes: 6,
        href: "#bat-battery",
    },
    Related {
        title: "Photos that keep their place on the map",
        topic: "Product",
        date: "21 Oct 2026",
        minutes: 4,
        href: "#photo-pins",
    },
];
