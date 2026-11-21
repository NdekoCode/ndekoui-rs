use dioxus::prelude::*;

use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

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

const DENSE_HEAD: &str = "h-9 py-2";

const DENSE_CELL: &str = "py-2";

const DENSE_FIGURE: &str = "py-2 text-right tabular-nums";

/// Eight columns of service data in compact rows on a card.
#[component]
pub fn Table06() -> Element {
    let class = format!("{} text-right", DENSE_HEAD);
    let class_2 = format!("{} text-right", DENSE_HEAD);
    let class_3 = format!("{} text-right", DENSE_HEAD);
    rsx! {
        div { class: "bg-card hairline-ring ring-border w-full overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            Table {
                TableHeader {
                    TableRow { class: "hover:bg-transparent",
                        TableHead { class: DENSE_HEAD, "Service" }
                        TableHead { class: DENSE_HEAD, "Region" }
                        TableHead { class: DENSE_HEAD, "Owner" }
                        TableHead { class: DENSE_HEAD, "Runtime" }
                        TableHead { class: DENSE_HEAD, "Plan" }
                        TableHead { class, "Instances" }
                        TableHead { class: class_2, "Uptime" }
                        TableHead { class: class_3, "p95 latency" }
                    }
                }
                TableBody {
                    for service in SERVICES.iter() {
                        TableRow { key: "{service.id}",
                            TableCell { class: format!("{} font-medium", DENSE_CELL), "{service.name}" }
                            TableCell { class: format!("{} text-muted-foreground", DENSE_CELL),
                                "{service.region}"
                            }
                            TableCell { class: DENSE_CELL, "{service.owner}" }
                            TableCell { class: DENSE_CELL, "{service.runtime}" }
                            TableCell { class: DENSE_CELL, "{service.plan}" }
                            TableCell { class: DENSE_FIGURE, "{service.instances}" }
                            TableCell { class: DENSE_FIGURE, "{service.uptime}" }
                            TableCell { class: DENSE_FIGURE, "{service.latency}" }
                        }
                    }
                }
            }
        }
    }
}
