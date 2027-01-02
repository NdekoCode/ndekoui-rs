use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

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

pub struct Table08 {
    key: Key,
}

component!(Table08);
ndekoui_gpui::default_new!(Table08);

#[allow(dead_code)]
impl Table08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let selected_ids: Signal<Vec<String>> = use_signal(window, cx, Vec::new);
        let total_balance = total_balance_of(ACCOUNTS);
        let selected_count = selected_ids().len();
        let is_all_selected = selected_count == ACCOUNTS.len();
        let has_selection = selected_count > 0;
        let is_partly_selected = has_selection && !is_all_selected;
        let text = currency(f64::from(total_balance));
        let toggle_all = {
            let selected_ids = selected_ids.clone();
            move |checked: bool| {
                if checked {
                    selected_ids.set(all_ids());
                    return;
                }
                selected_ids.set(Vec::new());
            }
        };
        let toggle_one = {
            let selected_ids = selected_ids.clone();
            move |id: &str, checked: bool| {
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
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .w_full()
                    .overflow_hidden()
                    .rounded(theme().radius_xl)
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                Table::new()
                    .child(
                        TableHeader::new().child(
                            TableRow::new()
                                .look(Look::new().hover(|look| look.bg(transparent_black())))
                                .child(
                                    TableHead::new().look(Look::new().h_11()).child(
                                        Checkbox::new()
                                            .checked(is_all_selected)
                                            .indeterminate(is_partly_selected)
                                            .on_checked_change(toggle_all)
                                            .aria_label("Select all rows"),
                                    ),
                                )
                                .child(TableHead::new().look(Look::new().h_11()).child("Name"))
                                .child(TableHead::new().look(Look::new().h_11()).child("Email"))
                                .child(TableHead::new().look(Look::new().h_11()).child("Location"))
                                .child(TableHead::new().look(Look::new().h_11()).child("Status"))
                                .child(
                                    TableHead::new()
                                        .look(Look::new().h_11().text_right())
                                        .child("Balance"),
                                ),
                        ),
                    )
                    .child(TableBody::new().children(ACCOUNTS.iter().map(|account| {
                        let is_selected = selected_ids().iter().any(|entry| entry == account.id);
                        TableRow::new()
                            .key(account.id)
                            .child(
                                TableCell::new().child(
                                    Checkbox::new()
                                        .checked(is_selected)
                                        .on_checked_change({
                                            let account = account.clone();
                                            let toggle_one = toggle_one.clone();
                                            move |checked: bool| toggle_one(account.id, checked)
                                        })
                                        .aria_label(format!("Select {}", account.name)),
                                ),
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
                            .into_any_element()
                    })))
                    .child(
                        TableFooter::new().child(
                            TableRow::new()
                                .look(Look::new().hover(|look| look.bg(transparent_black())))
                                .child(TableCell::new().colspan(5).child("Total"))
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
