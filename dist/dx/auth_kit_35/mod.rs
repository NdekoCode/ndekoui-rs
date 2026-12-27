use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    CircleCheckIcon, CreditCardIcon, FolderIcon, Icon, KeyIcon, TriangleAlertIcon, UsersIcon,
};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_35::parts::account_kit::{
    AccountPanel, ENTER, ICON_TILE, PANEL_FOOT, RowText, glyph,
};
use crate::components::use_timeouts::use_timeouts;
use crate::components::button::{Button, ButtonVariant};
use crate::components::field::{Field, FieldLabel};
use crate::components::input::Input;
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

const DELETE_MS: u64 = 1200;

const PHRASE: &str = "delete my account";

const HEIRS: [&str; 3] = ["Oskar Lindqvist-Moreau", "Priya Sandhill", "Tomas Reyle"];

#[derive(Clone, Copy)]
struct Loss {
    icon: Icon,
    title: &'static str,
    line: &'static str,
}

const LOSSES: [Loss; 3] = [
    Loss {
        icon: FolderIcon,
        title: "12 private projects",
        line: "Shared projects stay with their organisation",
    },
    Loss {
        icon: KeyIcon,
        title: "3 passkeys and 2 API keys",
        line: "Anything that uses these keys stops working",
    },
    Loss {
        icon: CreditCardIcon,
        title: "Your personal plan",
        line: "It ends today and nothing more is charged",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Editing,
    Deleting,
    Scheduled,
}

fn is_confirmed(typed: &str) -> bool {
    typed.trim().eq_ignore_ascii_case(PHRASE)
}

fn heir_items() -> Vec<ItemLabel> {
    HEIRS
        .iter()
        .map(|name| ItemLabel::new(*name, *name))
        .collect()
}

fn morph_of(phase: Phase) -> MorphState {
    if phase == Phase::Deleting {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn delete_labels() -> MorphLabels {
    MorphLabels::new("Delete account", "Deleting", "Deleted")
}

fn hint_of(heir: Option<&str>, is_typed: bool) -> &'static str {
    if heir.is_none() {
        return "Hand over Fernhollow first";
    }
    if !is_typed {
        return "Type the phrase to go on";
    }
    "You can change your mind for 14 days"
}

#[component]
fn OwnershipBlock(heir: Option<String>, on_transfer: EventHandler<String>) -> Element {
    let mut picked = use_signal(|| None::<String>);
    let has_picked = picked.read().is_some();
    let transfer = move |_: MouseEvent| {
        let chosen = picked.peek().clone();
        if let Some(name) = chosen {
            on_transfer.call(name);
        }
    };
    if let Some(name) = heir {
        return rsx! {
            p { role: "status", class: cn(&["bg-success/10 text-success-foreground mx-4 flex items-center gap-2 rounded-lg p-3 text-pretty sm:mx-5", ENTER]),
                CircleCheckIcon { class: "size-4 shrink-0" }
                "{name} now owns Fernhollow"
            }
        };
    }
    rsx! {
        div { class: "bg-warning/10 mx-4 flex flex-col gap-3 rounded-lg p-3 sm:mx-5",
            p { class: "text-warning-foreground flex items-start gap-2 text-pretty",
                TriangleAlertIcon { class: "mt-px size-4 shrink-0" }
                "You are the only owner of Fernhollow. Choose who takes over its 14 members."
            }
            div { class: "flex flex-wrap gap-2",
                div { class: "min-w-0 flex-1 basis-48",
                    Select {
                        items: heir_items(),
                        value: picked(),
                        on_value_change: move |name: Option<String>| picked.set(name),
                        SelectTrigger { aria_label: "New owner", class: "data-placeholder:text-muted-foreground w-full",
                            SelectValue { placeholder: "New owner" }
                        }
                        SelectContent {
                            for name in HEIRS {
                                SelectItem { key: "{name}", value: name, "{name}" }
                            }
                        }
                    }
                }
                Button { variant: ButtonVariant::Secondary, disabled: !has_picked, onclick: transfer, "Hand over" }
            }
        }
    }
}

#[component]
pub fn AuthKit35() -> Element {
    let mut heir = use_signal(|| None::<String>);
    let mut typed = use_signal(String::new);
    let mut phase = use_signal(|| Phase::Editing);
    let timeouts = use_timeouts();
    let is_typed = is_confirmed(&typed.read());
    let hint = hint_of(heir().as_deref(), is_typed);
    let is_blocked = heir.read().is_none() || !is_typed;
    let delete = move |_: MouseEvent| {
        phase.set(Phase::Deleting);
        timeouts.schedule(move || phase.set(Phase::Scheduled), DELETE_MS);
    };
    let keep = move |_: MouseEvent| {
        typed.set(String::new());
        phase.set(Phase::Editing);
        toast::success("Your account stays", ToastOptions::new());
    };

    if phase() == Phase::Scheduled {
        return rsx! {
            AccountPanel {
                class: "max-w-xl",
                title: "Your account will be deleted on 6 January",
                line: "Until then nothing is lost. After that, nobody can bring it back.",
                div { role: "status", class: cn(&["flex flex-wrap items-center justify-between gap-3 px-4 pt-2 pb-5 sm:px-5", ENTER]),
                    p { class: "text-muted-foreground max-w-72 text-pretty",
                        "We sent a reminder to ines@fernhollow.example with a link to stop this."
                    }
                    Button { onclick: keep, "Keep my account" }
                }
            }
        };
    }

    rsx! {
        AccountPanel {
            class: "max-w-xl",
            title: "Delete your account",
            line: "You have 14 days to change your mind, then this is lost",
            ul { class: "flex flex-col gap-3 px-4 pt-1 pb-5 sm:px-5",
                for loss in LOSSES {
                    li { key: "{loss.title}", class: "flex items-center gap-3",
                        span { class: ICON_TILE, {glyph(loss.icon, "size-4")} }
                        RowText { title: loss.title, line: loss.line }
                    }
                }
            }
            OwnershipBlock {
                heir: heir(),
                on_transfer: move |name: String| heir.set(Some(name)),
            }
            div { class: "px-4 py-5 sm:px-5",
                Field { class: "gap-1.5",
                    FieldLabel {
                        span { class: "text-muted-foreground font-normal",
                            "Type "
                            span { class: "text-foreground font-medium", "{PHRASE}" }
                            " to confirm"
                        }
                    }
                    Input {
                        autocomplete: "off",
                        "spellcheck": "false",
                        value: typed(),
                        on_value_change: move |value: String| typed.set(value),
                    }
                }
            }
            div { class: PANEL_FOOT,
                span { "aria-live": "polite", class: "flex items-center gap-1.5",
                    if heir.read().is_none() {
                        UsersIcon { class: "size-3.5" }
                    }
                    "{hint}"
                }
                MorphButton {
                    state: morph_of(phase()),
                    labels: delete_labels(),
                    variant: ButtonVariant::Destructive,
                    disabled: is_blocked,
                    onclick: delete,
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
