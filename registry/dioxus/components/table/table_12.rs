use dioxus::prelude::*;
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::table::{
    Table, TableBody, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};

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
}

const ACCOUNTS: &[Account] = &[
    Account {
        id: "1",
        name: "Jordan Hayes",
        email: "jordan.hayes@example.com",
        location: "Toronto, Canada",
        status: Status::Active,
        balance: 1250,
    },
    Account {
        id: "2",
        name: "Anna Novak",
        email: "anna.novak@example.com",
        location: "Prague, Czechia",
        status: Status::Active,
        balance: 600,
    },
    Account {
        id: "3",
        name: "Kenji Watanabe",
        email: "kenji.watanabe@example.com",
        location: "Osaka, Japan",
        status: Status::Inactive,
        balance: 650,
    },
    Account {
        id: "4",
        name: "Lina Haddad",
        email: "lina.haddad@example.com",
        location: "Lyon, France",
        status: Status::Active,
        balance: 0,
    },
    Account {
        id: "5",
        name: "Ama Mensah",
        email: "ama.mensah@example.com",
        location: "Accra, Ghana",
        status: Status::Pending,
        balance: -1000,
    },
];

fn all_ids() -> Vec<String> {
    ACCOUNTS
        .iter()
        .map(|account| account.id.to_string())
        .collect::<Vec<String>>()
}

fn total_balance_of(accounts: &'static [Account]) -> i32 {
    let mut total = 0;
    for account in accounts.iter() {
        total += account.balance;
    }
    total
}

fn row_state_of(is_selected: bool) -> Option<&'static str> {
    if is_selected {
        return Some("selected");
    }
    None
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

/// A data table with row selection and a balance total.
#[component]
pub fn Table12() -> Element {
    let mut selected_ids: Signal<Vec<String>> = use_signal(Vec::new);
    let total_balance = total_balance_of(ACCOUNTS);
    let selected_count = selected_ids().len();
    let is_all_selected = selected_count == ACCOUNTS.len();
    let has_selection = selected_count > 0;
    let is_partly_selected = has_selection && !is_all_selected;
    let text = currency(f64::from(total_balance));
    let toggle_all = move |checked: bool| {
        if checked {
            selected_ids.set(all_ids());
            return;
        }
        selected_ids.set(Vec::new());
    };
    let mut toggle_one = move |id: &str, checked: bool| {
        selected_ids.with_mut(|current| {
            let others = (*current)
                .iter()
                .filter(|selected_id| **selected_id != id)
                .cloned()
                .collect::<Vec<String>>();
            if checked {
                *current = [others, vec![id.to_string()]].concat();
                return;
            }
            *current = others;
        });
    };
    rsx! {
        div { class: "w-full",
            Table {
                TableHeader {
                    TableRow { class: "hover:bg-transparent",
                        TableHead {
                            Checkbox {
                                checked: is_all_selected,
                                indeterminate: is_partly_selected,
                                on_checked_change: toggle_all,
                                aria_label: "Select all rows",
                            }
                        }
                        TableHead { "Name" }
                        TableHead { "Email" }
                        TableHead { "Location" }
                        TableHead { "Status" }
                        TableHead { class: "text-right tabular-nums", "Balance" }
                    }
                }
                TableBody {
                    {
                        ACCOUNTS
                            .iter()
                            .map(|account| {
                                let is_selected = selected_ids().iter().any(|entry| entry == account.id);
                                rsx! {
                                    TableRow { key: "{account.id}", "data-state": row_state_of(is_selected),
                                        TableCell {
                                            Checkbox {
                                                checked: is_selected,
                                                on_checked_change: move |checked: bool| toggle_one(account.id, checked),
                                                aria_label: "Select {account.name}",
                                            }
                                        }
                                        TableCell {
                                            span { class: "font-medium", "{account.name}" }
                                        }
                                        TableCell {
                                            span { class: "text-muted-foreground", "{account.email}" }
                                        }
                                        TableCell { "{account.location}" }
                                        TableCell {
                                            Badge { variant: status_variants_of(account.status), {status_text(account.status)} }
                                        }
                                        TableCell { class: "text-right tabular-nums", {currency(f64::from(account.balance))} }
                                    }
                                }
                            })
                    }
                }
                TableFooter {
                    TableRow { class: "hover:bg-transparent",
                        TableCell { colspan: "5", "Total" }
                        TableCell { class: "text-right tabular-nums", {text} }
                    }
                }
            }
        }
    }
}
