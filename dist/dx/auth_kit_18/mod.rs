use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowLeftRightIcon, BoxIcon, CheckIcon, ChevronsUpDownIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::auth_kit_18::parts::done_step::DoneStep;
use crate::components::auth_kit_18::parts::step_action::StepAction;
use crate::components::auth_kit_18::parts::timing::use_after;
use crate::components::recipes::FOCUS_RING;
use crate::components::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::avatar::Avatar;
use crate::components::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};
use crate::components::label::Label;
use crate::components::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::switch::Switch;

const WORK_MS: u64 = 1000;

const APP: &str = "Tidewater Reports";

const ACCOUNTS: [&str; 2] = ["mireille@fernhollow.example", "mireille@postbox.example"];

const ACCOUNT_TRIGGER: &str = "bg-foreground/[0.03] hover:bg-foreground/[0.06] flex w-full items-center gap-3 rounded-lg px-3 py-2 text-start transition-colors duration-150";

const SCOPE_ROW: &str = "flex items-start gap-3 px-3 py-3";

struct Scope {
    title: &'static str,
    detail: &'static str,
    is_required: bool,
}

const SCOPES: [Scope; 4] = [
    Scope {
        title: "Read your name and email",
        detail: "To show who made a report",
        is_required: true,
    },
    Scope {
        title: "Read your projects",
        detail: "Titles, dates and the people in them",
        is_required: true,
    },
    Scope {
        title: "Read your files",
        detail: "Only in the projects above",
        is_required: false,
    },
    Scope {
        title: "Post comments as you",
        detail: "A small label shows they come from the app",
        is_required: false,
    },
];

const FIRST_CHOICES: [bool; 4] = [true, true, true, false];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Consent,
    Allowed,
    Refused,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Consent => "consent",
        Step::Allowed => "allowed",
        Step::Refused => "refused",
    }
}

fn granted_line_of(choices: [bool; 4]) -> String {
    let count = choices.iter().filter(|is_on| **is_on).count();
    format!(
        "{APP} has {count} of the {} permissions it asked for.",
        SCOPES.len()
    )
}

#[component]
fn ScopeRow(index: usize, is_on: bool, on_change: EventHandler<(usize, bool)>) -> Element {
    let switch_id = use_id();
    let scope = &SCOPES[index];
    rsx! {
        li { class: SCOPE_ROW,
            div { class: "flex min-w-0 flex-1 flex-col",
                if scope.is_required {
                    span { class: "text-[13px] font-medium", "{scope.title}" }
                } else {
                    Label { r#for: "{switch_id}", class: "text-[13px] font-medium", "{scope.title}" }
                }
                span { class: "text-muted-foreground text-xs text-pretty", "{scope.detail}" }
            }
            if scope.is_required {
                span { class: "text-muted-foreground flex shrink-0 items-center gap-1 pt-0.5 text-xs",
                    CheckIcon { class: "size-3.5" }
                    "Needed"
                }
            } else {
                Switch {
                    id: switch_id.clone(),
                    checked: is_on,
                    on_checked_change: move |next: bool| on_change.call((index, next)),
                }
            }
        }
    }
}

#[component]
fn AccountMenu(account: String, on_change: EventHandler<String>) -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: cn(&[ACCOUNT_TRIGGER, FOCUS_RING]),
                Avatar { seed: account.clone(), class: "size-7" }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "text-muted-foreground text-xs", "Sharing from" }
                    span { class: "truncate text-[13px] font-medium", "{account}" }
                }
                ChevronsUpDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            }
            DropdownMenuContent { class: "w-(--anchor-width)",
                DropdownMenuRadioGroup {
                    value: account.clone(),
                    on_value_change: move |next: String| on_change.call(next),
                    for option in ACCOUNTS {
                        DropdownMenuRadioItem { key: "{option}", value: option, close_on_click: true,
                            span { class: "truncate", "{option}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AuthKit18() -> Element {
    let mut step = use_signal(|| Step::Consent);
    let mut is_working = use_signal(|| false);
    let mut account = use_signal(|| ACCOUNTS[0].to_string());
    let mut choices = use_signal(|| FIRST_CHOICES);
    let finish = move || {
        is_working.set(false);
        step.set(Step::Allowed);
    };
    use_after(move || *is_working.read(), WORK_MS, finish);

    let change_scope = move |(index, is_on): (usize, bool)| {
        choices.write()[index] = is_on;
    };
    let allow = move |event: FormEvent| {
        event.prevent_default();
        is_working.set(true);
    };
    let refuse = move |_: ()| step.set(Step::Refused);
    let start_over = move |_: ()| {
        choices.set(FIRST_CHOICES);
        step.set(Step::Consent);
    };

    let current = step();
    let shown_step = match current {
        Step::Consent => rsx! {
            AuthHead {
                mark: rsx! {
                    span { "aria-hidden": "true", class: "flex items-center gap-3",
                        CompanyMark { seed: APP, size: CompanyMarkSize::Lg }
                        ArrowLeftRightIcon { class: "text-muted-foreground size-4" }
                        AuthMark {
                            BoxIcon {}
                        }
                    }
                },
                title: "{APP} wants to use your Halden account",
                "Made by Tidewater, outside Halden."
            }
            AccountMenu {
                account: account(),
                on_change: move |next: String| account.set(next),
            }
            ul {
                "aria-label": "Permissions",
                class: "hairline-ring ring-border divide-border divide-y rounded-lg",
                for (index , is_on) in choices().into_iter().enumerate() {
                    ScopeRow {
                        key: "{index}",
                        index,
                        is_on,
                        on_change: change_scope,
                    }
                }
            }
            form { onsubmit: allow, class: "flex flex-col gap-2",
                SubmitButton {
                    label: "Allow access",
                    working_label: "Connecting",
                    is_working: is_working(),
                }
                StepAction { is_quiet: true, disabled: is_working(), on_action: refuse, "Refuse" }
            }
            p { class: "text-muted-foreground text-center text-xs text-pretty",
                "It never sees your password. You can take access back in Settings, Connected apps."
            }
        },
        Step::Allowed => rsx! {
            DoneStep {
                title: "Access allowed",
                action: "Take the access back",
                on_action: start_over,
                "{granted_line_of(choices())}"
            }
        },
        Step::Refused => rsx! {
            div { role: "status",
                AuthHead {
                    mark: rsx! {
                        StatusOrb { tone: StatusOrbTone::Neutral }
                    },
                    title: "Nothing was shared",
                    "{APP} was told that you refused."
                }
            }
            StepAction { on_action: start_over, "Look at the request again" }
        },
    };

    rsx! {
        AuthCard {
            StepSwap { step_key: key_of(current), {shown_step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
