//! The usage cards of ndekoui's Magic Card page, as
//! `app/docs/magic-card/magic-card-usage.tsx` draws them.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{DatabaseIcon, Icon, IconProps, UsersIcon};

use crate::components::core::magic_card::MagicCard;

struct Usage {
    title: &'static str,
    used: &'static str,
    limit: &'static str,
    share: f64,
    icon: Icon,
}

const USAGE: [Usage; 2] = [
    Usage {
        title: "Storage",
        used: "38.2 GB",
        limit: "of 100 GB",
        share: 0.38,
        icon: DatabaseIcon,
    },
    Usage {
        title: "Seats",
        used: "14",
        limit: "of 20 seats",
        share: 0.7,
        icon: UsersIcon,
    },
];

fn usage_card_of(item: Usage) -> Element {
    let share = item.share * 100.0;
    let percent = share.round();
    let bar_label = format!("{} used", item.title);
    let bar_style = format!("width:{percent}%");
    let icon_props = IconProps {
        class: Some("text-muted-foreground size-4".to_string()),
        ..Default::default()
    };
    let icon = (item.icon)(icon_props);

    rsx! {
        MagicCard { class: "p-4",
            div { class: "flex items-center gap-2",
                {icon}
                h3 { class: "text-sm font-medium",
                    {item.title}
                }
            }
            p { class: "mt-3 text-2xl font-semibold tabular-nums",
                {item.used}
            }
            p { class: "text-muted-foreground text-xs",
                {item.limit}
            }
            div {
                role: "progressbar",
                "aria-label": bar_label,
                "aria-valuenow": percent.to_string(),
                "aria-valuemin": "0",
                "aria-valuemax": "100",
                class: "bg-foreground/[0.06] mt-4 h-1.5 overflow-hidden rounded-full",
                div { class: "bg-primary h-full rounded-full", style: bar_style }
            }
        }
    }
}

#[component]
pub fn MagicCardUsage() -> Element {
    rsx! {
        div { class: "grid w-full max-w-xl gap-4 p-6 sm:grid-cols-2",
            for item in USAGE {
                {usage_card_of(item)}
            }
            p { class: "text-muted-foreground text-xs sm:col-span-2", "Illustrative figures" }
        }
    }
}
