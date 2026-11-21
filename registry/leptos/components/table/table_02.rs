use leptos::prelude::*;
use ndekoui_leptos::number_format::{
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
    name: &'static str,
    username: &'static str,
    email: &'static str,
    location: &'static str,
    status: Status,
    balance: i32,
}

const MEMBERS: &[Member] = &[
    Member {
        name: "Jordan Hayes",
        username: "@jordanhayes",
        email: "jordan.hayes@example.com",
        location: "Toronto, Canada",
        status: Status::Active,
        balance: 1250,
    },
    Member {
        name: "Anna Novak",
        username: "@annanovak",
        email: "anna.novak@example.com",
        location: "Prague, Czechia",
        status: Status::Active,
        balance: 600,
    },
    Member {
        name: "Lina Haddad",
        username: "@linahaddad",
        email: "lina.haddad@example.com",
        location: "Lyon, France",
        status: Status::Active,
        balance: 0,
    },
    Member {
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

fn member_of(member: &Member) -> impl IntoView + use<> {
    let seed = member.name;
    let aria_label = member.name;
    let text = member.name;
    let text_2 = member.username;
    let text_3 = member.email;
    let text_4 = member.location;
    let variant = status_variants_of(member.status);
    let text_5 = status_text(member.status);
    let text_6 = currency(f64::from(member.balance));
    view! {
        <TableRow>
            <TableCell>
                <div class="flex items-center gap-3">
                    <Avatar class="size-9" seed=seed attr:role="img" attr:aria-label=aria_label />
                    <div class="flex flex-col gap-0.5">
                        <span class="font-medium">{text}</span>
                        <span class="text-muted-foreground text-xs">{text_2}</span>
                    </div>
                </div>
            </TableCell>
            <TableCell class="text-muted-foreground">{text_3}</TableCell>
            <TableCell>{text_4}</TableCell>
            <TableCell>
                <Badge variant=variant>{text_5}</Badge>
            </TableCell>
            <TableCell class="text-right tabular-nums">{text_6}</TableCell>
        </TableRow>
    }
}

/// Each person shows an avatar, a name and a handle.
#[component]
pub fn Table02() -> impl IntoView {
    let members = MEMBERS.iter().map(member_of);
    let members = members.collect_view();
    view! {
        <div class="w-full">
            <Table>
                <TableHeader>
                    <TableRow class="hover:bg-transparent">
                        <TableHead>"Name"</TableHead>
                        <TableHead>"Email"</TableHead>
                        <TableHead>"Location"</TableHead>
                        <TableHead>"Status"</TableHead>
                        <TableHead class="text-right">"Balance"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>{members}</TableBody>
            </Table>
        </div>
    }
}
