use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Active,
    Inactive,
    Pending,
}

#[derive(Clone)]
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

pub struct Table05 {
    key: Key,
}

component!(Table05);
ndekoui_gpui::default_new!(Table05);

#[allow(dead_code)]
impl Table05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().look(Look::new().w_full()).child(
            Table::new()
                .child(
                    TableHeader::new().child(
                        TableRow::new()
                            .look(
                                Look::new()
                                    .children_look(|look| {
                                        look.border_color(theme().border)
                                            .not_last(|look| look.hairline_r())
                                    })
                                    .hover(|look| look.bg(transparent_black())),
                            )
                            .child(TableHead::new().child("Name"))
                            .child(TableHead::new().child("Email"))
                            .child(TableHead::new().child("Location"))
                            .child(TableHead::new().child("Status"))
                            .child(
                                TableHead::new()
                                    .look(Look::new().text_right())
                                    .child("Balance"),
                            ),
                    ),
                )
                .child(TableBody::new().children(ACCOUNTS.iter().map(|account| {
                    TableRow::new()
                        .key(account.id)
                        .look(
                            Look::new()
                                .children_look(|look| {
                                    look.border_color(theme().border)
                                        .not_last(|look| look.hairline_r())
                                })
                                .hover(|look| look.bg(transparent_black())),
                        )
                        .child(
                            TableCell::new()
                                .look(Look::new().font_weight(FontWeight::MEDIUM))
                                .child(account.name),
                        )
                        .child(
                            TableCell::new()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child(account.email),
                        )
                        .child(TableCell::new().child(account.location))
                        .child(
                            TableCell::new().child(
                                Badge::new()
                                    .variant(status_variants_of(account.status))
                                    .child(status_text(account.status)),
                            ),
                        )
                        .child(
                            TableCell::new()
                                .look(Look::new().text_right().tabular())
                                .child(currency(f64::from(account.balance))),
                        )
                }))),
        )
    }
}
