use ndekoui_gpui::html;
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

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

pub struct Table04 {
    key: Key,
}

component!(Table04);
ndekoui_gpui::default_new!(Table04);

#[allow(dead_code)]
impl Table04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let total_balance = total_balance_of(ACCOUNTS);
        let text = currency(f64::from(total_balance));
        div().look(Look::new().w_full()).child(
            Table::new()
                .child(
                    TableHeader::new().child(
                        TableRow::new()
                            .look(Look::new().hover(|look| look.bg(transparent_black())))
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
                .child(
                    html::table_part()
                        .look(Look::new().flex().h_2())
                        .data("aria-hidden", true),
                )
                .child(
                    TableBody::new()
                        .look(Look::new().descendants("td", |look| {
                            look.first(|look| look.rounded_l(theme().radius_lg))
                                .last(|look| look.rounded_r(theme().radius_lg))
                        }))
                        .children(ACCOUNTS.iter().map(|account| {
                            TableRow::new()
                                .key(account.id)
                                .look(
                                    Look::new()
                                        .border_0()
                                        .odd(|look| {
                                            look.bg(theme().foreground.opacity(0.03)).hover(
                                                |look| look.bg(theme().foreground.opacity(0.03)),
                                            )
                                        })
                                        .hover(|look| look.bg(transparent_black())),
                                )
                                .child(
                                    TableCell::new()
                                        .look(Look::new().py_2p5().font_weight(FontWeight::MEDIUM))
                                        .child(account.name),
                                )
                                .child(
                                    TableCell::new()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .py_2p5(),
                                        )
                                        .child(account.email),
                                )
                                .child(
                                    TableCell::new()
                                        .look(Look::new().py_2p5())
                                        .child(account.location),
                                )
                                .child(
                                    TableCell::new().look(Look::new().py_2p5()).child(
                                        Badge::new()
                                            .variant(status_variants_of(account.status))
                                            .child(status_text(account.status)),
                                    ),
                                )
                                .child(
                                    TableCell::new()
                                        .look(Look::new().py_2p5().text_right().tabular())
                                        .child(currency(f64::from(account.balance))),
                                )
                        })),
                )
                .child(
                    html::table_part()
                        .look(Look::new().flex().h_2())
                        .data("aria-hidden", true),
                )
                .child(
                    TableFooter::new().child(
                        TableRow::new()
                            .look(Look::new().hover(|look| look.bg(transparent_black())))
                            .child(TableCell::new().colspan(4).child("Total"))
                            .child(
                                TableCell::new()
                                    .look(Look::new().text_right().tabular())
                                    .child(text),
                            ),
                    ),
                ),
        )
    }
}
