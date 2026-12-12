use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{MoonIcon, SunIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn theme_icon_of(theme: Theme) -> AnyView {
    if theme == Theme::Dark {
        return view! { <MoonIcon /> }.into_any();
    }
    view! { <SunIcon /> }.into_any()
}

/// The icon of one theme, popping in and out as the theme changes.
#[component]
fn ThemeRow(presence: PresenceRow, motion: Signal<PresenceMotion>, theme: Theme) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {theme_icon_of(theme)}
        </span>
    }
}

/// A button that switches between light and dark, its sun and moon
/// swapping with a pop.
#[component]
pub fn ThemeToggle() -> impl IntoView {
    let theme = RwSignal::new(Theme::Light);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = Signal::derive(move || icon_variants_of(should_reduce_motion.get()));
    let swap = use_swap(theme, |theme: &Theme| *theme);
    let label = move || switch_label_of(theme.get());
    let toggle_theme = move |_: ev::MouseEvent| {
        let next_theme = opposite_of(theme.get_untracked());
        theme.set(next_theme);
    };
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Icon
            attr:aria-label=label
            on_click=toggle_theme
            class="text-muted-foreground"
        >
            <span class="relative flex">
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <ThemeRow presence=row.presence motion=icon_variants theme=row.item />
                </For>
            </span>
        </Button>
    }
}
