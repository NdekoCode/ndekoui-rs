use gpui::Role;
use ndekoui_gpui::prelude::*;

use super::shimmer_label::ShimmerLabel;

#[allow(dead_code, reason = "each mark uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThinkingSize {
    Sm,
    #[default]
    Md,
    Lg,
}

pub const DEFAULT_LABEL: &str = "Thinking";

pub fn mark_box_of(size: ThinkingSize) -> Look {
    let look = Look::new().relative().flex_shrink_0();
    match size {
        ThinkingSize::Sm => look.size_4(),
        ThinkingSize::Md => look.size_5(),
        ThinkingSize::Lg => look.size_6(),
    }
}

fn label_type_of(size: ThinkingSize) -> Look {
    let look = Look::new();
    match size {
        ThinkingSize::Sm => look.text_size(rems(0.75)).line_height(rems(1.0)),
        ThinkingSize::Md => look.text_size(px(13.0)).line_height(rems(1.25)),
        ThinkingSize::Lg => look.text_size(rems(0.875)).line_height(rems(1.5)),
    }
}

fn row_gap_of(size: ThinkingSize) -> Look {
    let look = Look::new();
    match size {
        ThinkingSize::Sm => look.gap_1p5(),
        ThinkingSize::Md => look.gap_2(),
        ThinkingSize::Lg => look.gap_2p5(),
    }
}

/// A mark that moves, beside the words that say what is going on.
pub struct ThinkingStatus {
    key: Key,
    label: SharedString,
    size: ThinkingSize,
    is_done: bool,
    can_loop: bool,
    shows_label: bool,
    children: Vec<AnyElement>,
}

component!(ThinkingStatus);

impl ThinkingStatus {
    #[track_caller]
    pub fn new(label: impl Into<SharedString>, size: ThinkingSize) -> Self {
        Self {
            key: Key::here(),
            label: label.into(),
            size,
            is_done: false,
            can_loop: false,
            shows_label: true,
            children: Vec::new(),
        }
    }

    pub fn is_done(mut self, is_done: bool) -> Self {
        self.is_done = is_done;
        self
    }

    pub fn can_loop(mut self, can_loop: bool) -> Self {
        self.can_loop = can_loop;
        self
    }

    #[allow(dead_code, reason = "only a compact mark hides its words")]
    pub fn shows_label(mut self, shows_label: bool) -> Self {
        self.shows_label = shows_label;
        self
    }
}

impl ParentElement for ThinkingStatus {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ThinkingStatus {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let words = self.label.clone();
        let row = Look::new().flex().max_w_full().min_w_0().items_start();
        div()
            .id("thinking-status")
            .role(Role::Status)
            .aria_label(self.label)
            .look(cn([row, row_gap_of(self.size)]))
            .children(self.children)
            .when(self.shows_label, |status| {
                status.child(
                    ShimmerLabel::new(words)
                        .is_done(self.is_done)
                        .can_loop(self.can_loop)
                        .look(label_type_of(self.size)),
                )
            })
    }
}
