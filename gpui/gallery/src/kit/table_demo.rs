use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::table::{
    Table, TableBody, TableCaption, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};

#[derive(Clone)]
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

pub struct TableDemo {
    key: Key,
}

component!(TableDemo);
ndekoui_gpui::default_new!(TableDemo);

#[allow(dead_code)]
impl TableDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TableDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let total_hours = total_hours_of(&TASKS);

        Table::new()
            .child(TableCaption::new().child("Website redesign, this sprint"))
            .child(
                TableHeader::new().child(
                    TableRow::new()
                        .child(TableHead::new().child("Task"))
                        .child(TableHead::new().child("Assignee"))
                        .child(TableHead::new().child("Status"))
                        .child(TableHead::new().child("Due"))
                        .child(
                            TableHead::new()
                                .look(Look::new().text_right())
                                .child("Estimate"),
                        ),
                ),
            )
            .child(TableBody::new().children(TASKS.iter().map(|task| {
                TableRow::new()
                    .key(task.title)
                    .child(
                        TableCell::new()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(task.title),
                    )
                    .child(TableCell::new().child(task.assignee))
                    .child(
                        TableCell::new()
                            .child(Badge::new().variant(task.status_variant).child(task.status)),
                    )
                    .child(TableCell::new().child(task.due))
                    .child(
                        TableCell::new()
                            .look(Look::new().text_right().tabular())
                            .child(format!("{} h", task.hours)),
                    )
            })))
            .child(
                TableFooter::new().child(
                    TableRow::new()
                        .child(TableCell::new().colspan(4).child("Total"))
                        .child(
                            TableCell::new()
                                .look(Look::new().text_right().tabular())
                                .child(format!("{total_hours} h")),
                        ),
                ),
            )
    }
}
