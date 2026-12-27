use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    BellIcon, CheckIcon, FileTextIcon, FingerprintIcon, Icon, LoaderCircleIcon, MailIcon,
    ShieldCheckIcon, SmartphoneIcon,
};

use crate::components::auth_kit_47::parts::account_kit::{
    AccountPanel, ENTER, ICON_TILE, ROW, RowText, glyph,
};
use crate::components::use_timeouts::use_timeouts;
use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};

const TURN_ON_MS: u64 = 900;

const GROUP_LABEL: &str = "text-muted-foreground px-4 pt-3 pb-1 text-xs font-medium sm:px-5";

#[derive(Clone, Copy)]
struct Protection {
    icon: Icon,
    title: &'static str,
    benefit: &'static str,
    state: &'static str,
    action: &'static str,
}

const PROTECTIONS: [Protection; 5] = [
    Protection {
        icon: SmartphoneIcon,
        title: "Two-factor sign in",
        benefit: "A stolen password is not enough to get in",
        state: "Codes from your authenticator app",
        action: "Turn on",
    },
    Protection {
        icon: FileTextIcon,
        title: "Recovery codes",
        benefit: "A way back in if you lose your phone",
        state: "10 codes left, created today",
        action: "Create",
    },
    Protection {
        icon: FingerprintIcon,
        title: "Passkey",
        benefit: "Sign in with your finger, nothing to type or leak",
        state: "Work laptop",
        action: "Add",
    },
    Protection {
        icon: MailIcon,
        title: "Recovery email",
        benefit: "Where we write if your main address is lost",
        state: "ines.valcourt@postbox.example",
        action: "Add",
    },
    Protection {
        icon: BellIcon,
        title: "Sign in alerts",
        benefit: "An email when a new device signs in",
        state: "Sent to your main email",
        action: "Turn on",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Power {
    Off,
    Starting,
    On,
}

type Powers = [Power; PROTECTIONS.len()];

const FIRST_POWERS: Powers = [Power::Off, Power::Off, Power::On, Power::On, Power::Off];

fn missing_of(powers: &Powers) -> Vec<usize> {
    let mut indexes: Vec<usize> = (0..powers.len()).collect();
    indexes.retain(|index| powers[*index] != Power::On);
    indexes
}

fn active_of(powers: &Powers) -> Vec<usize> {
    let mut indexes: Vec<usize> = (0..powers.len()).collect();
    indexes.retain(|index| powers[*index] == Power::On);
    indexes
}

fn summary_of(missing: usize) -> String {
    if missing == 0 {
        return "Every protection is on".to_string();
    }
    count_of(missing, "protection is off", Some("protections are off"))
}

fn action_variant_of(is_first: bool) -> ButtonVariant {
    if is_first {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

#[component]
fn MissingRow(index: usize, power: Power, is_first: bool, on_start: EventHandler<()>) -> Element {
    let protection = PROTECTIONS[index];
    let is_starting = power == Power::Starting;
    rsx! {
        li { class: cn(&[ROW, ENTER]),
            span { class: ICON_TILE, {glyph(protection.icon, "size-4")} }
            RowText { title: protection.title, line: protection.benefit }
            Button {
                variant: action_variant_of(is_first),
                size: ButtonSize::Sm,
                class: "rounded-md",
                disabled: is_starting,
                aria_label: "{protection.action} {protection.title}",
                onclick: move |_| on_start.call(()),
                if is_starting {
                    LoaderCircleIcon { class: "size-3.5 animate-spin" }
                }
                "{protection.action}"
            }
        }
    }
}

#[component]
fn ActiveRow(index: usize, on_stop: EventHandler<()>) -> Element {
    let protection = PROTECTIONS[index];
    rsx! {
        li { class: cn(&[ROW, ENTER]),
            span { class: "bg-success/15 text-success-foreground flex size-8 shrink-0 items-center justify-center rounded-lg",
                CheckIcon { class: "size-4" }
            }
            RowText { title: protection.title, line: protection.state }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                class: "text-muted-foreground",
                aria_label: "Turn off {protection.title}",
                onclick: move |_| on_stop.call(()),
                "Turn off"
            }
        }
    }
}

#[component]
pub fn AuthKit47() -> Element {
    let mut powers = use_signal(|| FIRST_POWERS);
    let timeouts = use_timeouts();
    let current = powers();
    let missing = missing_of(&current);
    let active = active_of(&current);
    let missing_count = missing.len();
    let has_active = !active.is_empty();
    let start = move |index: usize| {
        powers.write()[index] = Power::Starting;
        timeouts.schedule(move || powers.write()[index] = Power::On, TURN_ON_MS);
    };

    rsx! {
        AccountPanel {
            class: "max-w-xl",
            title: "Account security",
            line: summary_of(missing_count),
            if missing_count == 0 {
                p { role: "status", class: cn(&["bg-success/10 text-success-foreground mx-4 mb-1 flex items-center gap-2 rounded-lg p-3 text-pretty sm:mx-5", ENTER]),
                    ShieldCheckIcon { class: "size-4 shrink-0" }
                    "Nothing left to do. We write to you if that changes."
                }
            } else {
                h3 { class: GROUP_LABEL, "To turn on, the most useful first" }
                ul { class: "hairline-divide-y divide-border flex flex-col",
                    for (position, index) in missing.into_iter().enumerate() {
                        MissingRow {
                            key: "{index}",
                            index,
                            power: current[index],
                            is_first: position == 0,
                            on_start: {
                                let mut start = start;
                                move |_: ()| start(index)
                            },
                        }
                    }
                }
            }
            if has_active {
                h3 { class: GROUP_LABEL, "On" }
                ul { class: "hairline-divide-y divide-border flex flex-col pb-1",
                    for index in active {
                        ActiveRow {
                            key: "{index}",
                            index,
                            on_stop: move |_: ()| powers.write()[index] = Power::Off,
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
