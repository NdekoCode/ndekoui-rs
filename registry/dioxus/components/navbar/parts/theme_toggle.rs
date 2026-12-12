use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MoonIcon, SunIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

/// The colour scheme the toggle picks.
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

/// The icon of one theme, popping in and out as the theme changes.
#[component]
fn ThemeRow(presence: PresenceRow, motion: PresenceMotion, theme: Theme) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if theme == Theme::Dark {
                MoonIcon {}
            } else {
                SunIcon {}
            }
        }
    }
}

/// A button that switches between light and dark, its sun and moon
/// swapping with a pop.
#[component]
pub fn ThemeToggle() -> Element {
    let mut theme = use_signal(|| Theme::Light);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = icon_variants_of(should_reduce_motion());
    let swap = use_swap(&theme(), |theme: &Theme| *theme);
    let swap_rows = swap.rows();
    let label = switch_label_of(theme());
    let toggle_theme = move |_| {
        let next_theme = opposite_of(theme());
        theme.set(next_theme);
    };
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Icon,
            aria_label: label,
            onclick: toggle_theme,
            class: "text-muted-foreground",
            span { class: "relative flex",
                for row in swap_rows {
                    ThemeRow {
                        key: "{name_of(row.key)}",
                        presence: row.presence,
                        motion: icon_variants,
                        theme: row.item,
                    }
                }
            }
        }
    }
}
