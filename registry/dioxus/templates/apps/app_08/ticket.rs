use dioxus::prelude::*;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::looks::PANEL_TITLE;
use super::model::{Desk, OrderKind, Side};

const SHARES_OF_MOST: [i64; 4] = [25, 50, 75, 100];

fn side_segments() -> Vec<Segment> {
    vec![
        Segment::new(Side::Buy.id(), Side::Buy.label()),
        Segment::new(Side::Sell.id(), Side::Sell.label()),
    ]
}

fn kind_segments() -> Vec<Segment> {
    vec![
        Segment::new(OrderKind::Market.id(), "Market"),
        Segment::new(OrderKind::Limit.id(), "Limit"),
    ]
}

#[component]
pub fn Ticket(desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let side = desk.read().side;
    let kind = desk.read().kind;
    let shares = desk.read().shares.clone();
    let shares_error = desk.read().shares_error.clone();
    let limit = desk.read().limit.clone();
    let limit_error = desk.read().limit_error.clone();
    let hint = desk.read().ticket_hint();
    let estimate = desk.read().estimate();
    let submit_label = desk.read().submit_label();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        desk.write().submit();
    };
    rsx! {
        h2 { class: PANEL_TITLE, "Order ticket" }
        form { novalidate: true, onsubmit: submit, class: "flex flex-col gap-3 px-3 pb-3",
            div { class: "grid grid-cols-2 gap-2",
                Segments {
                    label: "Side",
                    value: side.id(),
                    segments: side_segments(),
                    on_value_change: move |id: String| desk.write().change_side(&id),
                    class: "w-full",
                    item_class: "flex-1",
                }
                Segments {
                    label: "Order type",
                    value: kind.id(),
                    segments: kind_segments(),
                    on_value_change: move |id: String| desk.write().change_kind(&id),
                    class: "w-full",
                    item_class: "flex-1",
                }
            }
            Field { invalid: shares_error.is_some(), class: "gap-0",
                FieldLabel { class: "mb-1.5", "Shares" }
                Input {
                    value: shares,
                    inputmode: "numeric",
                    autocomplete: "off",
                    class: "tabular-nums",
                    on_value_change: move |text: String| desk.write().change_shares(text),
                }
                ErrorPresence { error: shares_error }
            }
            div { role: "group", "aria-label": "Part of what you can trade", class: "grid grid-cols-4 gap-1",
                for percent in SHARES_OF_MOST {
                    Button {
                        key: "{percent}",
                        r#type: "button",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        onclick: move |_| desk.write().use_share(percent),
                        "{percent}%"
                    }
                }
            }
            if kind == OrderKind::Limit {
                Field { invalid: limit_error.is_some(), class: "gap-0",
                    FieldLabel { class: "mb-1.5", "Limit price" }
                    Input {
                        value: limit,
                        inputmode: "decimal",
                        autocomplete: "off",
                        class: "tabular-nums",
                        on_value_change: move |text: String| desk.write().change_limit(text),
                    }
                    ErrorPresence { error: limit_error }
                }
            }
            div { class: "flex flex-col gap-1 text-xs",
                p { class: "flex justify-between",
                    span { class: "text-muted-foreground", "Estimated total" }
                    span { class: "font-medium tabular-nums", "{estimate}" }
                }
                p { class: "text-muted-foreground tabular-nums", "{hint}" }
            }
            Button { r#type: "submit", class: "w-full", "{submit_label}" }
        }
    }
}
