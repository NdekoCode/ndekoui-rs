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
    Account {
        id: "6",
        name: "Mateo Rossi",
        email: "mateo.rossi@example.com",
        location: "Turin, Italy",
        status: Status::Active,
        balance: 1500,
    },
    Account {
        id: "7",
        name: "Priya Raman",
        email: "priya.raman@example.com",
        location: "Bengaluru, India",
        status: Status::Inactive,
        balance: 200,
    },
    Account {
        id: "8",
        name: "Lucas Meyer",
        email: "lucas.meyer@example.com",
        location: "Hamburg, Germany",
        status: Status::Active,
        balance: 1000,
    },
    Account {
        id: "9",
        name: "Sofia Lindqvist",
        email: "sofia.lindqvist@example.com",
        location: "Malmö, Sweden",
        status: Status::Active,
        balance: 500,
    },
    Account {
        id: "10",
        name: "Daniel Okafor",
        email: "daniel.okafor@example.com",
        location: "Lagos, Nigeria",
        status: Status::Inactive,
        balance: 300,
    },
    Account {
        id: "11",
        name: "Mei Lin",
        email: "mei.lin@example.com",
        location: "Taipei, Taiwan",
        status: Status::Active,
        balance: 800,
    },
    Account {
        id: "12",
        name: "Omar Farouk",
        email: "omar.farouk@example.com",
        location: "Cairo, Egypt",
        status: Status::Active,
        balance: 1200,
    },
    Account {
        id: "13",
        name: "Clara Duarte",
        email: "clara.duarte@example.com",
        location: "Porto, Portugal",
        status: Status::Pending,
        balance: 400,
    },
    Account {
        id: "14",
        name: "Noah Becker",
        email: "noah.becker@example.com",
        location: "Zurich, Switzerland",
        status: Status::Inactive,
        balance: 600,
    },
    Account {
        id: "15",
        name: "Hana Kim",
        email: "hana.kim@example.com",
        location: "Busan, South Korea",
        status: Status::Active,
        balance: 1800,
    },
];

const SEPARATE_ROW_LINES: &str = concat!(
    "border-separate border-spacing-0 ",
    "[&_tr]:border-0 [&_th]:hairline-b [&_tr:not(:last-child)_td]:hairline-b [&_tfoot_td]:hairline-t ",
    "[&_td]:border-border [&_th]:border-border",
);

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

/// The header stays in place while the rows scroll under it.
#[component]
pub fn Table10() -> Element {
    let total_balance = total_balance_of(ACCOUNTS);
    let text = currency(f64::from(total_balance));
    rsx! {
        div { class: "w-full [&>div]:max-h-96",
            Table { class: SEPARATE_ROW_LINES,
                TableHeader { class: "bg-card/90 sticky top-0 z-10 backdrop-blur-xs",
                    TableRow { class: "hover:bg-transparent",
                        TableHead { "Name" }
                        TableHead { "Email" }
                        TableHead { "Location" }
                        TableHead { "Status" }
                        TableHead { class: "text-right", "Balance" }
                    }
                }
                TableBody {
                    for account in ACCOUNTS.iter() {
                        TableRow { key: "{account.id}",
                            TableCell { class: "font-medium", "{account.name}" }
                            TableCell { class: "text-muted-foreground", "{account.email}" }
                            TableCell { "{account.location}" }
                            TableCell {
                                Badge { variant: status_variants_of(account.status),
                                    {status_text(account.status)}
                                }
                            }
                            TableCell { class: "text-right tabular-nums",
                                {currency(f64::from(account.balance))}
                            }
                        }
                    }
                }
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
