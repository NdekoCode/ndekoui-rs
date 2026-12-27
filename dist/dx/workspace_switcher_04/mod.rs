use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronsUpDownIcon;

use crate::components::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::button::ButtonVariant;
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};
use crate::components::input::Input;
use crate::components::workspace_switcher_04::parts::workspace::{SWITCH_CHEVRON, SWITCH_TRIGGER};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Environment {
    Production,
    Staging,
    Preview,
}

impl Environment {
    const ALL: [Self; 3] = [Self::Production, Self::Staging, Self::Preview];

    fn parse(value: &str) -> Self {
        match value {
            "Production" => Self::Production,
            "Staging" => Self::Staging,
            _ => Self::Preview,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Production => "Production",
            Self::Staging => "Staging",
            Self::Preview => "Preview",
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Self::Production => "Real customers, real orders",
            Self::Staging => "A copy that changes every night",
            Self::Preview => "Made for the branch price-tags",
        }
    }

    fn dot(self) -> &'static str {
        match self {
            Self::Production => "bg-destructive",
            Self::Staging => "bg-warning",
            Self::Preview => "bg-info",
        }
    }
}

const DOT: &str = "size-2 shrink-0 rounded-full transition-colors duration-150";

const GUARD_WORD: &str = "production";

const NOTE: &str =
    "flex items-start gap-2 rounded-lg px-3 py-2.5 text-xs transition-colors duration-200";

fn note_look_of(environment: Environment) -> &'static str {
    if environment == Environment::Production {
        return "bg-destructive/10 text-destructive-ink";
    }
    "bg-foreground/[0.03] text-muted-foreground"
}

fn note_of(environment: Environment) -> &'static str {
    if environment == Environment::Production {
        return "Every change reaches customers at once.";
    }
    "You can try anything here, customers see nothing."
}

fn is_guard_word(text: &str) -> bool {
    let typed = text.trim().to_lowercase();
    typed == GUARD_WORD
}

#[component]
fn GuardDialog(is_asking: Signal<bool>, on_confirm: EventHandler<()>) -> Element {
    let mut is_asking = is_asking;
    let mut typed = use_signal(String::new);
    let is_ready = is_guard_word(&typed.read());
    let confirm = move || {
        typed.set(String::new());
        on_confirm.call(());
    };
    let mut confirm_with_enter = confirm;
    let mut confirm_with_press = confirm;
    rsx! {
        AlertDialog {
            open: is_asking(),
            on_open_change: move |next: bool| {
                is_asking.set(next);
                typed.set(String::new());
            },
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { "Open production" }
                    AlertDialogDescription { "What you change there reaches real customers. Type production to go on." }
                }
                Input {
                    aria_label: "Type production",
                    placeholder: GUARD_WORD,
                    autocomplete: "off",
                    value: typed(),
                    on_value_change: move |text: String| typed.set(text),
                    onkeydown: move |event: KeyboardEvent| {
                        let wants_to_go = event.key() == Key::Enter;
                        if wants_to_go && is_ready {
                            confirm_with_enter();
                        }
                    },
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Stay here" }
                    AlertDialogAction {
                        variant: ButtonVariant::Destructive,
                        disabled: !is_ready,
                        onclick: move |_| confirm_with_press(),
                        "Open production"
                    }
                }
            }
        }
    }
}

#[component]
pub fn WorkspaceSwitcher04() -> Element {
    let mut environment = use_signal(|| Environment::Staging);
    let mut is_asking = use_signal(|| false);
    let current = environment();
    let choose = move |value: String| {
        let next = Environment::parse(&value);
        let needs_guard = next == Environment::Production && next != environment();
        if needs_guard {
            is_asking.set(true);
            return;
        }
        environment.set(next);
    };
    let confirm = move |()| {
        environment.set(Environment::Production);
        is_asking.set(false);
    };
    rsx! {
        div { class: "flex w-full max-w-72 flex-col gap-2",
            DropdownMenu {
                DropdownMenuTrigger { class: SWITCH_TRIGGER,
                    span { class: cn(&[DOT, current.dot(), "mx-1"]) }
                    span { class: "flex min-w-0 flex-1 flex-col",
                        span { class: "truncate text-[13px] font-medium", "{current.label()}" }
                        span { class: "text-muted-foreground truncate text-xs", "Online store" }
                    }
                    ChevronsUpDownIcon { class: SWITCH_CHEVRON }
                }
                DropdownMenuContent { class: "w-72",
                    DropdownMenuLabel { "Environment" }
                    DropdownMenuRadioGroup { value: current.label(), on_value_change: choose,
                        for option in Environment::ALL {
                            DropdownMenuRadioItem { key: "{option.label()}", value: option.label(), close_on_click: true, class: "h-11",
                                span { class: cn(&[DOT, option.dot()]) }
                                span { class: "flex min-w-0 flex-1 flex-col",
                                    span { class: "truncate font-medium", "{option.label()}" }
                                    span { class: "text-muted-foreground truncate text-xs", "{option.hint()}" }
                                }
                            }
                        }
                    }
                }
            }
            p { role: "status", class: cn(&[NOTE, note_look_of(current)]), "{note_of(current)}" }
            GuardDialog { is_asking, on_confirm: confirm }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
