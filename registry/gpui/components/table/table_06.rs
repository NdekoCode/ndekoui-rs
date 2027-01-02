use ndekoui_gpui::prelude::*;

use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

#[derive(Clone)]
struct Service {
    id: &'static str,
    name: &'static str,
    region: &'static str,
    owner: &'static str,
    runtime: &'static str,
    plan: &'static str,
    instances: i32,
    uptime: &'static str,
    latency: &'static str,
}

const SERVICES: &[Service] = &[
    Service {
        id: "1",
        name: "api-gateway",
        region: "eu-west-1",
        owner: "Anna Novak",
        runtime: "Node 22",
        plan: "Pro",
        instances: 4,
        uptime: "99.98%",
        latency: "182 ms",
    },
    Service {
        id: "2",
        name: "billing-worker",
        region: "us-east-1",
        owner: "Jordan Hayes",
        runtime: "Go 1.24",
        plan: "Pro",
        instances: 2,
        uptime: "99.95%",
        latency: "96 ms",
    },
    Service {
        id: "3",
        name: "search-index",
        region: "eu-central-1",
        owner: "Kenji Watanabe",
        runtime: "Rust 1.86",
        plan: "Scale",
        instances: 6,
        uptime: "99.99%",
        latency: "41 ms",
    },
    Service {
        id: "4",
        name: "media-resizer",
        region: "ap-south-1",
        owner: "Lina Haddad",
        runtime: "Python 3.13",
        plan: "Starter",
        instances: 1,
        uptime: "99.71%",
        latency: "310 ms",
    },
    Service {
        id: "5",
        name: "notifications",
        region: "us-west-2",
        owner: "Ama Mensah",
        runtime: "Node 22",
        plan: "Pro",
        instances: 3,
        uptime: "99.93%",
        latency: "128 ms",
    },
];

fn dense_head_look() -> Look {
    Look::new().h_9().py_2()
}

fn dense_cell_look() -> Look {
    Look::new().py_2()
}

fn dense_figure_look() -> Look {
    Look::new().py_2().text_right().tabular()
}

pub struct Table06 {
    key: Key,
}

component!(Table06);
ndekoui_gpui::default_new!(Table06);

#[allow(dead_code)]
impl Table06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([dense_head_look(), Look::new().text_right()]);
        let look_2 = cn([dense_head_look(), Look::new().text_right()]);
        let look_3 = cn([dense_head_look(), Look::new().text_right()]);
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
                                .child(TableHead::new().look(dense_head_look()).child("Service"))
                                .child(TableHead::new().look(dense_head_look()).child("Region"))
                                .child(TableHead::new().look(dense_head_look()).child("Owner"))
                                .child(TableHead::new().look(dense_head_look()).child("Runtime"))
                                .child(TableHead::new().look(dense_head_look()).child("Plan"))
                                .child(TableHead::new().look(look).child("Instances"))
                                .child(TableHead::new().look(look_2).child("Uptime"))
                                .child(TableHead::new().look(look_3).child("p95 latency")),
                        ),
                    )
                    .child(TableBody::new().children(SERVICES.iter().map(|service| {
                        TableRow::new()
                            .key(service.id)
                            .child(
                                TableCell::new()
                                    .look(cn([
                                        dense_cell_look(),
                                        Look::new().font_weight(FontWeight::MEDIUM),
                                    ]))
                                    .child(service.name),
                            )
                            .child(
                                TableCell::new()
                                    .look(cn([
                                        dense_cell_look(),
                                        Look::new().text_color(theme().muted_foreground),
                                    ]))
                                    .child(service.region),
                            )
                            .child(
                                TableCell::new()
                                    .look(dense_cell_look())
                                    .child(service.owner),
                            )
                            .child(
                                TableCell::new()
                                    .look(dense_cell_look())
                                    .child(service.runtime),
                            )
                            .child(TableCell::new().look(dense_cell_look()).child(service.plan))
                            .child(
                                TableCell::new()
                                    .look(dense_figure_look())
                                    .child(service.instances.to_string()),
                            )
                            .child(
                                TableCell::new()
                                    .look(dense_figure_look())
                                    .child(service.uptime),
                            )
                            .child(
                                TableCell::new()
                                    .look(dense_figure_look())
                                    .child(service.latency),
                            )
                    }))),
            )
    }
}
