#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    Ready,
    Reading,
    Failed,
}

#[derive(Clone, PartialEq)]
pub struct Source {
    pub id: usize,
    pub name: String,
    pub kind: &'static str,
    pub passages: usize,
    pub age: &'static str,
    pub state: State,
    pub is_used: bool,
}

pub struct Passage {
    pub source: usize,
    pub place: &'static str,
    pub keywords: &'static [&'static str],
    pub text: &'static str,
}

pub static PASSAGES: [Passage; 5] = [
    Passage {
        source: 0,
        place: "Page 3",
        keywords: &["rent", "bike", "days", "long", "keep", "longest"],
        text: "A bike can be rented for up to 14 days.",
    },
    Passage {
        source: 0,
        place: "Page 4",
        keywords: &["late", "return", "fee", "bike", "cost"],
        text: "A late return costs one more day for each day started.",
    },
    Passage {
        source: 1,
        place: "Deposit",
        keywords: &["deposit", "card", "back", "cost", "money"],
        text: "The deposit is released two working days after the bike is back.",
    },
    Passage {
        source: 1,
        place: "Opening hours",
        keywords: &["open", "hours", "sunday", "close", "shop"],
        text: "The shop opens from 9 to 18, and from 10 to 15 on Sunday.",
    },
    Passage {
        source: 2,
        place: "Row 12",
        keywords: &["price", "cost", "electric", "day", "bike"],
        text: "Electric bike, one day: 38. City bike, one day: 19.",
    },
];

pub fn starting_sources() -> Vec<Source> {
    vec![
        Source {
            id: 0,
            name: "rental-terms.pdf".to_string(),
            kind: "File",
            passages: 42,
            age: "Read today",
            state: State::Ready,
            is_used: true,
        },
        Source {
            id: 1,
            name: "help.fjordbikes.example".to_string(),
            kind: "Website",
            passages: 128,
            age: "Read 3 days ago",
            state: State::Ready,
            is_used: true,
        },
        Source {
            id: 2,
            name: "prices-summer.csv".to_string(),
            kind: "File",
            passages: 16,
            age: "Read 2 weeks ago",
            state: State::Ready,
            is_used: true,
        },
        Source {
            id: 3,
            name: "intranet.fjordbikes.example".to_string(),
            kind: "Website",
            passages: 0,
            age: "Never read",
            state: State::Failed,
            is_used: false,
        },
    ]
}

pub fn next_id_of(sources: &[Source]) -> usize {
    let highest = sources.iter().map(|source| source.id).max();
    let after = highest.map_or(0, |highest| highest + 1);
    after.max(4)
}

pub fn new_source(id: usize, name: &str) -> Source {
    Source {
        id,
        name: name.to_string(),
        kind: "Website",
        passages: 0,
        age: "Never read",
        state: State::Reading,
        is_used: true,
    }
}

pub fn clean_address(text: &str) -> String {
    let trimmed = text.trim().to_lowercase();
    let bare = trimmed
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    bare.trim_end_matches('/').to_string()
}

pub fn problem_with(address: &str, sources: &[Source]) -> Option<&'static str> {
    if address.is_empty() {
        return Some("Type an address first.");
    }
    let has_dot = address.contains('.');
    let has_space = address.contains(' ');
    if !has_dot || has_space {
        return Some("This does not look like an address, for example help.shop.example.");
    }
    let is_known = sources.iter().any(|source| source.name == address);
    if is_known {
        return Some("This source is already in the list.");
    }
    None
}

pub fn finished(source: &Source) -> Source {
    let mut next = source.clone();
    if source.state != State::Reading {
        return next;
    }
    next.state = State::Ready;
    next.age = "Read just now";
    next.is_used = true;
    if next.passages == 0 {
        next.passages = 12 + next.name.len();
    }
    next
}

pub fn total_of(sources: &[Source]) -> usize {
    let used = sources.iter().filter(|source| source.is_used);
    used.map(|source| source.passages).sum()
}

fn asked_words(question: &str) -> Vec<String> {
    let lowered = question.to_lowercase();
    let words = lowered.split(|letter: char| !letter.is_alphanumeric());
    let long_words = words.filter(|word| word.len() > 2);
    long_words.map(String::from).collect()
}

fn matches_of(passage: &Passage, words: &[String]) -> usize {
    let matched = words
        .iter()
        .filter(|word| passage.keywords.contains(&word.as_str()));
    matched.count()
}

fn is_searched(passage: &Passage, sources: &[Source]) -> bool {
    let source = sources.iter().find(|source| source.id == passage.source);
    source.is_some_and(|source| source.is_used && source.state == State::Ready)
}

pub fn found_for(question: &str, sources: &[Source]) -> Vec<usize> {
    let words = asked_words(question);
    let mut found = Vec::new();
    for (index, passage) in PASSAGES.iter().enumerate() {
        let count = matches_of(passage, &words);
        if count > 0 && is_searched(passage, sources) {
            found.push((count, index));
        }
    }
    found.sort_by_key(|(count, _)| std::cmp::Reverse(*count));
    found.into_iter().map(|(_, index)| index).collect()
}

pub fn name_of(id: usize, sources: &[Source]) -> String {
    let found = sources.iter().find(|source| source.id == id);
    found.map(|source| source.name.clone()).unwrap_or_default()
}
