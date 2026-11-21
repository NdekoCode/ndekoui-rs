//! The demo of the table, as `TableDemo` in
//! `app/kit/_demos/data-display-demos.tsx` draws it in ndekoui.

use dioxus::prelude::*;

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
pub fn TableDemo() -> Element {
    let total_hours = total_hours_of(&TASKS);

    rsx! {
        Table {
            TableCaption { "Website redesign, this sprint" }
            TableHeader {
                TableRow {
                    TableHead { "Task" }
                    TableHead { "Assignee" }
                    TableHead { "Status" }
                    TableHead { "Due" }
                    TableHead { class: "text-end", "Estimate" }
                }
            }
            TableBody {
                for task in TASKS.iter() {
                    TableRow { key: "{task.title}",
                        TableCell { class: "font-medium", "{task.title}" }
                        TableCell { "{task.assignee}" }
                        TableCell {
                            Badge { variant: task.status_variant, "{task.status}" }
                        }
                        TableCell { "{task.due}" }
                        TableCell { class: "text-end tabular-nums", "{task.hours} h" }
                    }
                }
            }
            TableFooter {
                TableRow {
                    TableCell { colspan: "4", "Total" }
                    TableCell { class: "text-end tabular-nums", "{total_hours} h" }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        TableDemo {}
    }
}
