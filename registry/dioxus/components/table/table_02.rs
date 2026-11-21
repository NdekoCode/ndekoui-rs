use dioxus::prelude::*;
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Active,
    #[allow(dead_code, reason = "React's type lists it; no row uses it")]
    Inactive,
    Pending,
}

struct Member {
    id: &'static str,
    name: &'static str,
    username: &'static str,
    email: &'static str,
    location: &'static str,
    status: Status,
    balance: i32,
}

const MEMBERS: &[Member] = &[
    Member {
        id: "1",
        name: "Jordan Hayes",
        username: "@jordanhayes",
        email: "jordan.hayes@example.com",
        location: "Toronto, Canada",
        status: Status::Active,
        balance: 1250,
    },
    Member {
        id: "2",
        name: "Anna Novak",
        username: "@annanovak",
        email: "anna.novak@example.com",
        location: "Prague, Czechia",
        status: Status::Active,
        balance: 600,
    },
    Member {
        id: "3",
        name: "Lina Haddad",
        username: "@linahaddad",
        email: "lina.haddad@example.com",
        location: "Lyon, France",
        status: Status::Active,
        balance: 0,
    },
    Member {
        id: "4",
        name: "Ama Mensah",
        username: "@amamensah",
        email: "ama.mensah@example.com",
        location: "Accra, Ghana",
        status: Status::Pending,
        balance: -1000,
    },
];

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

/// Each person shows an avatar, a name and a handle.
#[component]
pub fn Table02() -> Element {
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
                TableBody {
                    for member in MEMBERS.iter() {
                        TableRow { key: "{member.id}",
                            TableCell {
                                div { class: "flex items-center gap-3",
                                    Avatar {
                                        class: "size-9",
                                        seed: "{member.name}",
                                        role: "img",
                                        aria_label: "{member.name}",
                                    }
                                    div { class: "flex flex-col gap-0.5",
                                        span { class: "font-medium", "{member.name}" }
                                        span { class: "text-muted-foreground text-xs",
                                            "{member.username}"
                                        }
                                    }
                                }
                            }
                            TableCell { class: "text-muted-foreground", "{member.email}" }
                            TableCell { "{member.location}" }
                            TableCell {
                                Badge { variant: status_variants_of(member.status),
                                    {status_text(member.status)}
                                }
                            }
                            TableCell { class: "text-right tabular-nums",
                                {currency(f64::from(member.balance))}
                            }
                        }
                    }
                }
            }
        }
    }
}
