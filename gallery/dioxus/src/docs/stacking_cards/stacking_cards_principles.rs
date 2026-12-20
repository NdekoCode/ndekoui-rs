//! The design review of ndekoui's Stacking Cards page, as
//! `app/docs/stacking-cards/stacking-cards-principles.tsx` draws it: four
//! habits, one card over the other.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FileTextIcon, Icon, IconProps, PencilIcon, SearchIcon, UsersIcon};
use ndekoui_dioxus::motion::use_scroll_container;

use crate::components::core::stacking_cards::{StackingCard, StackingCards};

#[derive(Clone, Copy)]
struct Principle {
    title: &'static str,
    text: &'static str,
    icon: Icon,
}

const PRINCIPLES: [Principle; 4] = [
    Principle {
        title: "Read the brief again",
        text: "Before anyone comments on a screen, someone reads the problem out loud. Half of the feedback answers a question nobody asked.",
        icon: FileTextIcon,
    },
    Principle {
        title: "Fill it with real data",
        text: "Long names, empty lists, a price with six digits. A design that only works with the sample data is not finished.",
        icon: SearchIcon,
    },
    Principle {
        title: "Remove one thing",
        text: "Every review ends with one element taken out. If nobody misses it a week later, it stays out.",
        icon: PencilIcon,
    },
    Principle {
        title: "Show five people",
        text: "Five people who were not in the room try it while we watch, without a word from us.",
        icon: UsersIcon,
    },
];

fn principle_card((index, principle): (usize, Principle)) -> Element {
    let number = index + 1;
    let total = PRINCIPLES.len();
    let position = format!("{number} of {total}");
    let icon_props = IconProps {
        class: Some("size-4".to_string()),
        ..Default::default()
    };

    rsx! {
        StackingCard {
            key: "{principle.title}",
            class: "bg-card hairline-ring ring-border max-w-md rounded-2xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            article {
                class: "flex h-[220px] flex-col justify-between p-6",
                div {
                    class: "flex items-center justify-between",
                    span {
                        class: "gem-plate grid size-9 place-items-center rounded-lg [--gem:var(--primary)]",
                        {(principle.icon)(icon_props)}
                    }
                    span {
                        class: "text-muted-foreground text-xs tabular-nums",
                        {position}
                    }
                }
                div {
                    class: "flex flex-col gap-1.5",
                    h3 {
                        class: "text-foreground text-base font-semibold",
                        {principle.title}
                    }
                    p {
                        class: "text-muted-foreground text-[13px]",
                        {principle.text}
                    }
                }
            }
        }
    }
}

#[component]
pub fn StackingCardsPrinciples() -> Element {
    let container_ref = use_scroll_container();
    let principles = PRINCIPLES.into_iter().enumerate();

    rsx! {
        div {
            "data-ndekoui-scroll": container_ref.mark(),
            onmounted: move |event| container_ref.on_mounted(event),
            class: "relative h-[400px] w-full overflow-y-auto rounded-xl px-4 sm:px-8",
            div {
                class: "flex h-[120px] flex-col justify-end gap-1 pb-2 text-center",
                h2 {
                    class: "text-foreground text-base font-semibold text-balance",
                    "How we review a design"
                }
            }
            StackingCards {
                container_ref,
                frame_class: "h-[400px]",
                peek: 12.0,
                {principles.map(principle_card)}
            }
            div {
                class: "h-[160px]",
            }
        }
    }
}
