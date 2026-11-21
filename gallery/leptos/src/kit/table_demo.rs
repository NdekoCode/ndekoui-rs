//! The demo of the table, as `TableDemo` in
//! `app/kit/_demos/data-display-demos.tsx` draws it in ndekoui.

use leptos::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::table::{
    Table, TableBody, TableCaption, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};

/// A task of the sprint.
struct Task {
    title: &'static str,
    assignee: &'static str,
    status: &'static str,
    status_variant: BadgeVariant,
    due: &'static str,
    hours: u32,
}

const TASKS: [Task; 4] = [
    Task {
        title: "Pricing page copy",
        assignee: "Lena Fischer",
        status: "In review",
        status_variant: BadgeVariant::Info,
        due: "Mar 12",
        hours: 6,
    },
    Task {
        title: "Docs search",
        assignee: "Omar Haddad",
        status: "In progress",
        status_variant: BadgeVariant::Secondary,
        due: "Mar 14",
        hours: 12,
    },
    Task {
        title: "Changelog layout",
        assignee: "Priya Nair",
        status: "Done",
        status_variant: BadgeVariant::Success,
        due: "Mar 9",
        hours: 4,
    },
    Task {
        title: "Hero demo",
        assignee: "Tomás Ortega",
        status: "Overdue",
        status_variant: BadgeVariant::Destructive,
        due: "Mar 8",
        hours: 9,
    },
];

fn total_hours_of(tasks: &[Task]) -> u32 {
    let mut total = 0;
    for task in tasks {
        total += task.hours;
    }
    total
}

#[component]
pub fn TableDemo() -> impl IntoView {
    let total_hours = total_hours_of(&TASKS);
    let rows = TASKS.iter().map(|task| {
        view! {
            <TableRow>
                <TableCell class="font-medium">{task.title}</TableCell>
                <TableCell>{task.assignee}</TableCell>
                <TableCell>
                    <Badge variant=task.status_variant>{task.status}</Badge>
                </TableCell>
                <TableCell>{task.due}</TableCell>
                <TableCell class="text-end tabular-nums">{task.hours} " h"</TableCell>
            </TableRow>
        }
    });
    let rows = rows.collect_view();

    view! {
        <Table>
            <TableCaption>"Website redesign, this sprint"</TableCaption>
            <TableHeader>
                <TableRow>
                    <TableHead>"Task"</TableHead>
                    <TableHead>"Assignee"</TableHead>
                    <TableHead>"Status"</TableHead>
                    <TableHead>"Due"</TableHead>
                    <TableHead class="text-end">"Estimate"</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>{rows}</TableBody>
            <TableFooter>
                <TableRow>
                    <TableCell attr:colspan="4">"Total"</TableCell>
                    <TableCell class="text-end tabular-nums">{total_hours} " h"</TableCell>
                </TableRow>
            </TableFooter>
        </Table>
    }
}

pub fn render() -> AnyView {
    view! { <TableDemo /> }.into_any()
}
