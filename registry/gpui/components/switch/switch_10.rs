use ndekoui_gpui::icons::{MoonIcon, SunIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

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

fn theme_glyph_of(is_dark: bool) -> &'static str {
    if is_dark {
        return "dark";
    }
    "light"
}

fn theme_glyph_icon(key: &str) -> AnyElement {
    match key {
        "dark" => MoonIcon::new().into_any_element(),
        _ => SunIcon::new().into_any_element(),
    }
}

pub struct Switch10 {
    key: Key,
}

component!(Switch10);
ndekoui_gpui::default_new!(Switch10);

#[allow(dead_code)]
impl Switch10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Switch10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_dark = use_signal(window, cx, || false);
        let id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_variants = icon_variants_of(should_reduce_motion());
        let glyph = theme_glyph_of(is_dark());
        let swap = use_swap(window, cx, &glyph, |glyph: &&'static str| *glyph);
        let swap_rows = swap.rows();
        let checked = is_dark();
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(
                Switch::new()
                    .id(id.clone())
                    .checked(checked)
                    .on_checked_change(move |value: bool| is_dark.set(value)),
            )
            .child(
                Label::new()
                    .look(Look::new().relative())
                    .r#for(id)
                    .child(div().look(Look::new().sr_only()).child("Dark mode"))
                    .children(swap_rows.into_iter().map(|row| {
                        SwapRow::new(row.presence, icon_variants)
                            .key(row.key)
                            .glyph(row.item)
                    })),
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
            .child(theme_glyph_icon(glyph))
            .carried(presence)
    }
}
