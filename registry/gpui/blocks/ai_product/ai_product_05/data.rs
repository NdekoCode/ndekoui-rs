#[derive(Clone)]
pub struct Section {
    pub label: &'static str,
    #[allow(dead_code, reason = "React reads it, this flavour does not")]
    pub caption: &'static str,
    pub note: &'static str,
}

pub const SECTION: Section = Section {
    label: "Before and after",
    caption: "Most of a support week went to busywork: copying figures, chasing replies, filing the same note twice. Now an agent drafts it, and the week goes to judgment.",
    note: "Illustrative split of one team week",
};

pub const BLOCK_COUNT: i32 = 25;

pub const BLOCK_SHARE: i32 = 100 / BLOCK_COUNT;

pub const BUSYWORK_BEFORE: i32 = 18;

pub const BUSYWORK_AFTER: i32 = 5;

pub const FLIP_COUNT: i32 = BUSYWORK_BEFORE - BUSYWORK_AFTER;

pub fn flip_rank_of(block_index: i32) -> Option<i32> {
    let is_before_busywork = block_index < BUSYWORK_BEFORE;
    let is_kept = block_index < BUSYWORK_AFTER;
    if !is_before_busywork || is_kept {
        return None;
    }
    Some(BUSYWORK_BEFORE - 1 - block_index)
}

pub const BLOCKS: &[usize] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
];

pub const CAPTION_WORDS: &[&str] = &[
    "Most",
    "of",
    "a",
    "support",
    "week",
    "went",
    "to",
    "busywork:",
    "copying",
    "figures,",
    "chasing",
    "replies,",
    "filing",
    "the",
    "same",
    "note",
    "twice.",
    "Now",
    "an",
    "agent",
    "drafts",
    "it,",
    "and",
    "the",
    "week",
    "goes",
    "to",
    "judgment.",
];

pub const WORDS_END: f64 = 0.55;

pub const FLIPS_START: f64 = 0.3;
