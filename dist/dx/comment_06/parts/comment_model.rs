use std::sync::atomic::{AtomicUsize, Ordering};

use super::people::{CURRENT_USER_ID, PEOPLE};
use super::time::NOW;

#[derive(Clone, Debug, PartialEq)]
pub struct CommentItem {
    pub id: String,
    pub author_id: &'static str,
    pub at: &'static str,
    pub body: String,
    pub edited_at: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub text: String,
    pub is_mention: bool,
}

pub const MENTION_TRIGGER: &str = "@";

pub fn comment_of(id: &str, author_id: &'static str, at: &'static str, body: &str) -> CommentItem {
    CommentItem {
        id: id.to_string(),
        author_id,
        at,
        body: body.to_string(),
        edited_at: None,
    }
}

fn mention_tokens() -> Vec<String> {
    let people = PEOPLE.iter();
    let mut tokens: Vec<String> = people
        .map(|person| format!("{MENTION_TRIGGER}{}", person.name))
        .collect();
    tokens.sort_by_key(|token| std::cmp::Reverse(token.encode_utf16().count()));
    tokens
}

fn push_plain(segments: &mut Vec<Segment>, text: &str) {
    if text.is_empty() {
        return;
    }
    let segment = Segment {
        text: text.to_string(),
        is_mention: false,
    };
    segments.push(segment);
}

pub fn segments_of(text: &str) -> Vec<Segment> {
    let tokens = mention_tokens();
    let mut segments = Vec::new();
    let mut plain = String::new();
    let mut index = 0;
    while let Some(rest) = text.get(index..) {
        let Some(letter) = rest.chars().next() else {
            break;
        };
        let mut candidates = tokens.iter();
        let token = candidates.find(|candidate| rest.starts_with(candidate.as_str()));
        if let Some(token) = token {
            push_plain(&mut segments, &plain);
            let mention = Segment {
                text: token.clone(),
                is_mention: true,
            };
            segments.push(mention);
            plain.clear();
            index += token.len();
            continue;
        }
        plain.push(letter);
        index += letter.len_utf8();
    }
    push_plain(&mut segments, &plain);
    segments
}

static DRAFT_COUNT: AtomicUsize = AtomicUsize::new(0);

pub fn draft_comment_of(body: &str) -> CommentItem {
    let previous = DRAFT_COUNT.fetch_add(1, Ordering::Relaxed);
    let count = previous + 1;
    let id = format!("draft-{count}");
    comment_of(&id, CURRENT_USER_ID, NOW, body)
}

pub fn comment_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "comment";
    }
    "comments"
}

pub fn reply_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "reply";
    }
    "replies"
}
