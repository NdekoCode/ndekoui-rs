use leptos::prelude::*;
use ndekoui_leptos::number_format::{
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

fn account_of<ToggleOne: Fn(&str, bool) + Copy + Send + Sync + 'static>(
    account: &'static Account,
    selected_ids: RwSignal<Vec<String>>,
    toggle_one: ToggleOne,
) -> impl IntoView + use<ToggleOne> {
    let is_selected = move || selected_ids.get().iter().any(|entry| entry == account.id);
    let checked = Signal::derive(is_selected);
    let aria_label = format!("Select {}", account.name);
    let text = account.name;
    let text_2 = account.email;
    let text_3 = account.location;
    let variant = status_variants_of(account.status);
    let text_4 = status_text(account.status);
    let text_5 = currency(f64::from(account.balance));
    view! {
        <TableRow attr:data-state=move || row_state_of(is_selected())>
            <TableCell>
                <Checkbox
                    checked=checked
                    on_checked_change=move |checked: bool| toggle_one(account.id, checked)
                    attr:aria-label=aria_label
                />
            </TableCell>
            <TableCell class="font-medium">{text}</TableCell>
            <TableCell class="text-muted-foreground">{text_2}</TableCell>
            <TableCell>{text_3}</TableCell>
            <TableCell>
                <Badge variant=variant>{text_4}</Badge>
            </TableCell>
            <TableCell class="text-right tabular-nums">{text_5}</TableCell>
        </TableRow>
    }
}

/// A table with selectable rows on a card surface.
#[component]
pub fn Table08() -> impl IntoView {
    let selected_ids: RwSignal<Vec<String>> = RwSignal::new(Vec::new());
    let total_balance = total_balance_of(ACCOUNTS);
    let selected_count = move || selected_ids.get().len();
    let is_all_selected = move || selected_count() == ACCOUNTS.len();
    let has_selection = move || selected_count() > 0;
    let is_partly_selected = move || has_selection() && !is_all_selected();
    let toggle_all = move |checked: bool| {
        if checked {
            selected_ids.set(all_ids());
            return;
        }
        selected_ids.set(Vec::new());
    };
    let toggle_one = move |id: &str, checked: bool| {
        selected_ids.update(|current| {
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
    let accounts = ACCOUNTS
        .iter()
        .map(|entry| account_of(entry, selected_ids, toggle_one));
    let accounts = accounts.collect_view();
    let checked = Signal::derive(is_all_selected);
    let indeterminate = Signal::derive(is_partly_selected);
    let text = currency(f64::from(total_balance));
    view! {
        <div
            class="bg-card hairline-ring ring-border w-full overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <Table>
                <TableHeader>
                    <TableRow class="hover:bg-transparent">
                        <TableHead class="h-11">
                            <Checkbox
                                checked=checked
                                indeterminate=indeterminate
                                on_checked_change=toggle_all
                                attr:aria-label="Select all rows"
                            />
                        </TableHead>
                        <TableHead class="h-11">"Name"</TableHead>
                        <TableHead class="h-11">"Email"</TableHead>
                        <TableHead class="h-11">"Location"</TableHead>
                        <TableHead class="h-11">"Status"</TableHead>
                        <TableHead class="h-11 text-right">"Balance"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>{accounts}</TableBody>
                <TableFooter>
                    <TableRow class="hover:bg-transparent">
                        <TableCell attr:colspan=5>"Total"</TableCell>
                        <TableCell class="text-right tabular-nums">{text}</TableCell>
                    </TableRow>
                </TableFooter>
            </Table>
        </div>
    }
}
