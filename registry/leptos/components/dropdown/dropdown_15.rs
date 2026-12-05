use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{Icon, IconProps, MonitorIcon, MoonIcon, SunIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Theme {
    Light,
    Dark,
    System,
}

struct ThemeOption {
    value: Theme,
    label: &'static str,
    icon: Icon,
}

const THEME_OPTIONS: &[ThemeOption] = &[
    ThemeOption {
        value: Theme::Light,
        label: "Light",
        icon: SunIcon,
    },
    ThemeOption {
        value: Theme::Dark,
        label: "Dark",
        icon: MoonIcon,
    },
    ThemeOption {
        value: Theme::System,
        label: "System",
        icon: MonitorIcon,
    },
];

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

fn theme_option_of(theme: Theme) -> &'static ThemeOption {
    let option = THEME_OPTIONS
        .iter()
        .find(|candidate| candidate.value == theme);
    if let Some(option) = option {
        return option;
    }
    &THEME_OPTIONS[0]
}

fn theme_text(theme: Theme) -> &'static str {
    match theme {
        Theme::Light => "light",
        Theme::Dark => "dark",
        Theme::System => "system",
    }
}

fn theme_from_text(text: &str) -> Option<Theme> {
    match text {
        "light" => Some(Theme::Light),
        "dark" => Some(Theme::Dark),
        "system" => Some(Theme::System),
        _ => None,
    }
}

fn option_of(option: &'static ThemeOption) -> impl IntoView + use<> {
    let value = theme_text(option.value);
    let glyph = (option.icon)(IconProps::builder().build());
    let text = option.label;
    view! {
        <DropdownMenuRadioItem value=value close_on_click=true>
            {glyph}
            {text}
        </DropdownMenuRadioItem>
    }
}

/// Picks a theme and swaps the icon of its trigger.
#[component]
pub fn Dropdown15() -> impl IntoView {
    let theme: RwSignal<Theme> = RwSignal::new(Theme::System);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = move || icon_variants_of(should_reduce_motion.get());
    let selected_option = move || theme_option_of(theme.get());
    let swap = use_swap(Signal::derive(move || theme.get()), |&theme: &Theme| {
        let selected_option = theme_option_of(theme);
        selected_option.value
    });
    let swap_motion = Signal::derive(icon_variants);
    let theme_options = move || {
        let theme_options = THEME_OPTIONS.iter().map(option_of);
        theme_options.collect_view()
    };
    let class = cn(&[&button_variants(ButtonVariant::Outline, ButtonSize::Icon)]);
    let value = Signal::derive(move || theme_text(theme.get()).to_string());
    let select_theme = move |next_theme: Theme| theme.set(next_theme);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger
                class=class
                attr:aria-label=move || format!("Change theme, currently {}", selected_option().label)
            >
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <SwapRow theme=row.item presence=row.presence motion=swap_motion />
                </For>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="min-w-36">
                <DropdownMenuRadioGroup
                    value=value
                    on_value_change=move |value: String| if let Some(next_theme) = theme_from_text(&value) { select_theme(next_theme) }
                >
                    {theme_options}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(theme: Theme, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let selected_option = theme_option_of(theme);
    let glyph = (selected_option.icon)(IconProps::builder().build());
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>{glyph}</span>
    }
}
