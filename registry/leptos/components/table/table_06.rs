use leptos::prelude::*;

use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

struct Service {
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

fn service_of(service: &Service) -> impl IntoView + use<> {
    let class = format!("{} font-medium", DENSE_CELL);
    let text = service.name;
    let class_2 = format!("{} text-muted-foreground", DENSE_CELL);
    let text_2 = service.region;
    let text_3 = service.owner;
    let text_4 = service.runtime;
    let text_5 = service.plan;
    let text_6 = service.instances;
    let text_7 = service.uptime;
    let text_8 = service.latency;
    view! {
        <TableRow>
            <TableCell class=class>{text}</TableCell>
            <TableCell class=class_2>{text_2}</TableCell>
            <TableCell class=DENSE_CELL>{text_3}</TableCell>
            <TableCell class=DENSE_CELL>{text_4}</TableCell>
            <TableCell class=DENSE_CELL>{text_5}</TableCell>
            <TableCell class=DENSE_FIGURE>{text_6}</TableCell>
            <TableCell class=DENSE_FIGURE>{text_7}</TableCell>
            <TableCell class=DENSE_FIGURE>{text_8}</TableCell>
        </TableRow>
    }
}

/// Eight columns of service data in compact rows on a card.
#[component]
pub fn Table06() -> impl IntoView {
    let services = SERVICES.iter().map(service_of);
    let services = services.collect_view();
    let class = format!("{} text-right", DENSE_HEAD);
    let class_2 = format!("{} text-right", DENSE_HEAD);
    let class_3 = format!("{} text-right", DENSE_HEAD);
    view! {
        <div
            class="bg-card hairline-ring ring-border w-full overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <Table>
                <TableHeader>
                    <TableRow class="hover:bg-transparent">
                        <TableHead class=DENSE_HEAD>"Service"</TableHead>
                        <TableHead class=DENSE_HEAD>"Region"</TableHead>
                        <TableHead class=DENSE_HEAD>"Owner"</TableHead>
                        <TableHead class=DENSE_HEAD>"Runtime"</TableHead>
                        <TableHead class=DENSE_HEAD>"Plan"</TableHead>
                        <TableHead class=class>"Instances"</TableHead>
                        <TableHead class=class_2>"Uptime"</TableHead>
                        <TableHead class=class_3>"p95 latency"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>{services}</TableBody>
            </Table>
        </div>
    }
}
