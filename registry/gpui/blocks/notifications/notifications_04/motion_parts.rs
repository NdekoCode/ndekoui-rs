use gpui::Empty;
use ndekoui_gpui::drawing::{Drawing, RenderRoots, Roots, roots};
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

const SIZE_SPRING: Transition = Transition::spring(0.32, 0.0);

const ARRIVE: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const ROW_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        opacity_transition: Some(ARRIVE),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        opacity_transition: Some(LEAVE),
        ..Target::NONE
    },
    transition: SIZE_SPRING,
    delay: 0.0,
    exit_transition: SIZE_SPRING,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const ROW_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_PRESENCE: PresenceMotion = PresenceMotion {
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

const SWAP_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const DOT_ARRIVE: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const DOT_LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const DOT_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.4),
    ..Target::NONE
};

const DOT_PRESENCE: PresenceMotion = PresenceMotion {
    initial: DOT_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: DOT_HIDDEN,
    transition: DOT_ARRIVE,
    delay: 0.0,
    exit_transition: DOT_LEAVE,
    exit_delay: 0.0,
};

const DOT_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: DOT_ARRIVE,
    delay: 0.0,
    exit_transition: DOT_LEAVE,
    exit_delay: 0.0,
};

pub fn row_collapse_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_PRESENCE
}

fn swap_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return SWAP_FADE;
    }
    SWAP_PRESENCE
}

fn dot_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return DOT_FADE;
    }
    DOT_PRESENCE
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
    content: Drawing,
}

roots!(Swap);
ndekoui_gpui::default_new!(Swap);

#[allow(dead_code)]
impl Swap {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            swap_key: String::new(),
            content: Drawing::default(),
        }
    }

    pub fn swap_key(mut self, swap_key: impl Into<String>) -> Self {
        self.swap_key = swap_key.into();
        self
    }

    pub fn content(mut self, content: impl Into<Drawing>) -> Self {
        self.content = content.into();
        self
    }
}

impl RenderRoots for Swap {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            swap_key, content, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = swap_presence_of(should_reduce_motion());
        let content = SwapContent {
            key: swap_key,
            element: content,
        };
        let list = use_swap(window, cx, &content, key_of_content);
        let rows = list.rows();
        Roots::new().children(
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

pub struct UnreadDot {
    key: Key,
    is_unread: bool,
    look: Look,
}

component!(UnreadDot);
ndekoui_gpui::default_new!(UnreadDot);

#[allow(dead_code)]
impl UnreadDot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_unread: false,
            look: Look::new(),
        }
    }

    pub fn is_unread(mut self, is_unread: bool) -> Self {
        self.is_unread = is_unread;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for UnreadDot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_unread, look, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = dot_presence_of(should_reduce_motion());
        let dot = use_presence(window, cx, is_unread, motion);
        let looks = cn([
            Look::new()
                .bg(theme().primary)
                .block()
                .size_1p5()
                .rounded_full(),
            look,
        ]);
        if dot.is_mounted() {
            div()
                .look(cn([looks, dot.look()]))
                .data("aria-hidden", true)
                .carried(dot)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}
