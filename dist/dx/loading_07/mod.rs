use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleAlertIcon, RefreshCwIcon};

use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_timeouts::use_timeouts;
use crate::components::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::avatar::Avatar;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::card::Card;
use crate::components::label::Label;
use crate::components::live_region::LiveRegion;
use crate::components::switch::Switch;

use self::parts::sweep::{SweepBlock, SweepScope};

/// Where a loading gate stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateStatus {
    Loading,
    Ready,
    Error,
}

const fn status_value_of(status: GateStatus) -> &'static str {
    match status {
        GateStatus::Loading => "loading",
        GateStatus::Ready => "ready",
        GateStatus::Error => "error",
    }
}

const LAYER: &str =
    "transition-opacity duration-200 ease-(--ease-out-strong) motion-reduce:duration-150";

const HIDDEN_LAYER: &str = "pointer-events-none opacity-0";

const SHOWN_LAYER: &str = "opacity-100";

const ERROR_LAYER: &str =
    "absolute inset-0 flex flex-col items-center justify-center gap-3 text-center";

const DEFAULT_ERROR_TITLE: &str = "Could not load this";

const DEFAULT_ERROR_HINT: &str = "Check your connection, then try again.";

/// Inert while the layer is hidden. Dioxus writes `inert="false"` for
/// `false`, which the browser reads as inert too, so a shown layer has no
/// attribute at all.
fn inert_of(is_shown: bool) -> Option<bool> {
    if is_shown {
        return None;
    }
    Some(true)
}

fn layer_state_of(is_shown: bool) -> &'static str {
    if is_shown {
        return SHOWN_LAYER;
    }
    HIDDEN_LAYER
}

/// An invoice behind a loading gate: a skeleton with a sweeping light while
/// it loads, the invoice once it is there, and a retry when it fails, with
/// switches that make the load slow or make it fail.
#[component]
pub fn Loading07() -> Element {
    let mut status = use_signal(|| GateStatus::Ready);
    let mut is_slow = use_signal(|| false);
    let mut should_fail = use_signal(|| false);
    let (pressed, press) = use_press::<Control>();
    let timeouts = use_timeouts();
    let mut load = move || {
        timeouts.clear_all();
        status.set(GateStatus::Loading);
        let duration = load_duration_of(*is_slow.peek());
        let outcome = outcome_of(*should_fail.peek());
        timeouts.schedule(move || status.set(outcome), duration);
    };
    let press_lead_ms = PRESS_LEAD_MS as f64;
    let steps = vec![
        AutoplayStep::new(2600.0, move || press.call(Control::Reload)),
        AutoplayStep::new(press_lead_ms, load),
        AutoplayStep::new(2200.0, move || is_slow.set(true)),
        AutoplayStep::new(800.0, move || press.call(Control::Reload)),
        AutoplayStep::new(press_lead_ms, load),
        AutoplayStep::new(4600.0, move || is_slow.set(false)),
        AutoplayStep::new(600.0, move || should_fail.set(true)),
        AutoplayStep::new(800.0, move || press.call(Control::Reload)),
        AutoplayStep::new(press_lead_ms, load),
        AutoplayStep::new(2600.0, move || should_fail.set(false)),
        AutoplayStep::new(900.0, move || press.call(Control::Retry)),
        AutoplayStep::new(press_lead_ms, load),
    ];
    let autoplay = use_autoplay(
        steps,
        AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(move || {
                timeouts.clear_all();
                status.set(GateStatus::Ready);
                is_slow.set(false);
                should_fail.set(false);
            }),
    );
    let kept = use_kept_height();
    let shown_status = status();
    let is_loading = shown_status == GateStatus::Loading;
    let text = status_message_of(shown_status);
    let message = spoken_unless(autoplay.is_autoplaying(), text).to_string();
    let pressed_control = pressed();
    let is_retry_pressed = pressed_control == Some(Control::Retry);
    let is_reload_pressed = pressed_control == Some(Control::Reload);
    let retry_class = pressed_quiet_of(is_retry_pressed).to_string();
    let reload_class = cn(&["ms-auto", pressed_quiet_of(is_reload_pressed)]);
    rsx! {
        div {
            class: "flex min-h-[25rem] w-full max-w-sm flex-col gap-3",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            Card { class: "px-5",
                LoadingGate {
                    status: shown_status,
                    skeleton: rsx! {
                        InvoiceSkeleton {}
                    },
                    on_retry: move |()| load(),
                    error_title: "Could not load the invoice",
                    error_hint: "The connection dropped. Nothing was lost.",
                    retry_class,
                    class: "min-h-[12.25rem]",
                    InvoiceSummary {}
                }
            }
            div { class: "flex flex-wrap items-center gap-x-4 gap-y-2 px-1",
                div { class: "flex items-center gap-2",
                    Switch {
                        id: SLOW_ID,
                        checked: is_slow(),
                        on_checked_change: move |checked: bool| is_slow.set(checked),
                    }
                    Label { r#for: SLOW_ID, class: "text-xs", "Simulate slow" }
                }
                div { class: "flex items-center gap-2",
                    Switch {
                        id: FAIL_ID,
                        checked: should_fail(),
                        on_checked_change: move |checked: bool| should_fail.set(checked),
                    }
                    Label { r#for: FAIL_ID, class: "text-xs", "Simulate error" }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: is_loading,
                    onclick: move |_| load(),
                    class: reload_class,
                    RefreshCwIcon { class: "size-3.5 opacity-60" }
                    "Reload"
                }
            }
            LiveRegion { message }
        }
    }
}

/// Shows a skeleton while its content loads, the content once it is
/// ready, and a way to retry when it fails. The content is always laid
/// out, which is what keeps the box the same size.
#[component]
fn LoadingGate(
    status: GateStatus,
    skeleton: Element,
    on_retry: EventHandler<()>,
    #[props(into, default = DEFAULT_ERROR_TITLE.to_string())] error_title: String,
    #[props(into, default = DEFAULT_ERROR_HINT.to_string())] error_hint: String,
    #[props(into)] retry_class: Option<String>,
    #[props(into)] class: Option<String>,
    /// The real content.
    children: Element,
) -> Element {
    let is_loading = status == GateStatus::Loading;
    let is_ready = status == GateStatus::Ready;
    let is_failed = status == GateStatus::Error;
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["relative min-h-44", &caller_classes]);
    let content_class = cn(&[LAYER, layer_state_of(is_ready)]);
    let skeleton_class = cn(&["absolute inset-0", LAYER, layer_state_of(is_loading)]);
    let error_class = cn(&[ERROR_LAYER, LAYER, layer_state_of(is_failed)]);
    let content_inert = inert_of(is_ready);
    let error_inert = inert_of(is_failed);
    rsx! {
        div {
            "data-slot": "loading-gate",
            "data-status": status_value_of(status),
            aria_busy: "{is_loading}",
            class: classes,
            div { inert: content_inert, class: content_class, {children} }
            div { "aria-hidden": "true", class: skeleton_class,
                SweepScope { is_active: is_loading, {skeleton} }
            }
            div { inert: error_inert, class: error_class,
                span { class: "bg-destructive/10 text-destructive-ink flex size-9 items-center justify-center rounded-lg",
                    CircleAlertIcon { class: "size-4" }
                }
                div { class: "flex flex-col gap-1",
                    p { class: "text-sm font-medium", "{error_title}" }
                    p { class: "text-muted-foreground text-xs", "{error_hint}" }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_retry.call(()),
                    class: retry_class,
                    RefreshCwIcon { class: "size-3.5 opacity-60" }
                    "Retry"
                }
            }
        }
    }
}

const FAST_LOAD_MS: u64 = 900;

const SLOW_LOAD_MS: u64 = 3200;

const LOOP_AFTER_MS: f64 = 3400.0;

const SLOW_ID: &str = "loading-07-slow";

const FAIL_ID: &str = "loading-07-fail";

fn load_duration_of(is_slow: bool) -> u64 {
    if is_slow {
        return SLOW_LOAD_MS;
    }
    FAST_LOAD_MS
}

fn outcome_of(should_fail: bool) -> GateStatus {
    if should_fail {
        return GateStatus::Error;
    }
    GateStatus::Ready
}

const fn status_message_of(status: GateStatus) -> &'static str {
    match status {
        GateStatus::Loading => "Loading the invoice",
        GateStatus::Ready => "Invoice loaded",
        GateStatus::Error => "The invoice could not be loaded. Retry is available",
    }
}

#[component]
fn InvoiceSkeleton() -> Element {
    rsx! {
        div { class: "flex h-full flex-col gap-4",
            div { class: "flex items-center gap-3",
                SweepBlock { class: "size-10 shrink-0 rounded-full" }
                div { class: "flex flex-1 flex-col gap-2",
                    SweepBlock { class: "h-3.5 w-2/5 rounded-full" }
                    SweepBlock { class: "h-3 w-1/4 rounded-full" }
                }
            }
            div { class: "flex flex-col gap-2",
                SweepBlock { class: "h-7 w-1/3 rounded-md" }
                SweepBlock { class: "h-3 w-1/4 rounded-full" }
            }
            div { class: "flex flex-col gap-2.5",
                SweepBlock { class: "h-3.5 w-full rounded-full" }
                SweepBlock { class: "h-3.5 w-full rounded-full" }
                SweepBlock { class: "h-3.5 w-full rounded-full" }
            }
        }
    }
}

#[component]
fn InvoiceRow(label: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "flex h-5 items-center justify-between gap-3 text-[13px]",
            dt { class: "text-muted-foreground", "{label}" }
            dd { class: "flex items-center tabular-nums", {children} }
        }
    }
}

#[component]
fn InvoiceSummary() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "flex items-center gap-3",
                Avatar { seed: "Amani Kasongo", class: "size-10" }
                div { class: "flex min-w-0 flex-col",
                    p { class: "truncate text-sm font-medium", "Amani Kasongo" }
                    p { class: "text-muted-foreground text-xs", "Invoice INV-2048" }
                }
            }
            div { class: "flex flex-col",
                p { class: "text-2xl font-semibold tabular-nums", "$1,284.00" }
                p { class: "text-muted-foreground text-xs", "Illustrative amount" }
            }
            dl { class: "flex flex-col gap-2",
                InvoiceRow { label: "Issued", "12 Nov 2026" }
                InvoiceRow { label: "Due", "26 Nov 2026" }
                InvoiceRow { label: "Status",
                    Badge { variant: BadgeVariant::Success, "Paid" }
                }
            }
        }
    }
}

/// The control a demonstration presses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Reload,
    Retry,
}

/// The parts this component shares with others of its category.
pub mod parts;
