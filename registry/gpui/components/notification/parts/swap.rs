use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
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
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

#[derive(Clone, PartialEq)]
struct SwapContent {
    key: String,
    element: Drawing,
}

fn key_of_content(content: &SwapContent) -> String {
    content.key.clone()
}

pub struct Swap {
    key: Key,
    swap_key: String,
    look: Option<Look>,
    content: Drawing,
}

component!(Swap);
ndekoui_gpui::default_new!(Swap);

#[allow(dead_code)]
impl Swap {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            swap_key: String::new(),
            look: None,
            content: Drawing::default(),
        }
    }

    pub fn swap_key(mut self, swap_key: impl Into<String>) -> Self {
        self.swap_key = swap_key.into();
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

impl RenderOnce for Swap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            swap_key,
            look,
            content,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = variants_of(should_reduce_motion());
        let content = SwapContent {
            key: swap_key,
            element: content,
        };
        let list = use_swap(window, cx, &content, key_of_content);
        let rows = list.rows();
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().flex(), caller_looks]);
        div()
            .children(rows.into_iter().map(|row| {
                SwapRow::new(row.item, row.presence, motion)
                    .key(row.key.clone())
                    .look(looks.clone())
            }))
            .into_any_element()
    }
}

struct SwapRow {
    key: Key,
    content: SwapContent,
    presence: PresenceRow,
    motion: PresenceMotion,
    look: Look,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(content: SwapContent, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            content,
            presence,
            motion,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content,
            presence,
            motion,
            look,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([look, presence.look()]))
            .child(content.element)
            .carried(presence)
    }
}
