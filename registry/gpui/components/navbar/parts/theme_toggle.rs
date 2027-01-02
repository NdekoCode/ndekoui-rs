use ndekoui_gpui::icons::{MoonIcon, SunIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const EXIT_TRANSITION: Transition = Transition::tween(0.1, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Theme {
    Light,
    Dark,
}

fn icon_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ICON_VARIANTS
}

fn opposite_of(theme: Theme) -> Theme {
    if theme == Theme::Dark {
        return Theme::Light;
    }
    Theme::Dark
}

fn name_of(theme: Theme) -> &'static str {
    match theme {
        Theme::Light => "light",
        Theme::Dark => "dark",
    }
}

fn switch_label_of(theme: Theme) -> String {
    let next_theme = opposite_of(theme);
    format!("Switch to {} mode", name_of(next_theme))
}

struct ThemeRow {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    theme: Theme,
}

component!(ThemeRow);

impl ThemeRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion, theme: Theme) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            theme,
        }
    }
}

impl RenderOnce for ThemeRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            theme,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .map(|parent| {
                if theme == Theme::Dark {
                    return parent.child(MoonIcon::new());
                }
                parent.child(SunIcon::new())
            })
            .carried(presence)
    }
}

pub struct ThemeToggle {
    key: Key,
}

component!(ThemeToggle);
ndekoui_gpui::default_new!(ThemeToggle);

#[allow(dead_code)]
impl ThemeToggle {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ThemeToggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = use_signal(window, cx, || Theme::Light);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_variants = icon_variants_of(should_reduce_motion());
        let swap = use_swap(window, cx, &shown(), |theme: &Theme| *theme);
        let swap_rows = swap.rows();
        let label = switch_label_of(shown());
        let toggle_theme = move |_| {
            let next_theme = opposite_of(shown());
            shown.set(next_theme);
        };
        Button::new()
            .look(Look::new().text_color(theme().muted_foreground))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Icon)
            .aria_label(label)
            .on_click(toggle_theme)
            .child(
                div()
                    .look(Look::new().relative().flex())
                    .children(swap_rows.into_iter().map(|row| {
                        ThemeRow::new(row.presence, icon_variants, row.item).key(name_of(row.key))
                    })),
            )
    }
}
