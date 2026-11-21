use dioxus::prelude::*;
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::ui::badge::{Badge, BadgeVariant};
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

fn total_balance_of(accounts: &[Account]) -> i32 {
    let mut total = 0;
    for account in accounts.iter() {
        total += account.balance;
    }
    total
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

/// Every other row is tinted instead of lined.
#[component]
pub fn Table04() -> Element {
    let total_balance = total_balance_of(ACCOUNTS);
    let text = currency(f64::from(total_balance));
    rsx! {
        div { class: "w-full",
            Table {
                TableHeader {
                    TableRow { class: "hover:bg-transparent",
                        TableHead { "Name" }
                        TableHead { "Email" }
                        TableHead { "Location" }
                        TableHead { "Status" }
                        TableHead { class: "text-right", "Balance" }
                    }
                }
                tbody { aria_hidden: "true", class: "table-row h-2" }
                TableBody { class: "[&_td:first-child]:rounded-s-lg [&_td:last-child]:rounded-e-lg",
                    for account in ACCOUNTS.iter() {
                        TableRow {
                            key: "{account.id}",
                            class: "odd:bg-foreground/[0.03] odd:hover:bg-foreground/[0.03] border-0 hover:bg-transparent",
                            TableCell { class: "py-2.5 font-medium", "{account.name}" }
                            TableCell { class: "text-muted-foreground py-2.5", "{account.email}" }
                            TableCell { class: "py-2.5", "{account.location}" }
                            TableCell { class: "py-2.5",
                                Badge { variant: status_variants_of(account.status),
                                    {status_text(account.status)}
                                }
                            }
                            TableCell { class: "py-2.5 text-right tabular-nums",
                                {currency(f64::from(account.balance))}
                            }
                        }
                    }
                }
                tbody { aria_hidden: "true", class: "table-row h-2" }
                TableFooter {
                    TableRow { class: "hover:bg-transparent",
                        TableCell { colspan: "4", "Total" }
                        TableCell { class: "text-right tabular-nums", {text} }
                    }
                }
            }
        }
    }
}
