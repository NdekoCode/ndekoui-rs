use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    CandlestickChartIcon, Icon, IconProps, ListIcon, ListOrderedIcon, PauseIcon, PlayIcon,
    ReceiptIcon, WalletIcon,
};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::format::{money_of, signed_money_of};
use super::looks::move_look_of;
use super::model::{Desk, PANES, Pane};

const TAB: &str = "flex min-w-0 flex-1 cursor-pointer flex-col items-center gap-1 rounded-md py-1.5 text-xs font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25 [&_svg]:size-5";

fn tab_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-primary-ink";
    }
    "text-muted-foreground"
}

fn icon_of(pane: Pane) -> Icon {
    match pane {
        Pane::Markets => ListIcon,
        Pane::Chart => CandlestickChartIcon,
        Pane::Book => ListOrderedIcon,
        Pane::Trade => ReceiptIcon,
        Pane::Account => WalletIcon,
    }
}

fn running_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Pause prices";
    }
    "Resume prices"
}

#[component]
fn Figure(
    label: &'static str,
    value: String,
    look: &'static str,
    #[props(default)] class: &'static str,
) -> Element {
    rsx! {
        div { class: cn(&["flex flex-col leading-tight", class]),
            dt { class: "text-muted-foreground text-xs", "{label}" }
            dd { class: cn(&["text-[13px] font-medium tabular-nums", look]), "{value}" }
        }
    }
}

#[component]
pub fn DeskHeader(desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let equity = money_of(desk.read().equity());
    let power = money_of(desk.read().buying_power());
    let gain = desk.read().open_gain();
    let realized = desk.read().realized;
    let is_running = desk.read().is_running;
    rsx! {
        header { class: "bg-card flex shrink-0 flex-wrap items-center gap-x-4 gap-y-1.5 rounded-lg px-3 py-2 @lg:flex-nowrap",
            h1 { class: "sr-only", "Trading desk" }
            dl { class: "flex min-w-0 flex-1 basis-[calc(100%-4rem)] items-center gap-5 overflow-hidden @lg:basis-0",
                Figure { label: "Equity", value: equity, look: "" }
                Figure { label: "Open gain", value: signed_money_of(gain), look: move_look_of(gain >= 0) }
                Figure {
                    label: "Closed gain",
                    value: signed_money_of(realized),
                    look: move_look_of(realized >= 0),
                    class: "hidden @2xl:flex",
                }
                Figure { label: "Buying power", value: power, look: "", class: "hidden @2xl:flex" }
            }
            Badge { variant: BadgeVariant::Secondary, class: "order-last @lg:order-none", "Simulated prices" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                aria_label: running_label_of(is_running),
                onclick: move |_| desk.write().toggle_running(),
                if is_running {
                    PauseIcon {}
                } else {
                    PlayIcon {}
                }
            }
        }
    }
}

#[component]
pub fn PaneTabs(desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let shown = desk.read().pane;
    rsx! {
        nav {
            "aria-label": "Panels",
            class: "bg-card flex shrink-0 gap-1 rounded-lg px-1 py-1 @5xl:hidden",
            for pane in PANES {
                button {
                    key: "{pane.label()}",
                    r#type: "button",
                    "aria-pressed": "{pane == shown}",
                    onclick: move |_| desk.write().show_pane(pane),
                    class: cn(&[TAB, tab_look_of(pane == shown)]),
                    {icon_of(pane)(IconProps::default())}
                    "{pane.label()}"
                }
            }
        }
    }
}
