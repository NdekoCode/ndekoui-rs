use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_row_presence,
    use_swap,
};
use ndekoui_gpui::prelude::*;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ENTER: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const HEIGHT_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const HEIGHT_PRESENCE: PresenceMotion = PresenceMotion {
    initial: HEIGHT_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: HEIGHT_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

pub fn height_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_PRESENCE;
    }
    HEIGHT_PRESENCE
}

pub fn fade_presence() -> PresenceMotion {
    FADE_PRESENCE
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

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

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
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
        let motion = swap_variants_of(should_reduce_motion());
        let content = SwapContent {
            key: swap_key,
            element: content,
        };
        let list = use_swap(window, cx, &content, key_of_content);
        let rows = list.rows();
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().relative().flex(), caller_looks]);
        div().look(looks).children(
            rows.into_iter()
                .map(|row| SwapRow::new(row.item, row.presence, motion).key(row.key.clone())),
        )
    }
}

struct SwapRow {
    key: Key,
    content: SwapContent,
    presence: PresenceRow,
    motion: PresenceMotion,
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
        }
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(content.element)
            .carried(presence)
    }
}
