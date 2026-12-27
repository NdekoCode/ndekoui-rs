use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{EyeIcon, EyeOffIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::format::money_of;
use super::model::{PERIODS, Page, TokenRow, Wallet};
use super::parts::{CARD, TokenMark};

fn period_segments() -> Vec<Segment> {
    let periods = PERIODS.iter();
    let segments = periods.map(|period| Segment::new(period.0, period.0));
    segments.collect()
}

fn change_look_of(is_up: bool) -> &'static str {
    if is_up {
        return "text-success-foreground text-xs";
    }
    "text-destructive-ink text-xs"
}

fn eye_label_of(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "Show amounts";
    }
    "Hide amounts"
}

#[component]
fn TokenButton(row: TokenRow, on_pick: EventHandler<usize>) -> Element {
    let index = row.index;
    let label = format!("Send {}", row.token.name);
    rsx! {
        li {
            button {
                r#type: "button",
                title: label,
                onclick: move |_| on_pick.call(index),
                class: "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]",
                TokenMark { token: row.token }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate font-medium", "{row.token.name}" }
                    span { class: "text-muted-foreground truncate text-xs tabular-nums", "{row.amount}" }
                }
                span { class: "flex flex-col text-end tabular-nums",
                    span { class: "font-medium", "{row.worth}" }
                    span { class: change_look_of(row.is_up), "{row.change}" }
                }
            }
        }
    }
}

#[component]
pub fn HomePage(wallet: Signal<Wallet>) -> Element {
    let mut wallet = wallet;
    let total = money_of(wallet.read().total());
    let shown_total = wallet.read().masked(total);
    let change = wallet.read().period_text();
    let is_up = wallet.read().period_change() >= 0;
    let is_hidden = wallet.read().is_hidden;
    let curve = wallet.read().curve();
    let period = wallet.read().period_label();
    let rows = wallet.read().token_rows();
    rsx! {
        section { "aria-label": "Balance", class: cn(&[CARD, "overflow-hidden"]),
            div { class: "flex items-start justify-between gap-3 px-4 pt-4",
                div { class: "flex min-w-0 flex-col gap-1",
                    h1 { class: "text-muted-foreground text-xs", "Total balance" }
                    p { class: "text-3xl font-semibold tabular-nums", "{shown_total}" }
                    p { class: cn(&["tabular-nums", change_look_of(is_up)]), "{change}" }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: eye_label_of(is_hidden),
                    onclick: move |_| wallet.write().toggle_hidden(),
                    if is_hidden {
                        EyeOffIcon {}
                    } else {
                        EyeIcon {}
                    }
                }
            }
            svg {
                "viewBox": "0 0 100 40",
                "preserveAspectRatio": "none",
                "aria-hidden": "true",
                class: "mt-4 block h-32 w-full",
                path { "d": curve.area, class: "fill-primary/10" }
                path {
                    "d": curve.line,
                    "vector-effect": "non-scaling-stroke",
                    class: "stroke-primary fill-none stroke-[1.5px]",
                }
            }
            div { class: "flex justify-center p-3",
                Segments {
                    label: "Period",
                    value: period,
                    segments: period_segments(),
                    on_value_change: move |label: String| wallet.write().change_days(&label),
                }
            }
        }
        div { class: "grid grid-cols-3 gap-2",
            Button { onclick: move |_| wallet.write().go_to(Page::Send), "Send" }
            Button {
                variant: ButtonVariant::Secondary,
                onclick: move |_| wallet.write().go_to(Page::Receive),
                "Receive"
            }
            Button {
                variant: ButtonVariant::Secondary,
                onclick: move |_| wallet.write().go_to(Page::Swap),
                "Swap"
            }
        }
        section { "aria-label": "Tokens", class: cn(&[CARD, "p-1"]),
            ul {
                for row in rows {
                    TokenButton {
                        key: "{row.index}",
                        row,
                        on_pick: move |index: usize| wallet.write().send_token(index),
                    }
                }
            }
        }
    }
}
