//! The five steps of ndekoui's Horizontal Scroll page, as
//! `app/docs/horizontal-scroll/horizontal-scroll-progress.tsx` draws them,
//! with a bar that shows how far the row has gone.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    BellIcon, CalendarIcon, CreditCardIcon, Icon, IconProps, StoreIcon, UsersIcon,
};
use ndekoui_dioxus::motion::use_scroll_container;

use crate::components::core::horizontal_scroll::HorizontalScroll;

#[derive(Clone, Copy)]
struct Step {
    title: &'static str,
    description: &'static str,
    icon: Icon,
}

const STEPS: [Step; 5] = [
    Step {
        title: "Draw the street",
        description: "Place every pitch on the map of the street, with its size and whether it is covered",
        icon: StoreIcon,
    },
    Step {
        title: "Pick the Saturdays",
        description: "Choose the market days of the season and the time traders can set up",
        icon: CalendarIcon,
    },
    Step {
        title: "Invite the traders",
        description: "Send one link to last season’s traders, who keep their usual pitch",
        icon: UsersIcon,
    },
    Step {
        title: "Collect the fees",
        description: "Traders pay at the end of the week, once they have seen the forecast",
        icon: CreditCardIcon,
    },
    Step {
        title: "Plan for rain",
        description: "One switch moves everyone to a covered pitch and sends them the new time",
        icon: BellIcon,
    },
];

fn step_card((index, step): (usize, Step)) -> Element {
    let number = index + 1;
    let total = STEPS.len();
    let position = format!("Step {number} of {total}");
    let icon_props = IconProps {
        class: Some("size-4".to_string()),
        ..Default::default()
    };

    rsx! {
        article {
            key: "{step.title}",
            class: "bg-foreground/[0.04] flex h-[220px] w-[232px] shrink-0 flex-col justify-between rounded-xl p-4",
            div {
                class: "flex items-center justify-between",
                span {
                    class: "gem-plate grid size-8 place-items-center rounded-md [--gem:var(--primary)]",
                    {(step.icon)(icon_props)}
                }
                span {
                    class: "text-muted-foreground text-xs tabular-nums",
                    {position}
                }
            }
            div {
                class: "flex flex-col gap-1",
                h3 {
                    class: "text-foreground text-sm font-medium",
                    {step.title}
                }
                p {
                    class: "text-muted-foreground text-[13px]",
                    {step.description}
                }
            }
        }
    }
}

#[component]
pub fn HorizontalScrollProgress() -> Element {
    let container_ref = use_scroll_container();
    let steps = STEPS.into_iter().enumerate();

    rsx! {
        div {
            "data-ndekoui-scroll": container_ref.mark(),
            onmounted: move |event| container_ref.on_mounted(event),
            class: "relative h-[440px] w-full overflow-y-auto rounded-xl",
            div {
                class: "flex h-[200px] flex-col items-center justify-center gap-1 px-6 text-center",
                h2 {
                    class: "text-foreground text-base font-semibold text-balance",
                    "Open a market season in five steps"
                }
                p {
                    class: "text-muted-foreground text-[13px]",
                    "Harbor Lane organisers set it up on a Sunday evening"
                }
            }
            HorizontalScroll {
                container_ref,
                frame_class: "h-[440px]",
                show_progress: true,
                aria_label: "Steps to open a market season",
                {steps.map(step_card)}
            }
            div {
                class: "text-muted-foreground flex h-[200px] items-center justify-center text-[13px]",
                "The season is open"
            }
        }
    }
}
