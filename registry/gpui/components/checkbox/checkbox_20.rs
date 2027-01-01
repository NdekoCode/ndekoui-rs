use ndekoui_gpui::checkbox::Checkbox as CheckboxPrimitive;
use ndekoui_gpui::icons::{MoonIcon, SunIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ICON_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const ICON_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ICON_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: ICON_HIDDEN,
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

fn icon_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ICON_VARIANTS
}

fn theme_glyph_of(is_dark: bool) -> AnyElement {
    if is_dark {
        return MoonIcon::new().into_any_element();
    }
    SunIcon::new().into_any_element()
}

pub struct Checkbox20 {
    key: Key,
}

component!(Checkbox20);
ndekoui_gpui::default_new!(Checkbox20);

#[allow(dead_code)]
impl Checkbox20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox20 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_dark = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_motion = icon_variants_of(should_reduce_motion());
        let swap = use_swap(window, cx, &is_dark(), |is_dark: &bool| *is_dark);
        let swap_rows = swap.rows();
        let theme_checkbox = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
        let change_theme = {
            let is_dark = is_dark.clone();
            move |next: bool| is_dark.set(next)
        };
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_size(px(13.0))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Dark mode"),
            )
            .child(
                CheckboxPrimitive::new()
                    .look(theme_checkbox)
                    .checked(is_dark())
                    .on_checked_change(change_theme)
                    .children(swap_rows.into_iter().map(|row| {
                        GlyphRow::new(row.presence, icon_motion)
                            .key(row.key.to_string())
                            .is_dark(row.item)
                    })),
            )
    }
}

struct GlyphRow {
    key: Key,
    is_dark: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(GlyphRow);

impl GlyphRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_dark: false,
            presence,
            motion,
        }
    }

    pub fn is_dark(mut self, is_dark: bool) -> Self {
        self.is_dark = is_dark;
        self
    }
}

impl RenderOnce for GlyphRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_dark,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(theme_glyph_of(is_dark))
            .carried(presence)
    }
}
