use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonVariant};

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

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

fn toggle_label_of(is_expanded: bool) -> &'static str {
    if is_expanded {
        return "Show less";
    }
    "Show more"
}

pub struct Button49 {
    key: Key,
}

component!(Button49);
ndekoui_gpui::default_new!(Button49);

#[allow(dead_code)]
impl Button49 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button49 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_expanded = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let label_variants = label_variants_of(should_reduce_motion());
        let label = toggle_label_of(is_expanded());
        let swap = use_swap(window, cx, &label, |label: &&'static str| *label);
        let swap_rows = swap.rows();
        let toggle_expanded = {
            let is_expanded = is_expanded.clone();
            move |_| is_expanded.toggle()
        };
        Button::new()
            .look(Look::new().gap_1())
            .variant(ButtonVariant::Ghost)
            .on_click(toggle_expanded)
            .aria_expanded(is_expanded())
            .child(
                AnimatedSize::new()
                    .axis(SizeAxis::Width)
                    .r#as(AnimatedSizeAs::Span)
                    .content_look(Look::new().relative().flex())
                    .children(swap_rows.into_iter().map(|row| {
                        SwapRow::new(row.presence, label_variants)
                            .key(row.key)
                            .label(row.item)
                    })),
            )
            .child(
                ChevronDownIcon::new().look(
                    Look::new()
                        .mr_neg_1()
                        .transition(Moves::MOVE, 200, Curve::OutStrong)
                        .group_data("button", "aria-expanded", |look| look.rotate(180.0)),
                ),
            )
    }
}

struct SwapRow {
    key: Key,
    label: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            label: "",
            presence,
            motion,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(label)
            .carried(presence)
    }
}
