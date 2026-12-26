use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CoffeeIcon, MinusIcon, PlusIcon, ShoppingBagIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::drawer::{
    Drawer, DrawerBody, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader,
    DrawerTitle, DrawerTrigger,
};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::segments::{Segment, Segments};

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-sm items-center gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const TILE: &str = "bg-foreground/[0.06] text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg";

const LINE: &str = "flex justify-between gap-3 text-[13px] tabular-nums";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Line {
    name: &'static str,
    detail: &'static str,
    cents: u32,
    count: u32,
}

const FIRST_LINES: [Line; 3] = [
    Line {
        name: "Flat white",
        detail: "Oat milk",
        cents: 420,
        count: 2,
    },
    Line {
        name: "Cardamom bun",
        detail: "Warm",
        cents: 380,
        count: 1,
    },
    Line {
        name: "Sparkling water",
        detail: "33 cl",
        cents: 250,
        count: 1,
    },
];

const TIPS: [(&str, &str); 4] = [("0", "No tip"), ("5", "5%"), ("10", "10%"), ("15", "15%")];

fn tip_segments() -> Vec<Segment> {
    let segments = TIPS
        .into_iter()
        .map(|(value, label)| Segment::new(value, label));
    segments.collect()
}

fn price_of(cents: u32) -> String {
    let whole = cents / 100;
    let rest = cents % 100;
    format!("${whole}.{rest:02}")
}

fn subtotal_of(lines: &[Line]) -> u32 {
    lines.iter().map(|line| line.cents * line.count).sum()
}

fn tip_of(subtotal: u32, tip: &str) -> u32 {
    let percent: u32 = tip.parse().unwrap_or_default();
    (subtotal * percent + 50) / 100
}

fn count_text_of(lines: &[Line]) -> String {
    let count: u32 = lines.iter().map(|line| line.count).sum();
    count_of(count as usize, "item", None)
}

fn with_one_more(lines: &mut [Line], index: usize) {
    lines[index].count += 1;
}

fn with_one_less(lines: &mut Vec<Line>, index: usize) {
    if lines[index].count > 1 {
        lines[index].count -= 1;
        return;
    }
    lines.remove(index);
}

#[component]
pub fn Drawer01() -> Element {
    let mut lines = use_signal(|| FIRST_LINES.to_vec());
    let mut tip = use_signal(|| "10".to_string());
    let mut is_paid = use_signal(|| false);
    let subtotal = subtotal_of(&lines.read());
    let tip_amount = tip_of(subtotal, &tip.read());
    let total = subtotal + tip_amount;
    let count = count_text_of(&lines.read());
    let is_empty = lines.read().is_empty();
    let trigger = button_variants(ButtonVariant::Default, ButtonSize::Default);
    let restart = move |_: MouseEvent| {
        lines.set(FIRST_LINES.to_vec());
        is_paid.set(false);
    };
    rsx! {
        div { class: CARD,
            span { class: TILE,
                CoffeeIcon { class: "size-5" }
            }
            div { class: "min-w-0 flex-1",
                p { class: "truncate text-sm font-medium", "Order at table 7" }
                p { class: "text-muted-foreground text-xs tabular-nums", "{count}, {price_of(total)}" }
            }
            Drawer {
                DrawerTrigger { class: trigger, "Review order" }
                DrawerContent { class: "max-w-md",
                    AnimatedSize {
                        if is_paid() {
                            div { class: "flex flex-col items-center gap-3 px-5 pt-4 pb-6 text-center",
                                DrawnCheck { tone: DrawnCheckTone::Success, class: "size-10" }
                                DrawerTitle { "Paid {price_of(total)}" }
                                DrawerDescription { "The counter has your order. It comes to table 7 in about eight minutes." }
                                Button { variant: ButtonVariant::Outline, onclick: restart, "Order again" }
                            }
                        } else if is_empty {
                            div { class: "px-5 pb-6",
                                DrawerTitle { class: "sr-only", "Your order" }
                                EmptyState {
                                    title: "Nothing left to pay",
                                    description: "Every item was taken out of this order.",
                                    icon: rsx! {
                                        ShoppingBagIcon {}
                                    },
                                    Button { variant: ButtonVariant::Outline, onclick: restart, "Bring the items back" }
                                }
                            }
                        } else {
                            DrawerHeader {
                                DrawerTitle { "Your order" }
                                DrawerDescription { "Change it here, then pay for the whole table." }
                            }
                            DrawerBody { class: "flex flex-col gap-4",
                                ul { class: "flex flex-col gap-3",
                                    for (index , line) in lines.cloned().into_iter().enumerate() {
                                        li { key: "{line.name}", class: "flex items-center gap-3",
                                            div { class: "min-w-0 flex-1",
                                                p { class: "truncate text-[13px] font-medium", "{line.name}" }
                                                p { class: "text-muted-foreground truncate text-xs", "{line.detail}" }
                                            }
                                            div { class: "flex items-center gap-1",
                                                Button {
                                                    variant: ButtonVariant::Outline,
                                                    size: ButtonSize::IconSm,
                                                    aria_label: "One less {line.name}",
                                                    onclick: move |_| with_one_less(&mut lines.write(), index),
                                                    MinusIcon {}
                                                }
                                                span { class: "w-6 text-center text-[13px] tabular-nums", "{line.count}" }
                                                Button {
                                                    variant: ButtonVariant::Outline,
                                                    size: ButtonSize::IconSm,
                                                    aria_label: "One more {line.name}",
                                                    onclick: move |_| with_one_more(&mut lines.write(), index),
                                                    PlusIcon {}
                                                }
                                            }
                                            span { class: "w-14 text-right text-[13px] tabular-nums",
                                                "{price_of(line.cents * line.count)}"
                                            }
                                        }
                                    }
                                }
                                Segments {
                                    label: "Tip",
                                    value: tip(),
                                    segments: tip_segments(),
                                    on_value_change: move |next: String| tip.set(next),
                                }
                                div { class: "flex flex-col gap-1.5",
                                    p { class: cn(&[LINE, "text-muted-foreground"]),
                                        span { "Items" }
                                        span { "{price_of(subtotal)}" }
                                    }
                                    p { class: cn(&[LINE, "text-muted-foreground"]),
                                        span { "Tip" }
                                        span { "{price_of(tip_amount)}" }
                                    }
                                    p { class: cn(&[LINE, "font-medium"]),
                                        span { "Total" }
                                        span { "aria-live": "polite", "{price_of(total)}" }
                                    }
                                }
                            }
                            DrawerFooter {
                                Button {
                                    size: ButtonSize::Lg,
                                    class: "w-full",
                                    onclick: move |_| is_paid.set(true),
                                    "Pay {price_of(total)}"
                                }
                                DrawerClose { class: button_variants(ButtonVariant::Ghost, ButtonSize::Lg),
                                    "Keep ordering"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
