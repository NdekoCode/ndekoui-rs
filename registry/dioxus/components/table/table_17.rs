use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, InfoIcon};
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Active,
    Inactive,
    Pending,
}

struct Account {
    id: &'static str,
    name: &'static str,
    email: &'static str,
    location: &'static str,
    status: Status,
    balance: i32,
    note: Option<&'static str>,
}

const ACCOUNTS: &[Account] = &[
    Account {
        id: "1",
        name: "Jordan Hayes",
        email: "jordan.hayes@example.com",
        location: "Toronto, Canada",
        status: Status::Active,
        balance: 1250,
        note: Some("Asked to move the renewal to the first week of December."),
    },
    Account {
        id: "2",
        name: "Anna Novak",
        email: "anna.novak@example.com",
        location: "Prague, Czechia",
        status: Status::Active,
        balance: 600,
        note: None,
    },
    Account {
        id: "3",
        name: "Kenji Watanabe",
        email: "kenji.watanabe@example.com",
        location: "Osaka, Japan",
        status: Status::Inactive,
        balance: 650,
        note: Some("Paused the account while the team is reorganised. Check in again in January."),
    },
    Account {
        id: "4",
        name: "Lina Haddad",
        email: "lina.haddad@example.com",
        location: "Lyon, France",
        status: Status::Active,
        balance: 0,
        note: None,
    },
    Account {
        id: "5",
        name: "Ama Mensah",
        email: "ama.mensah@example.com",
        location: "Accra, Ghana",
        status: Status::Pending,
        balance: -1000,
        note: Some("The last invoice bounced. A new card was requested on the billing page."),
    },
];

/// The columns of a row: the expander, the checkbox and five fields.
const COLUMN_COUNT: usize = 7;

const EXPANDER_CLASS: &str = "w-px py-0 pe-0";

const TEXT_CLASS: &str = "whitespace-nowrap";

const FIGURE_CLASS: &str = "text-right tabular-nums";

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const INSTANT: Transition = Transition::tween(0.0, EASE_OUT_STRONG);

const NOTE_VARIANTS: PresenceMotion = PresenceMotion {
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
    transition: Transition::tween(0.2, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: Transition::tween(0.12, EASE_OUT_STRONG),
    exit_delay: 0.0,
};

const INSTANT_VARIANTS: PresenceMotion = PresenceMotion {
    transition: INSTANT,
    exit_transition: INSTANT,
    ..NOTE_VARIANTS
};

fn all_ids() -> Vec<String> {
    ACCOUNTS
        .iter()
        .map(|account| account.id.to_string())
        .collect::<Vec<String>>()
}

fn row_state_of(is_selected: bool) -> Option<&'static str> {
    if is_selected {
        return Some("selected");
    }
    None
}

fn row_class_of(can_expand: bool) -> &'static str {
    if can_expand {
        return "border-b-0";
    }
    ""
}

fn status_variants_of(status: Status) -> BadgeVariant {
    match status {
        Status::Active => BadgeVariant::Success,
        Status::Inactive => BadgeVariant::Secondary,
        Status::Pending => BadgeVariant::Warning,
    }
}

fn status_text(status: Status) -> &'static str {
    match status {
        Status::Active => "Active",
        Status::Inactive => "Inactive",
        Status::Pending => "Pending",
    }
}

fn currency(value: f64) -> String {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn expand_label_of(is_expanded: bool, name: &str) -> String {
    if is_expanded {
        return format!("Hide the note on {name}");
    }
    format!("Show the note on {name}")
}

fn note_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return INSTANT_VARIANTS;
    }
    NOTE_VARIANTS
}

/// Adds `id` to the list, or takes it out.
fn toggled(ids: &[String], id: &str, is_in: bool) -> Vec<String> {
    let others = ids
        .iter()
        .filter(|entry| **entry != id)
        .cloned()
        .collect::<Vec<String>>();
    if is_in {
        return [others, vec![id.to_string()]].concat();
    }
    others
}

/// The note of an account, faded in below its row while it is open.
#[component]
fn NoteRow(note: &'static str, is_expanded: bool, is_selected: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = note_variants_of(should_reduce_motion());
    let presence = use_presence(is_expanded, variants);
    rsx! {
        TableRow {
            "data-state": row_state_of(is_selected),
            class: "hover:bg-transparent",
            TableCell { colspan: "{COLUMN_COUNT}", class: "p-0",
                AnimatedSize { class: "mx-0", content_class: "px-0",
                    if presence.is_mounted() {
                        div {
                            class: "text-muted-foreground flex items-start gap-3 px-3 pb-3",
                            style: presence.style(),
                            "data-ndekoui-presence": presence.mark(),
                            onmounted: move |event| presence.on_mounted(event),
                            span {
                                "aria-hidden": "true",
                                class: "flex h-5 w-7 shrink-0 items-center justify-center",
                                InfoIcon { class: "size-4" }
                            }
                            p { class: "text-[13px] text-pretty", "{note}" }
                        }
                    }
                }
            }
        }
    }
}

/// Rows that carry a note open below to show it.
#[component]
pub fn Table17() -> Element {
    let mut selected_ids: Signal<Vec<String>> = use_signal(Vec::new);
    let mut expanded_ids: Signal<Vec<String>> = use_signal(Vec::new);
    let selected_count = selected_ids().len();
    let is_all_selected = selected_count == ACCOUNTS.len();
    let has_selection = selected_count > 0;
    let is_partly_selected = has_selection && !is_all_selected;
    let toggle_all = move |checked: bool| {
        if checked {
            selected_ids.set(all_ids());
            return;
        }
        selected_ids.set(Vec::new());
    };
    rsx! {
        div { class: "w-full",
            Table {
                TableHeader {
                    TableRow { class: "hover:bg-transparent",
                        TableHead { class: EXPANDER_CLASS,
                            span { class: "sr-only", "Notes" }
                        }
                        TableHead { class: TEXT_CLASS,
                            Checkbox {
                                checked: is_all_selected,
                                indeterminate: is_partly_selected,
                                on_checked_change: toggle_all,
                                aria_label: "Select all rows",
                            }
                        }
                        TableHead { class: TEXT_CLASS, "Name" }
                        TableHead { class: TEXT_CLASS, "Email" }
                        TableHead { class: TEXT_CLASS, "Location" }
                        TableHead { class: TEXT_CLASS, "Status" }
                        TableHead { class: FIGURE_CLASS, "Balance" }
                    }
                }
                TableBody {
                    {
                        ACCOUNTS
                            .iter()
                            .map(|account| {
                                let is_selected = selected_ids().iter().any(|entry| entry == account.id);
                                let is_expanded = expanded_ids().iter().any(|entry| entry == account.id);
                                let toggle_expanded = move |_| {
                                    expanded_ids
                                        .with_mut(|current| {
                                            *current = toggled(current, account.id, !is_expanded);
                                        });
                                };
                                let toggle_one = move |checked: bool| {
                                    selected_ids
                                        .with_mut(|current| {
                                            *current = toggled(current, account.id, checked);
                                        });
                                };
                                let can_expand = account.note.is_some();
                                rsx! {
                                    TableRow {
                                        key: "{account.id}",
                                        "data-state": row_state_of(is_selected),
                                        class: row_class_of(can_expand),
                                        TableCell { class: EXPANDER_CLASS,
                                            if can_expand {
                                                Button {
                                                    variant: ButtonVariant::Ghost,
                                                    size: ButtonSize::IconSm,
                                                    onclick: toggle_expanded,
                                                    aria_expanded: "{is_expanded}",
                                                    aria_label: expand_label_of(is_expanded, account.name),
                                                    class: "text-muted-foreground hover:text-foreground",
                                                    ChevronDownIcon { class: "transition-transform duration-200 ease-(--ease-out-strong) group-aria-expanded/button:rotate-180" }
                                                }
                                            }
                                        }
                                        TableCell { class: TEXT_CLASS,
                                            Checkbox {
                                                checked: is_selected,
                                                on_checked_change: toggle_one,
                                                aria_label: "Select {account.name}",
                                            }
                                        }
                                        TableCell { class: TEXT_CLASS,
                                            span { class: "font-medium", "{account.name}" }
                                        }
                                        TableCell { class: TEXT_CLASS,
                                            span { class: "text-muted-foreground", "{account.email}" }
                                        }
                                        TableCell { class: TEXT_CLASS, "{account.location}" }
                                        TableCell { class: TEXT_CLASS,
                                            Badge { variant: status_variants_of(account.status), {status_text(account.status)} }
                                        }
                                        TableCell { class: FIGURE_CLASS, {currency(f64::from(account.balance))} }
                                    }
                                    if let Some(note) = account.note {
                                        NoteRow { note, is_expanded, is_selected }
                                    }
                                }
                            })
                    }
                }
            }
        }
    }
}
