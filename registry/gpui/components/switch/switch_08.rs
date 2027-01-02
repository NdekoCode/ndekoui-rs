use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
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

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn state_label_of(is_on: bool) -> &'static str {
    if is_on {
        return "On";
    }
    "Off"
}

pub struct Switch08 {
    key: Key,
}

component!(Switch08);
ndekoui_gpui::default_new!(Switch08);

#[allow(dead_code)]
impl Switch08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Switch08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_on = use_signal(window, cx, || true);
        let id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let label_variants = label_variants_of(should_reduce_motion());
        let state_label = state_label_of(is_on());
        let swap = use_swap(window, cx, &state_label, |state_label: &&'static str| {
            *state_label
        });
        let swap_rows = swap.rows();
        let checked = is_on();
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(
                Switch::new()
                    .id(id.clone())
                    .checked(checked)
                    .on_checked_change(move |value: bool| is_on.set(value))
                    .aria_label("Auto-save"),
            )
            .child(
                Label::new()
                    .look(Look::new().relative())
                    .r#for(id)
                    .children(swap_rows.into_iter().map(|row| {
                        SwapRow::new(row.presence, label_variants)
                            .key(row.key)
                            .state_label(row.item)
                    })),
            )
    }
}

struct SwapRow {
    key: Key,
    state_label: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            state_label: "",
            presence,
            motion,
        }
    }

    pub fn state_label(mut self, state_label: &'static str) -> Self {
        self.state_label = state_label;
        self
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state_label,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(state_label)
            .carried(presence)
    }
}
