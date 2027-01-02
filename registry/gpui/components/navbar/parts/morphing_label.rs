use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

fn label_look() -> Look {
    Look::new().flex().whitespace_nowrap()
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const EXIT_TRANSITION: Transition = Transition::tween(0.1, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
    exit_delay: 0.0,
};

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

pub struct MorphingLabel {
    key: Key,
    value: String,
    look: Option<Look>,
    content: Drawing,
}

component!(MorphingLabel);
ndekoui_gpui::default_new!(MorphingLabel);

#[allow(dead_code)]
impl MorphingLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            look: None,
            content: Drawing::default(),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    pub fn content(mut self, content: impl Into<Drawing>) -> Self {
        self.content = content.into();
        self
    }
}

impl RenderOnce for MorphingLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            look,
            content,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let label_variants = label_variants_of(should_reduce_motion());
        let swap = use_swap(window, cx, &value, |value: &String| value.clone());
        let swap_rows = swap.rows();
        let caller_looks = look.unwrap_or_default();
        let looks = cn([label_look(), caller_looks]);
        AnimatedSize::new()
            .axis(SizeAxis::Width)
            .r#as(AnimatedSizeAs::Span)
            .content_look(Look::new().relative().flex())
            .children(swap_rows.into_iter().map(|row| {
                MorphingRow::new(row.presence, label_variants)
                    .key(row.key.clone())
                    .look(looks.clone())
                    .child(content.clone())
            }))
    }
}

struct MorphingRow {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    look: Look,
    children: Vec<AnyElement>,
}

component!(MorphingRow);

impl MorphingRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for MorphingRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for MorphingRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            look,
            children,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([look, presence.look()]))
            .children(children)
            .carried(presence)
    }
}
