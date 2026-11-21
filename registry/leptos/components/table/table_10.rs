use leptos::prelude::*;
use ndekoui_leptos::number_format::{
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
    name: &'static str,
    email: &'static str,
    location: &'static str,
    status: Status,
    balance: i32,
}

const ACCOUNTS: &[Account] = &[
    Account {
        name: "Jordan Hayes",
        email: "jordan.hayes@example.com",
        location: "Toronto, Canada",
        status: Status::Active,
        balance: 1250,
    },
    Account {
        name: "Anna Novak",
        email: "anna.novak@example.com",
        location: "Prague, Czechia",
        status: Status::Active,
        balance: 600,
    },
    Account {
        name: "Kenji Watanabe",
        email: "kenji.watanabe@example.com",
        location: "Osaka, Japan",
        status: Status::Inactive,
        balance: 650,
    },
    Account {
        name: "Lina Haddad",
        email: "lina.haddad@example.com",
        location: "Lyon, France",
        status: Status::Active,
        balance: 0,
    },
    Account {
        name: "Ama Mensah",
        email: "ama.mensah@example.com",
        location: "Accra, Ghana",
        status: Status::Pending,
        balance: -1000,
    },
    Account {
        name: "Mateo Rossi",
        email: "mateo.rossi@example.com",
        location: "Turin, Italy",
        status: Status::Active,
        balance: 1500,
    },
    Account {
        name: "Priya Raman",
        email: "priya.raman@example.com",
        location: "Bengaluru, India",
        status: Status::Inactive,
        balance: 200,
    },
    Account {
        name: "Lucas Meyer",
        email: "lucas.meyer@example.com",
        location: "Hamburg, Germany",
        status: Status::Active,
        balance: 1000,
    },
    Account {
        name: "Sofia Lindqvist",
        email: "sofia.lindqvist@example.com",
        location: "Malmö, Sweden",
        status: Status::Active,
        balance: 500,
    },
    Account {
        name: "Daniel Okafor",
        email: "daniel.okafor@example.com",
        location: "Lagos, Nigeria",
        status: Status::Inactive,
        balance: 300,
    },
    Account {
        name: "Mei Lin",
        email: "mei.lin@example.com",
        location: "Taipei, Taiwan",
        status: Status::Active,
        balance: 800,
    },
    Account {
        name: "Omar Farouk",
        email: "omar.farouk@example.com",
        location: "Cairo, Egypt",
        status: Status::Active,
        balance: 1200,
    },
    Account {
        name: "Clara Duarte",
        email: "clara.duarte@example.com",
        location: "Porto, Portugal",
        status: Status::Pending,
        balance: 400,
    },
    Account {
        name: "Noah Becker",
        email: "noah.becker@example.com",
        location: "Zurich, Switzerland",
        status: Status::Inactive,
        balance: 600,
    },
    Account {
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

fn account_of(account: &Account) -> impl IntoView + use<> {
    let text = account.name;
    let text_2 = account.email;
    let text_3 = account.location;
    let variant = status_variants_of(account.status);
    let text_4 = status_text(account.status);
    let text_5 = currency(f64::from(account.balance));
    view! {
        <TableRow>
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

/// The header stays in place while the rows scroll under it.
#[component]
pub fn Table10() -> impl IntoView {
    let total_balance = total_balance_of(ACCOUNTS);
    let accounts = ACCOUNTS.iter().map(account_of);
    let accounts = accounts.collect_view();
    let text = currency(f64::from(total_balance));
    view! {
        <div class="w-full [&>div]:max-h-96">
            <Table class=SEPARATE_ROW_LINES>
                <TableHeader class="bg-card/90 sticky top-0 z-10 backdrop-blur-xs">
                    <TableRow class="hover:bg-transparent">
                        <TableHead>"Name"</TableHead>
                        <TableHead>"Email"</TableHead>
                        <TableHead>"Location"</TableHead>
                        <TableHead>"Status"</TableHead>
                        <TableHead class="text-right">"Balance"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>{accounts}</TableBody>
                <TableFooter>
                    <TableRow class="hover:bg-transparent">
                        <TableCell attr:colspan=4>"Total"</TableCell>
                        <TableCell class="text-right tabular-nums">{text}</TableCell>
                    </TableRow>
                </TableFooter>
            </Table>
        </div>
    }
}
