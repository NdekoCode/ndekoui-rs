use ndekoui_gpui::icons::{Icon, MonitorIcon, MoonIcon, SunIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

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

pub struct Dropdown15 {
    key: Key,
}

component!(Dropdown15);
ndekoui_gpui::default_new!(Dropdown15);

#[allow(dead_code)]
impl Dropdown15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme: Signal<Theme> = use_signal(window, cx, || Theme::System);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_variants = icon_variants_of(should_reduce_motion());
        let selected_option = theme_option_of(theme());
        let swap = use_swap(window, cx, &theme(), |&theme: &Theme| {
            let selected_option = theme_option_of(theme);
            selected_option.value
        });
        let swap_rows = swap.rows();
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
        let value = theme_text(theme());
        let select_theme = move |next_theme: Theme| theme.set(next_theme);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .aria_label(format!("Change theme, currently {}", selected_option.label))
                    .children(swap_rows.into_iter().map(|row| {
                        SwapRow::new(row.item, row.presence, icon_variants).key(theme_text(row.key))
                    })),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().min_w(rems(9.0)))
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(value)
                            .on_value_change(move |value: String| {
                                if let Some(next_theme) = theme_from_text(&value) {
                                    select_theme(next_theme)
                                }
                            })
                            .children(THEME_OPTIONS.iter().map(|option| {
                                DropdownMenuRadioItem::new()
                                    .key(theme_text(option.value))
                                    .value(theme_text(option.value))
                                    .close_on_click(true)
                                    .child((option.icon).draw().into_any_element())
                                    .child(option.label)
                            })),
                    ),
            )
    }
}

struct SwapRow {
    key: Key,
    theme: Theme,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(theme: Theme, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            theme,
            presence,
            motion,
        }
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            theme,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let selected_option = theme_option_of(theme);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child((selected_option.icon).draw().into_any_element())
            .carried(presence)
    }
}
