use crate::components::hooks::use_session::{SessionStep, StepBy};

use super::data::{POSTS, Post, TopicId, topic_key_of, topic_of};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TopicFilter {
    All,
    Topic(TopicId),
}

#[derive(Clone, PartialEq)]
pub struct BlogState {
    pub topic: TopicFilter,
    pub query: String,
    pub visible: usize,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum BlogAction {
    TopicPicked { topic: TopicFilter },
    Searched { query: String },
    LoadedMore,
    Cleared,
}

type Step = SessionStep<BlogState, BlogAction>;

const PAGE_SIZE: usize = 6;

/// One more row of the widest grid.
const LOAD_STEP: usize = 3;

/// The newest post, which sits apart while the reader browses.
pub fn featured() -> &'static Post {
    &POSTS[0]
}

pub fn initial() -> BlogState {
    BlogState {
        topic: TopicFilter::All,
        query: String::new(),
        visible: PAGE_SIZE,
        spoken: String::new(),
    }
}

/// The id a filter has in the page's markup and in the demonstration's presses.
pub const fn filter_key_of(filter: TopicFilter) -> &'static str {
    match filter {
        TopicFilter::All => "all",
        TopicFilter::Topic(id) => topic_key_of(id),
    }
}

fn words_of(query: &str) -> Vec<String> {
    let trimmed = query.trim();
    let lowered = trimmed.to_lowercase();
    let words = lowered.split_whitespace().map(str::to_string);
    words.collect()
}

fn matches_query(post: &Post, words: &[String]) -> bool {
    let text = format!("{} {}", post.title, post.excerpt);
    let lowered = text.to_lowercase();
    words.iter().all(|word| lowered.contains(word.as_str()))
}

fn matches_topic(post: &Post, topic: TopicFilter) -> bool {
    let TopicFilter::Topic(id) = topic else {
        return true;
    };
    post.topic == id
}

/// With no topic and no search, the newest post sits apart as the featured one.
pub fn is_browsing(state: &BlogState) -> bool {
    let words = words_of(&state.query);
    let has_query = !words.is_empty();
    let is_every_topic = state.topic == TopicFilter::All;
    is_every_topic && !has_query
}

pub fn posts_in(state: &BlogState) -> Vec<&'static Post> {
    let words = words_of(&state.query);
    let is_match = |post: &&'static Post| {
        let is_in_topic = matches_topic(post, state.topic);
        is_in_topic && matches_query(post, &words)
    };
    let matching = POSTS.iter().filter(is_match);
    if !is_browsing(state) {
        return matching.collect();
    }
    let featured_id = featured().id;
    let rest = matching.filter(|post| post.id != featured_id);
    rest.collect()
}

pub fn count_of_topic(topic: TopicFilter) -> usize {
    let in_topic = POSTS.iter().filter(|post| matches_topic(post, topic));
    in_topic.count()
}

fn posts_word_of(count: usize) -> String {
    if count == 1 {
        return "1 post".to_string();
    }
    format!("{count} posts")
}

fn topic_name_of(topic: TopicFilter) -> &'static str {
    let TopicFilter::Topic(id) = topic else {
        return "all topics";
    };
    topic_of(id).label
}

fn found_line_of(state: &BlogState) -> String {
    let count = posts_in(state).len();
    if count == 0 {
        return "No posts match".to_string();
    }
    let posts_word = posts_word_of(count);
    let topic_name = topic_name_of(state.topic);
    format!("{posts_word} in {topic_name}")
}

/// A change of topic or search starts the list from its first page.
fn filtered(next: BlogState) -> BlogState {
    let next = BlogState {
        visible: PAGE_SIZE,
        ..next
    };
    let spoken = found_line_of(&next);
    BlogState { spoken, ..next }
}

fn loaded_more(state: &BlogState) -> BlogState {
    let total = posts_in(state).len();
    let wanted = state.visible + LOAD_STEP;
    let visible = wanted.min(total);
    if visible <= state.visible {
        return state.clone();
    }
    let added = visible - state.visible;
    let added_word = posts_word_of(added);
    let spoken = format!("{added_word} more");
    BlogState {
        visible,
        spoken,
        ..state.clone()
    }
}

pub fn reducer(state: &BlogState, action: &BlogAction) -> BlogState {
    match action {
        BlogAction::TopicPicked { topic } => filtered(BlogState {
            topic: *topic,
            ..state.clone()
        }),
        BlogAction::Searched { query } => filtered(BlogState {
            query: query.clone(),
            ..state.clone()
        }),
        BlogAction::LoadedMore => loaded_more(state),
        BlogAction::Cleared => filtered(BlogState {
            topic: TopicFilter::All,
            query: String::new(),
            ..state.clone()
        }),
    }
}

fn demo(after: f64, control: &'static str, action: BlogAction) -> Step {
    SessionStep::new(after, action)
        .by(StepBy::Demo)
        .press(control)
}

fn picked(topic: TopicFilter) -> BlogAction {
    BlogAction::TopicPicked { topic }
}

/// A reader loads another row, narrows to Design and comes back to every topic. Picking a topic
/// starts the list from its first page, so the round ends on the page it began with.
pub fn script() -> Vec<Step> {
    vec![
        demo(1700.0, "load-more", BlogAction::LoadedMore),
        demo(
            2600.0,
            "topic-design",
            picked(TopicFilter::Topic(TopicId::Design)),
        ),
        demo(2800.0, "topic-all", picked(TopicFilter::All)),
    ]
}

pub fn resting() -> BlogState {
    initial()
}

pub const LOOP_AFTER_MS: f64 = 2600.0;
