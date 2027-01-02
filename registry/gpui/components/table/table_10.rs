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

fn separate_row_lines_look() -> Look {
    Look::new()
        .descendants("tr", |look| {
            look.border_0()
                .not_last(|look| look.descendants("td", |look| look.hairline_b()))
        })
        .descendants("th", |look| look.hairline_b().border_color(theme().border))
        .descendants("tfoot", |look| {
            look.descendants("td", |look| look.hairline_t())
        })
        .descendants("td", |look| look.border_color(theme().border))
}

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

pub struct Table10 {
    key: Key,
}

component!(Table10);
ndekoui_gpui::default_new!(Table10);

#[allow(dead_code)]
impl Table10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table10 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let total_balance = total_balance_of(ACCOUNTS);
        let text = currency(f64::from(total_balance));
        div()
            .look(
                Look::new()
                    .w_full()
                    .children_look(|look| look.max_h_96().overflow_y_scroll()),
            )
            .child(
                Table::new()
                    .look(separate_row_lines_look())
                    .child(
                        TableHeader::new()
                            .look(
                                Look::new()
                                    .bg(theme().card.opacity(0.9))
                                    .sticky()
                                    .top_0()
                                    .z(10)
                                    .backdrop_blur(px(4.0)),
                            )
                            .child(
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
                    .child(TableBody::new().children(ACCOUNTS.iter().map(|account| {
                        TableRow::new()
                            .key(account.id)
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
                    })))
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
