use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CheckIcon;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::model::{STEPS, Shop, Stage};

const DOT: &str = "flex size-5 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200 [&_svg]:size-3";

const BAR: &str = "bg-primary block h-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none rtl:origin-right";

const CARD: &str = "outline-none bg-foreground/[0.035] rounded-xl p-4";

fn dot_look_of(is_reached: bool) -> &'static str {
    if is_reached {
        return "bg-primary text-primary-foreground";
    }
    "bg-foreground/[0.08] text-muted-foreground"
}

fn label_look_of(is_reached: bool) -> &'static str {
    if is_reached {
        return "text-foreground text-xs";
    }
    "text-muted-foreground text-xs"
}

fn bar_look_of(is_filled: bool) -> &'static str {
    if is_filled {
        return "scale-x-100";
    }
    "scale-x-0"
}

fn current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("step");
    }
    None
}

fn is_reached(stage: Stage, place: usize) -> bool {
    let is_live = stage != Stage::Cancelled;
    is_live && place <= stage.place()
}

#[component]
pub fn StepTrack(stage: Stage) -> Element {
    rsx! {
        ol { "aria-label": "Fulfilment steps", class: "grid grid-cols-4",
            for (place , step) in STEPS.into_iter().enumerate() {
                li {
                    key: "{step.id()}",
                    "aria-current": current_of(step == stage),
                    class: "relative flex flex-col items-center gap-1.5",
                    if place > 0 {
                        span {
                            "aria-hidden": "true",
                            class: "bg-foreground/10 absolute end-[calc(50%+0.875rem)] top-2.5 h-0.5 w-[calc(100%-1.75rem)] -translate-y-1/2 overflow-hidden rounded-full",
                            span { class: cn(&[BAR, bar_look_of(is_reached(stage, place))]) }
                        }
                    }
                    span { class: cn(&[DOT, dot_look_of(is_reached(stage, place))]),
                        if place < stage.place() {
                            CheckIcon {}
                        } else {
                            "{place + 1}"
                        }
                    }
                    span { class: label_look_of(is_reached(stage, place)), "{step.label()}" }
                }
            }
        }
    }
}

#[component]
fn PackStep(shop: Signal<Shop>) -> Element {
    let mut shop = shop;
    let can_pack = shop.read().can_pack();
    let hint = shop.read().pack_hint();
    rsx! {
        p { class: "text-[13px] font-medium", "Pick and pack" }
        p { "aria-live": "polite", class: "text-muted-foreground text-xs", "{hint}" }
        div { class: "mt-3 flex flex-wrap gap-2",
            Button {
                disabled: !can_pack,
                onclick: move |_| shop.write().pack(),
                "Mark as packed"
            }
            Button {
                variant: ButtonVariant::Ghost,
                onclick: move |_| shop.write().cancel(),
                "Cancel order"
            }
        }
    }
}

#[component]
fn ShipStep(shop: Signal<Shop>) -> Element {
    let mut shop = shop;
    let error = shop.read().tracking_error.clone();
    let draft = shop.read().tracking_draft.clone();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        shop.write().ship();
    };
    rsx! {
        form { novalidate: true, onsubmit: submit, class: "flex flex-col gap-3",
            Field { invalid: error.is_some(), class: "gap-0",
                FieldLabel { class: "mb-1.5", "Tracking number" }
                Input {
                    value: draft,
                    placeholder: "FMP48215500",
                    autocomplete: "off",
                    on_value_change: move |text: String| shop.write().change_tracking(text),
                }
                ErrorPresence { error }
            }
            div { class: "flex flex-wrap gap-2",
                Button { r#type: "submit", "Mark as shipped" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| shop.write().cancel(),
                    "Cancel and restock"
                }
            }
        }
    }
}

#[component]
fn SettledStep(
    title: &'static str,
    #[props(into)] line: String,
    action: Option<&'static str>,
    on_action: EventHandler<()>,
) -> Element {
    rsx! {
        p { class: "text-[13px] font-medium", "{title}" }
        p { class: "text-muted-foreground text-xs text-pretty", "{line}" }
        if let Some(action) = action {
            Button {
                variant: ButtonVariant::Outline,
                class: "mt-3",
                onclick: move |_| on_action.call(()),
                "{action}"
            }
        }
    }
}

#[component]
pub fn FulfilmentCard(shop: Signal<Shop>) -> Element {
    let mut shop = shop;
    let current = shop.read().current().cloned();
    let Some(order) = current else {
        return rsx! {};
    };
    let tracking = order.tracking.unwrap_or_default();
    rsx! {
        div { tabindex: "-1", "data-fulfilment": "true", class: CARD,
            AnimatedSize { content_class: "flex flex-col gap-0.5",
                match order.stage {
                    Stage::New => rsx! {
                        PackStep { shop }
                    },
                    Stage::Packed => rsx! {
                        ShipStep { shop }
                    },
                    Stage::Shipped => rsx! {
                        SettledStep {
                            title: "On the way",
                            line: "Fenmark Post, {tracking}",
                            action: "Mark as delivered",
                            on_action: move |()| shop.write().deliver(),
                        }
                    },
                    Stage::Delivered => rsx! {
                        SettledStep {
                            title: "Delivered",
                            line: "Nothing left to do. The parcel was {tracking}.",
                            on_action: move |()| {},
                        }
                    },
                    Stage::Cancelled => rsx! {
                        SettledStep {
                            title: "Cancelled",
                            line: "Its items are free for other orders.",
                            action: "Reopen order",
                            on_action: move |()| shop.write().reopen(),
                        }
                    },
                }
            }
        }
    }
}
