use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

const ARRIVE: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LEAVE: Transition = Transition::tween(0.1, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const BLUR_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const BLUR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: BLUR_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLUR_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

fn variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BLUR_VARIANTS
}

#[derive(Clone, PartialEq)]
struct LabelContent {
    key: String,
    element: Drawing,
}

fn key_of_content(content: &LabelContent) -> String {
    content.key.clone()
}

pub struct MorphLabel {
    key: Key,
    value: String,
    content: Drawing,
}

component!(MorphLabel);
ndekoui_gpui::default_new!(MorphLabel);

#[allow(dead_code)]
impl MorphLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            content: Drawing::default(),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn content(mut self, content: impl Into<Drawing>) -> Self {
        self.content = content.into();
        self
    }
}

impl RenderOnce for MorphLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { value, content, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = variants_of(should_reduce_motion());
        let content = LabelContent {
            key: value,
            element: content,
        };
        let list = use_swap(window, cx, &content, key_of_content);
        let rows = list.rows();
        AnimatedSize::new()
            .axis(SizeAxis::Width)
            .r#as(AnimatedSizeAs::Span)
            .content_look(Look::new().relative().flex())
            .children(
                rows.into_iter()
                    .map(|row| LabelRow::new(row.item, row.presence, motion).key(row.key.clone())),
            )
    }
}

struct LabelRow {
    key: Key,
    content: LabelContent,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(content: LabelContent, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            content,
            presence,
            motion,
        }
    }
}

impl RenderOnce for LabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new().flex().whitespace_nowrap(),
                presence.look(),
            ]))
            .child(content.element)
            .carried(presence)
    }
}
