use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ArrowLeftIcon, CheckIcon, CircleCheckIcon, CircleXIcon, EyeIcon, EyeOffIcon, LoaderIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::number_format::NumberFormatOptions;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{Delivery, DeliveryStatus, Endpoint, HOURS, HourBucket};
use super::endpoint_list::{health_dot_of, health_word_of, move_between_rows};
use super::inspector::{Inspector, code_variant_of, code_word_of};
use super::session::{
    DayTotals, InspectorTab, RotateStatus, WebhookAction, WebhookState, deliveries_of, health_of,
    hours_of, totals_of,
};

const RATE_FORMAT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const HEALTH_WORDS: [&str; 3] = ["Healthy", "Retrying", "Failing"];

const SECRET_PREFIX: &str = "whsec_";

const SHOWN_TAIL: usize = 4;

const INSPECTOR_KEY: &str = "inspector";

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const DOT: &str = "size-2 shrink-0 rounded-full transition-colors duration-300";

const BAR: &str = "h-full min-w-0 flex-1 origin-bottom rounded-t-[2px] transition-[transform,background-color] duration-300 ease-(--ease-out-strong)";

const DELIVERY_ROW: &str = "focus-visible:ring-ring/25 flex h-10 min-w-0 flex-1 cursor-pointer items-center gap-2.5 rounded-lg px-2 text-start transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const SECRET_CODE: &str = "bg-foreground/[0.04] dark:bg-foreground/[0.06] h-8 min-w-0 flex-1 truncate rounded-md px-2.5 font-mono text-xs leading-8";

const SECRET_BOX: &str = "bg-card hairline-ring ring-foreground/12 dark:bg-foreground/[0.04] flex h-8 items-center gap-1 rounded-md ps-2.5 pe-1";

fn health_words() -> Vec<String> {
    let words = HEALTH_WORDS.map(String::from);
    Vec::from(words)
}

fn retry_state_of(status: DeliveryStatus) -> MorphState {
    match status {
        DeliveryStatus::Failed => MorphState::Idle,
        DeliveryStatus::Pending => MorphState::Busy,
        DeliveryStatus::Done => MorphState::Done,
    }
}

fn retry_labels() -> MorphLabels {
    MorphLabels::new("Retry", "Retrying", "Delivered")
}

/// whsec_ and the last four characters stay readable, so two secrets can
/// be told apart.
fn masked_of(secret: &str) -> String {
    let start = secret.len().saturating_sub(SHOWN_TAIL);
    let tail = &secret[start..];
    format!("{SECRET_PREFIX}••••••••••••{tail}")
}

fn shown_secret_of(secret: &str, is_shown: bool) -> String {
    if is_shown {
        return secret.to_string();
    }
    masked_of(secret)
}

fn reveal_label_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "Hide the signing secret";
    }
    "Show the signing secret"
}

fn delivered_word_of(totals: DayTotals) -> String {
    let total = totals.ok + totals.failed;
    if total == 0 {
        return String::from("No delivery in the last 24 hours");
    }
    if totals.failed == 0 {
        return format!("{total} delivered, none failed");
    }
    format!("{total} sent, {} failed", totals.failed)
}

fn max_total_of(hours: &[HourBucket]) -> u32 {
    let mut max: u32 = 1;
    for bucket in hours {
        let total = bucket.ok + bucket.failed;
        max = max.max(total);
    }
    max
}

fn bar_style_at(hours: &[HourBucket], hour: usize) -> String {
    let Some(bucket) = hours.get(hour) else {
        return String::new();
    };
    let max = max_total_of(hours);
    let total = bucket.ok + bucket.failed;
    let ratio = f64::from(total) / f64::from(max);
    let share = ratio.max(0.06);
    format!("transform:scaleY({share})")
}

fn bar_tone_at(hours: &[HourBucket], hour: usize) -> &'static str {
    let has_failed = hours.get(hour).is_some_and(|bucket| bucket.failed > 0);
    if has_failed {
        return "bg-destructive";
    }
    "bg-foreground/25"
}

fn row_tone_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-foreground/[0.05]";
    }
    "hover:bg-foreground/[0.03]"
}

fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.985] bg-foreground/[0.07]";
    }
    ""
}

fn pressed_button_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94] bg-foreground/[0.07]";
    }
    ""
}

/// A delivery shows the retry control while it fails or once it has been
/// sent again.
fn shows_retry(delivery: &Delivery) -> bool {
    let was_sent_again = delivery.attempt > 1;
    let is_settled = delivery.status == DeliveryStatus::Done;
    was_sent_again || !is_settled
}

fn status_key_of(status: DeliveryStatus) -> &'static str {
    match status {
        DeliveryStatus::Done => "done",
        DeliveryStatus::Failed => "failed",
        DeliveryStatus::Pending => "pending",
    }
}

fn mark_icon_of(status: DeliveryStatus) -> Element {
    match status {
        DeliveryStatus::Done => rsx! {
            CircleCheckIcon { class: "text-success-foreground size-4" }
        },
        DeliveryStatus::Failed => rsx! {
            CircleXIcon { class: "text-destructive-ink size-4" }
        },
        DeliveryStatus::Pending => rsx! {
            LoaderIcon { class: "text-muted-foreground size-4 animate-spin" }
        },
    }
}

fn delivery_in(deliveries: &[Delivery], id: &str) -> Option<Delivery> {
    let found = deliveries.iter().find(|delivery| delivery.id == id);
    found.copied()
}

/// The open delivery, as the one item of the inspector's presence list.
fn shown_delivery_of(deliveries: &[Delivery], open_id: Option<&'static str>) -> Vec<Delivery> {
    let Some(id) = open_id else {
        return Vec::new();
    };
    let found = delivery_in(deliveries, id);
    found.into_iter().collect()
}

/// One bar per hour, as tall as its traffic; an hour with a failure takes
/// the failure colour.
#[component]
fn HourStrip(hours: Vec<HourBucket>, summary: String) -> Element {
    let label = format!("Deliveries per hour over 24 hours. {summary}");

    rsx! {
        div { class: "flex flex-col gap-1.5",
            div {
                role: "img",
                aria_label: label,
                class: "flex h-10 items-end gap-[3px]",
                for hour in 0..HOURS {
                    span {
                        key: "{hour}",
                        style: bar_style_at(&hours, hour),
                        class: cn(&[BAR, bar_tone_at(&hours, hour)]),
                    }
                }
            }
            div {
                "aria-hidden": "true",
                class: "text-muted-foreground flex justify-between text-[11px]",
                span { "24 h ago" }
                span { "Now" }
            }
        }
    }
}

#[component]
fn DeliveryRow(
    delivery: Delivery,
    index: usize,
    count: usize,
    is_open: bool,
    has_retry_column: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
    on_retry: EventHandler<&'static str>,
) -> Element {
    let id = delivery.id;
    let open_control = format!("delivery-{id}");
    let is_open_pressed = pressed == Some(open_control.as_str());
    let tone = row_tone_of(is_open);
    let row_class = cn(&[DELIVERY_ROW, tone, pressed_quiet_of(is_open_pressed)]);
    let retry_control = format!("retry-{id}");
    let is_retry_pressed = pressed == Some(retry_control.as_str());
    let retry_class = pressed_button_of(is_retry_pressed);
    let code_word = code_word_of(&delivery);
    let status_key = status_key_of(delivery.status);
    let shows_retry_now = shows_retry(&delivery);

    rsx! {
        div { class: "flex items-center gap-1.5",
            button {
                r#type: "button",
                "data-row": "true",
                "aria-expanded": "{is_open}",
                onclick: move |_| on_open.call(id),
                onkeydown: move |event| move_between_rows(event, index, count),
                class: row_class,
                Swap { swap_key: status_key, class: "size-4 shrink-0",
                    {mark_icon_of(delivery.status)}
                }
                code { class: "min-w-0 flex-1 truncate font-mono text-xs", "{delivery.event.name()}" }
                Badge {
                    variant: code_variant_of(delivery.status),
                    class: "tabular-nums transition-colors duration-300",
                    Swap { swap_key: code_word.clone(), "{code_word}" }
                }
                span { class: "text-muted-foreground hidden w-16 shrink-0 text-end text-xs tabular-nums @sm:block",
                    "{delivery.time}"
                }
            }
            if has_retry_column {
                span { class: "flex w-[5.5rem] shrink-0 justify-end",
                    if shows_retry_now {
                        MorphButton {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            state: retry_state_of(delivery.status),
                            labels: retry_labels(),
                            onclick: move |_| on_retry.call(id),
                            class: retry_class,
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SecretRow(
    secret: &'static str,
    is_shown: bool,
    rotate: RotateStatus,
    on_action: EventHandler<WebhookAction>,
) -> Element {
    let is_asking = rotate == RotateStatus::Asking;
    let is_rotated = rotate == RotateStatus::Rotated;
    let shown_secret = shown_secret_of(secret, is_shown);
    let reveal_label = reveal_label_of(is_shown);

    rsx! {
        div { class: "flex flex-col gap-2",
            h3 { class: "text-muted-foreground text-xs", "Signing secret" }
            div { class: "flex items-center gap-1",
                code { class: SECRET_CODE, "{shown_secret}" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_pressed: "{is_shown}",
                    aria_label: reveal_label,
                    onclick: move |_| on_action.call(WebhookAction::SecretToggled),
                    class: "text-muted-foreground",
                    Swap { swap_key: "{is_shown}",
                        if is_shown {
                            EyeOffIcon {}
                        } else {
                            EyeIcon {}
                        }
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    aria_expanded: "{is_asking}",
                    disabled: is_rotated,
                    onclick: move |_| on_action.call(WebhookAction::RotateAsked),
                    "Rotate"
                }
            }
            Fold { open: is_asking,
                div { class: "bg-destructive/10 flex flex-wrap items-center gap-x-3 gap-y-2 rounded-lg p-2.5",
                    p { class: "min-w-48 flex-1 text-xs leading-5",
                        "Rotate the secret? Deliveries signed with the old one are refused from that moment."
                    }
                    div { class: "flex items-center gap-2",
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Destructive,
                            onclick: move |_| on_action.call(WebhookAction::Rotated),
                            "Rotate secret"
                        }
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| on_action.call(WebhookAction::RotateCancelled),
                            "Keep it"
                        }
                    }
                }
            }
            Fold { open: is_rotated,
                div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col gap-2.5 rounded-lg p-2.5",
                    p { class: "flex items-center gap-1.5 text-xs",
                        CheckIcon { class: "text-success-foreground size-3.5 shrink-0" }
                        "New secret, shown once. Copy it before you close this"
                    }
                    div { class: SECRET_BOX,
                        code { class: "min-w-0 flex-1 truncate font-mono text-xs", "{secret}" }
                        CopyButton {
                            text: secret,
                            label: "Copy the new signing secret",
                        }
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_action.call(WebhookAction::RotateDone),
                        class: "self-end",
                        "Done"
                    }
                }
            }
        }
    }
}

/// The open delivery's inspector, folding in as it opens and out as it
/// closes.
#[component]
fn InspectorItem(
    delivery: Delivery,
    presence: PresenceRow,
    motion: PresenceMotion,
    tab: InspectorTab,
    on_tab_change: EventHandler<InspectorTab>,
) -> Element {
    let presence = use_row_presence(presence, motion);

    rsx! {
        div {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Inspector { delivery, tab, on_tab_change }
        }
    }
}

/// One endpoint: its health, its success rate over a day, its signing
/// secret, and its recent deliveries with the open one inspected.
#[component]
pub fn EndpointDetail(
    endpoint: Endpoint,
    state: WebhookState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_action: EventHandler<WebhookAction>,
    on_back: EventHandler<()>,
    on_retry: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let health = health_of(&state, &endpoint.id);
    let hours = hours_of(&state, &endpoint);
    let totals = totals_of(&hours);
    let deliveries = deliveries_of(&state, &endpoint.id);
    let count = deliveries.len();
    let has_deliveries = count > 0;
    let has_retry_column = deliveries.iter().any(shows_retry);
    let summary = delivered_word_of(totals);
    let shown_delivery = shown_delivery_of(&deliveries, state.open_delivery_id);
    let inspector = use_presence_list(&shown_delivery, |_| INSPECTOR_KEY, PresenceMode::Sync);
    let dot_class = cn(&[DOT, health_dot_of(health)]);
    let health_word = health_word_of(health);
    let is_back_pressed = pressed == Some("back");
    let back_class = cn(&[
        "text-muted-foreground -ms-2 self-start @4xl:hidden",
        pressed_button_of(is_back_pressed),
    ]);
    let open_delivery = move |id: &'static str| on_action.call(WebhookAction::DeliveryOpened(id));
    let change_tab = move |tab: InspectorTab| on_action.call(WebhookAction::Tab(tab));

    rsx! {
        section {
            aria_label: "Endpoint",
            class: "flex flex-col gap-4 transition-opacity duration-200 starting:opacity-0",
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                "data-back": "true",
                onclick: move |_| on_back.call(()),
                class: back_class,
                ArrowLeftIcon {}
                "Endpoints"
            }

            div { class: CARD,
                header { class: "flex flex-col gap-1.5",
                    p { class: "flex items-center gap-2 text-xs",
                        span { "aria-hidden": "true", class: dot_class }
                        WordRoll { text: health_word, labels: health_words() }
                    }
                    h2 { class: "font-mono text-[13px] font-medium break-all", "{endpoint.url}" }
                }

                div { class: "flex flex-col gap-3",
                    div { class: "flex flex-wrap items-baseline gap-x-2.5 gap-y-1",
                        MotionNumber {
                            value: totals.rate,
                            format: RATE_FORMAT,
                            suffix: "%",
                            class: "text-2xl leading-8 font-semibold",
                        }
                        span { class: "text-muted-foreground text-xs",
                            "answered with a success in 24 hours"
                        }
                        Badge {
                            variant: BadgeVariant::Secondary,
                            class: "ms-auto",
                            "Illustrative"
                        }
                    }
                    HourStrip { hours, summary: summary.clone() }
                    p { class: "text-muted-foreground text-xs tabular-nums", "{summary}" }
                }

                SecretRow {
                    secret: endpoint.secret,
                    is_shown: state.is_secret_shown,
                    rotate: state.rotate,
                    on_action,
                }

                div { class: "flex flex-col gap-2",
                    h3 { class: "text-muted-foreground text-xs", "Recent deliveries" }
                    if !has_deliveries {
                        p { class: "text-muted-foreground text-[13px]",
                            "Nothing was sent here yet. The first event shows up in this list."
                        }
                    }
                    ul { class: "-mx-2 flex flex-col",
                        for (index, delivery) in deliveries.into_iter().enumerate() {
                            li { key: "{delivery.id}",
                                DeliveryRow {
                                    delivery,
                                    index,
                                    count,
                                    is_open: state.open_delivery_id == Some(delivery.id),
                                    has_retry_column,
                                    pressed,
                                    on_open: open_delivery,
                                    on_retry,
                                }
                            }
                        }
                    }
                    for row in inspector.rows() {
                        InspectorItem {
                            key: "{row.key}",
                            delivery: row.item,
                            presence: row.presence,
                            motion,
                            tab: state.tab,
                            on_tab_change: change_tab,
                        }
                    }
                }
            }
        }
    }
}
