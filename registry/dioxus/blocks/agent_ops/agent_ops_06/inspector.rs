use dioxus::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::json_view::JsonView;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

use super::data::{Delivery, DeliveryStatus, headers_of, payload_of};
use super::session::{InspectorTab, tab_of};

const INSPECTOR: &str =
    "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col gap-3 rounded-lg p-3";

const RESPONSE_BODY: &str = "bg-card dark:bg-foreground/[0.04] hairline-ring ring-foreground/10 block rounded-md px-2.5 py-2 font-mono text-xs break-all";

const JSON: &str = "bg-card dark:bg-foreground/[0.04] max-h-56";

pub fn code_variant_of(status: DeliveryStatus) -> BadgeVariant {
    match status {
        DeliveryStatus::Done => BadgeVariant::Success,
        DeliveryStatus::Failed => BadgeVariant::Destructive,
        DeliveryStatus::Pending => BadgeVariant::Info,
    }
}

/// 200, 500, or Sending while the endpoint has not answered.
pub fn code_word_of(delivery: &Delivery) -> String {
    let Some(code) = delivery.code else {
        return String::from("Sending");
    };
    code.to_string()
}

fn code_phrase_of(delivery: &Delivery) -> String {
    match delivery.code {
        None => String::from("Sending"),
        Some(200) => String::from("200 OK"),
        Some(500) => String::from("500 Internal Server Error"),
        Some(code) => code.to_string(),
    }
}

fn attempt_word_of(attempt: u32) -> String {
    if attempt == 1 {
        return String::from("First attempt");
    }
    format!("Attempt {attempt}")
}

fn timing_of(delivery: &Delivery) -> String {
    let attempt = attempt_word_of(delivery.attempt);
    let Some(ms) = delivery.ms else {
        return attempt;
    };
    format!("{attempt} · {ms} ms")
}

fn response_body_of(delivery: &Delivery) -> &'static str {
    if delivery.status == DeliveryStatus::Pending {
        return "Waiting for the endpoint to answer";
    }
    delivery.response_body
}

/// What the endpoint answered, and the payload and headers that were sent.
#[component]
pub fn Inspector(
    delivery: Delivery,
    tab: InspectorTab,
    on_tab_change: EventHandler<InspectorTab>,
) -> Element {
    let code_phrase = code_phrase_of(&delivery);
    let response_body = response_body_of(&delivery);
    let timing = timing_of(&delivery);
    let payload = payload_of(&delivery);
    let headers = headers_of(&delivery);
    let change_tab = move |next: String| {
        let Some(found) = tab_of(&next) else {
            return;
        };
        on_tab_change.call(found);
    };

    rsx! {
        div { class: INSPECTOR,
            div { class: "flex flex-col gap-2",
                div { class: "flex flex-wrap items-center gap-x-2.5 gap-y-1",
                    h3 { class: "text-[13px] font-medium", "Response" }
                    Badge {
                        variant: code_variant_of(delivery.status),
                        class: "transition-colors duration-300",
                        Swap { swap_key: code_phrase.clone(), "{code_phrase}" }
                    }
                    span { class: "text-muted-foreground text-xs tabular-nums", "{timing}" }
                }
                code { class: RESPONSE_BODY,
                    Swap { swap_key: response_body, "{response_body}" }
                }
            }
            Tabs {
                value: tab.value(),
                on_value_change: change_tab,
                class: "gap-2",
                TabsList {
                    variant: TabsListVariant::Segmented,
                    aria_label: "What was sent",
                    TabsTab { value: "payload", "Payload" }
                    TabsTab { value: "headers", "Headers" }
                }
                AnimatedSize {
                    TabsPanel { value: "payload",
                        JsonView { value: payload, class: JSON }
                    }
                    TabsPanel { value: "headers",
                        JsonView { value: headers, class: JSON }
                    }
                }
            }
        }
    }
}
