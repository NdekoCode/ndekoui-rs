use gpui::Role;
use ndekoui_gpui::icons::{MinusIcon, PlusIcon, Volume1Icon, Volume2Icon, VolumeIcon, VolumeXIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const MIN_VOLUME: i32 = 0;

const MAX_VOLUME: i32 = 6;

const INITIAL_VOLUME: i32 = 3;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ICON_VARIANTS: PresenceMotion = PresenceMotion {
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

fn icon_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ICON_VARIANTS
}

fn volume_glyph_of(volume: i32) -> &'static str {
    if volume == MIN_VOLUME {
        return "muted";
    }
    if volume < 3 {
        return "low";
    }
    if volume < 5 {
        return "medium";
    }
    "high"
}

fn volume_glyph_icon(key: &str) -> AnyElement {
    match key {
        "muted" => VolumeXIcon::new()
            .look(Look::new().opacity(0.6))
            .into_any_element(),
        "low" => VolumeIcon::new()
            .look(Look::new().opacity(0.6))
            .into_any_element(),
        "medium" => Volume1Icon::new()
            .look(Look::new().opacity(0.6))
            .into_any_element(),
        _ => Volume2Icon::new()
            .look(Look::new().opacity(0.6))
            .into_any_element(),
    }
}

pub struct Button29 {
    key: Key,
}

component!(Button29);
ndekoui_gpui::default_new!(Button29);

#[allow(dead_code)]
impl Button29 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button29 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let volume = use_signal(window, cx, || INITIAL_VOLUME);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_variants = icon_variants_of(should_reduce_motion());
        let glyph = volume_glyph_of(volume());
        let is_muted = volume() == MIN_VOLUME;
        let is_at_max = volume() == MAX_VOLUME;
        let swap = use_swap(window, cx, &glyph, |glyph: &&'static str| *glyph);
        let swap_rows = swap.rows();
        let volume_value = f64::from(volume());
        let decrease_volume = {
            let volume = volume.clone();
            move |_| {
                volume.with_mut(|current| {
                    let lower = *current - 1;
                    *current = MIN_VOLUME.max(lower);
                });
            }
        };
        let increase_volume = {
            let volume = volume.clone();
            move |_| {
                volume.with_mut(|current| {
                    let higher = *current + 1;
                    *current = MAX_VOLUME.min(higher);
                });
            }
        };
        div()
            .look(Look::new().flex().items_center())
            .role(Role::Group)
            .child(div().look(Look::new().sr_only()).child("Volume control"))
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .aria_label("Decrease volume")
                    .on_click(decrease_volume)
                    .disabled(is_muted)
                    .focusable_when_disabled(true)
                    .child(MinusIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(div().look(Look::new().relative().flex()).children(
                        swap_rows.into_iter().map(|row| {
                            SwapRow::new(row.presence, icon_variants)
                                .key(row.key)
                                .glyph(row.item)
                        }),
                    ))
                    .child(
                        div()
                            .look(Look::new().flex())
                            .data("aria-hidden", true)
                            .child(MotionNumber::new().value(volume_value)),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(format!("Current volume is {}", volume())),
                    ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .aria_label("Increase volume")
                    .on_click(increase_volume)
                    .disabled(is_at_max)
                    .focusable_when_disabled(true)
                    .child(PlusIcon::new()),
            )
    }
}

struct SwapRow {
    key: Key,
    glyph: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            glyph: "",
            presence,
            motion,
        }
    }

    pub fn glyph(mut self, glyph: &'static str) -> Self {
        self.glyph = glyph;
        self
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            glyph,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(volume_glyph_icon(glyph))
            .carried(presence)
    }
}
