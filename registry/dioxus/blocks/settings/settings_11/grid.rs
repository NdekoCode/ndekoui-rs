use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BellIcon, IconProps, MailIcon, SmartphoneIcon};

use crate::components::ui::checkbox::Checkbox;

use super::model::{CHANNELS, Channel, EVENTS, GROUPS, Matrix, Reach, rows_in};

const COLUMNS: &str = "grid grid-cols-[minmax(0,1fr)_repeat(3,3rem)] items-center gap-x-1 @xl:grid-cols-[minmax(0,1fr)_repeat(3,6rem)]";

fn channel_icon_of(channel: Channel) -> Element {
    match channel {
        Channel::App => BellIcon(IconProps::default()),
        Channel::Email => MailIcon(IconProps::default()),
        Channel::Phone => SmartphoneIcon(IconProps::default()),
    }
}

#[component]
fn ChannelHead(channel: Channel, matrix: Signal<Matrix>) -> Element {
    let mut matrix = matrix;
    let reach = matrix.read().column(channel);
    let is_paused = matrix.read().is_paused;
    rsx! {
        div { class: "flex flex-col items-center gap-1.5 text-center",
            span { "aria-hidden": "true", class: "text-muted-foreground [&_svg]:size-4", {channel_icon_of(channel)} }
            span { class: "text-xs font-medium @xl:hidden", "{channel.short()}" }
            span { class: "hidden text-xs font-medium @xl:block", "{channel.label()}" }
            Checkbox {
                checked: reach == Reach::All,
                indeterminate: reach == Reach::Some,
                disabled: is_paused,
                aria_label: "All events: {channel.label()}",
                on_checked_change: move |_: bool| matrix.write().toggle_column(channel),
            }
        }
    }
}

#[component]
fn EventRow(row: usize, matrix: Signal<Matrix>) -> Element {
    let mut matrix = matrix;
    let event = &EVENTS[row];
    rsx! {
        li { class: cn(&[COLUMNS, "hover:bg-foreground/[0.02] -mx-2 rounded-lg px-2 py-2.5 transition-colors duration-150"]),
            div { class: "min-w-0 pr-2",
                p { class: "text-[13px] font-medium", "{event.label}" }
                p { class: "text-muted-foreground text-xs", "{event.hint}" }
            }
            for channel in CHANNELS {
                span { key: "{channel.label()}", class: "flex justify-center",
                    Checkbox {
                        checked: matrix.read().is_on(row, channel),
                        disabled: !matrix.read().can_change(row, channel),
                        aria_label: "{event.label}: {channel.label()}",
                        on_checked_change: move |_: bool| matrix.write().toggle(row, channel),
                    }
                }
            }
        }
    }
}

#[component]
pub fn MatrixGrid(matrix: Signal<Matrix>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-5",
            div { class: COLUMNS,
                p { class: "text-muted-foreground self-end text-xs", "Tell me when" }
                for channel in CHANNELS {
                    ChannelHead { key: "{channel.label()}", channel, matrix }
                }
            }
            for group in GROUPS {
                section { key: "{group}", "aria-label": group, class: "flex flex-col",
                    h2 { class: "text-muted-foreground pb-1 text-xs font-medium", "{group}" }
                    ul {
                        for row in rows_in(group) {
                            EventRow { key: "{row}", row, matrix }
                        }
                    }
                }
            }
        }
    }
}
