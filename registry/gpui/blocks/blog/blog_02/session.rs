use crate::components::hooks::use_session::{SessionStep, StepBy};

#[derive(Clone, PartialEq)]
pub struct PostState {
    pub read_to: &'static str,
    pub read_request: u32,
    pub is_link_copied: bool,
    pub spoken: String,
}

#[derive(Clone, PartialEq)]
pub enum PostAction {
    ReadTo { heading: &'static str },
    LinkCopied,
    CopyReset,
}

type Step = SessionStep<PostState, PostAction>;

pub const TOP: &str = "top";

pub fn initial() -> PostState {
    PostState {
        read_to: TOP,
        read_request: 0,
        is_link_copied: false,
        spoken: String::new(),
    }
}

pub fn reducer(state: &PostState, action: &PostAction) -> PostState {
    match action {
        PostAction::ReadTo { heading } => PostState {
            read_to: heading,
            read_request: state.read_request + 1,
            ..state.clone()
        },
        PostAction::LinkCopied => PostState {
            is_link_copied: true,
            spoken: "Link to the post copied".to_string(),
            ..state.clone()
        },
        PostAction::CopyReset => PostState {
            is_link_copied: false,
            ..state.clone()
        },
    }
}

fn read_to(after: f64, heading: &'static str) -> Step {
    SessionStep::new(after, PostAction::ReadTo { heading }).by(StepBy::Demo)
}

fn pressed(after: f64, control: &'static str, action: PostAction) -> Step {
    SessionStep::new(after, action)
        .by(StepBy::Demo)
        .press(control)
}

pub fn script() -> Vec<Step> {
    vec![
        read_to(1500.0, "small-changes"),
        read_to(2300.0, "merging"),
        read_to(2300.0, "replayed"),
        pressed(
            2000.0,
            "toc-rollout",
            PostAction::ReadTo { heading: "rollout" },
        ),
        pressed(1900.0, "copy-link", PostAction::LinkCopied),
        read_to(2200.0, TOP),
    ]
}

pub fn resting() -> PostState {
    initial()
}

pub const LOOP_AFTER_MS: f64 = 2200.0;
