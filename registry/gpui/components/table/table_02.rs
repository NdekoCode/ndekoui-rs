use gpui::Role;
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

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

#[derive(Clone)]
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

pub struct Table02 {
    key: Key,
}

component!(Table02);
ndekoui_gpui::default_new!(Table02);

#[allow(dead_code)]
impl Table02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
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
                .child(TableBody::new().children(MEMBERS.iter().map(|member| {
                    TableRow::new()
                        .key(member.id)
                        .child(
                            TableCell::new().child(
                                div()
                                    .look(Look::new().flex().items_center().gap_3())
                                    .child(
                                        Avatar::new()
                                            .look(Look::new().size_9())
                                            .seed(member.name)
                                            .role(Role::Image)
                                            .aria_label(member.name),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_0p5())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(member.name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(member.username),
                                            ),
                                    ),
                            ),
                        )
                        .child(
                            TableCell::new()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child(member.email),
                        )
                        .child(TableCell::new().child(member.location))
                        .child(
                            TableCell::new().child(
                                Badge::new()
                                    .variant(status_variants_of(member.status))
                                    .child(status_text(member.status)),
                            ),
                        )
                        .child(
                            TableCell::new()
                                .look(Look::new().text_right().tabular())
                                .child(currency(f64::from(member.balance))),
                        )
                }))),
        )
    }
}
