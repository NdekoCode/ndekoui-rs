use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

fn swap_text_look() -> Look {
    Look::new().relative().flex().min_w_0()
}

fn swap_row_look() -> Look {
    Look::new().origin(0.0, 0.5).truncate()
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_AWAY: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_AWAY,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_AWAY,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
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
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

pub struct SwapText {
    key: Key,
    text: String,
    look: Option<Look>,
}

component!(SwapText);
ndekoui_gpui::default_new!(SwapText);

#[allow(dead_code)]
impl SwapText {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            look: None,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for SwapText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { text, look, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces = should_reduce_motion();
        let variants = swap_variants_of(reduces);
        let swap = use_swap(window, cx, &text, |text: &String| text.clone());
        let swap_rows = swap.rows();
        let caller_looks = look.unwrap_or_default();
        let looks = cn([swap_text_look(), caller_looks]);

        div().look(looks).children(swap_rows.into_iter().map(|row| {
            SwapRow::new(row.presence, variants)
                .key(row.key.clone())
                .text(row.item.to_string())
        }))
    }
}

struct SwapRow {
    key: Key,
    text: String,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            presence,
            motion,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);

        div()
            .look(cn([swap_row_look(), presence.look()]))
            .child(text)
            .carried(presence)
    }
}
