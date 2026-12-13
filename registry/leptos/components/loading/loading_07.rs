use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CircleAlertIcon, RefreshCwIcon};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::card::Card;
use crate::components::ui::label::Label;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::switch::Switch;

use super::parts::sweep::{SweepBlock, SweepScope};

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
pub fn Loading07() -> impl IntoView {
    let slow_id = "loading-07-slow";
    let fail_id = "loading-07-fail";
    let status = RwSignal::new(GateStatus::Ready);
    let is_slow = RwSignal::new(false);
    let should_fail = RwSignal::new(false);
    let (pressed, press) = use_press::<Control>();
    let timeouts = use_timeouts();
    let load = move || {
        timeouts.clear_all();
        status.set(GateStatus::Loading);
        let duration = load_duration_of(is_slow.get_untracked());
        let outcome = outcome_of(should_fail.get_untracked());
        timeouts.schedule(move || status.set(outcome), duration);
    };
    let start_over = move || {
        timeouts.clear_all();
        status.set(GateStatus::Ready);
        is_slow.set(false);
        should_fail.set(false);
    };
    let press_lead_ms = PRESS_LEAD_MS as f64;
    let steps = vec![
        AutoplayStep::new(2600.0, move || press.run(Control::Reload)),
        AutoplayStep::new(press_lead_ms, load),
        AutoplayStep::new(2200.0, move || is_slow.set(true)),
        AutoplayStep::new(800.0, move || press.run(Control::Reload)),
        AutoplayStep::new(press_lead_ms, load),
        AutoplayStep::new(4600.0, move || is_slow.set(false)),
        AutoplayStep::new(600.0, move || should_fail.set(true)),
        AutoplayStep::new(800.0, move || press.run(Control::Reload)),
        AutoplayStep::new(press_lead_ms, load),
        AutoplayStep::new(2600.0, move || should_fail.set(false)),
        AutoplayStep::new(900.0, move || press.run(Control::Retry)),
        AutoplayStep::new(press_lead_ms, load),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(start_over);
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let is_autoplaying = autoplay.is_autoplaying;
    let is_loading = Signal::derive(move || status.get() == GateStatus::Loading);
    let message = Signal::derive(move || {
        let autoplaying = is_autoplaying.get();
        let text = status_message_of(status.get());
        spoken_unless(autoplaying, text).to_string()
    });
    let retry_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(Control::Retry);
        pressed_quiet_of(is_pressed).to_string()
    });
    let reload_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(Control::Reload);
        cn(&["ms-auto", pressed_quiet_of(is_pressed)])
    });
    let slow_checked = Signal::derive(move || is_slow.get());
    let fail_checked = Signal::derive(move || should_fail.get());
    let change_slow = Callback::new(move |checked: bool| is_slow.set(checked));
    let change_fail = Callback::new(move |checked: bool| should_fail.set(checked));
    let retry = Callback::new(move |()| load());
    let reload = move |_| load();
    view! {
        <div node_ref=autoplay.node_ref class="flex min-h-[25rem] w-full max-w-sm flex-col gap-3">
            <Card class="px-5">
                <LoadingGate
                    status=status
                    skeleton=|| view! { <InvoiceSkeleton /> }
                    on_retry=retry
                    error_title="Could not load the invoice"
                    error_hint="The connection dropped. Nothing was lost."
                    retry_class=retry_class
                    class="min-h-[12.25rem]"
                >
                    <InvoiceSummary />
                </LoadingGate>
            </Card>
            <div class="flex flex-wrap items-center gap-x-4 gap-y-2 px-1">
                <div class="flex items-center gap-2">
                    <Switch id=slow_id checked=slow_checked on_checked_change=change_slow />
                    <Label attr:r#for=slow_id class="text-xs">
                        "Simulate slow"
                    </Label>
                </div>
                <div class="flex items-center gap-2">
                    <Switch id=fail_id checked=fail_checked on_checked_change=change_fail />
                    <Label attr:r#for=fail_id class="text-xs">
                        "Simulate error"
                    </Label>
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    disabled=is_loading
                    on_click=reload
                    class=reload_class
                >
                    <RefreshCwIcon class="size-3.5 opacity-60" />
                    "Reload"
                </Button>
            </div>
            <LiveRegion message=message />
        </div>
    }
}

/// Shows a skeleton while its content loads, the content once it is
/// ready, and a way to retry when it fails. The content is always laid
/// out, which is what keeps the box the same size.
#[component]
fn LoadingGate(
    #[prop(into)] status: Signal<GateStatus>,
    #[prop(into)] skeleton: ViewFn,
    #[prop(into)] on_retry: Callback<()>,
    #[prop(into, default = DEFAULT_ERROR_TITLE.to_string())] error_title: String,
    #[prop(into, default = DEFAULT_ERROR_HINT.to_string())] error_hint: String,
    #[prop(into, optional)] retry_class: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The real content.
    children: Children,
) -> impl IntoView {
    let is_loading = Signal::derive(move || status.get() == GateStatus::Loading);
    let is_ready = move || status.get() == GateStatus::Ready;
    let is_failed = move || status.get() == GateStatus::Error;
    let status_value = move || status_value_of(status.get());
    let busy = move || is_loading.get().to_string();
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["relative min-h-44", &caller_classes])
    };
    let content_class = move || cn(&[LAYER, layer_state_of(is_ready())]);
    let skeleton_class = move || cn(&["absolute inset-0", LAYER, layer_state_of(is_loading.get())]);
    let error_class = move || cn(&[ERROR_LAYER, LAYER, layer_state_of(is_failed())]);
    let retry = move |_| on_retry.run(());
    view! {
        <div data-slot="loading-gate" data-status=status_value aria-busy=busy class=classes>
            <div inert=move || !is_ready() class=content_class>
                {children()}
            </div>
            <div aria-hidden="true" class=skeleton_class>
                <SweepScope is_active=is_loading>{skeleton.run()}</SweepScope>
            </div>
            <div inert=move || !is_failed() class=error_class>
                <span class="bg-destructive/10 text-destructive-ink flex size-9 items-center justify-center rounded-lg">
                    <CircleAlertIcon class="size-4" />
                </span>
                <div class="flex flex-col gap-1">
                    <p class="text-sm font-medium">{error_title}</p>
                    <p class="text-muted-foreground text-xs">{error_hint}</p>
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=retry
                    class=retry_class
                >
                    <RefreshCwIcon class="size-3.5 opacity-60" />
                    "Retry"
                </Button>
            </div>
        </div>
    }
}

const FAST_LOAD_MS: u64 = 900;

const SLOW_LOAD_MS: u64 = 3200;

const LOOP_AFTER_MS: f64 = 3400.0;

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
fn InvoiceSkeleton() -> impl IntoView {
    view! {
        <div class="flex h-full flex-col gap-4">
            <div class="flex items-center gap-3">
                <SweepBlock class="size-10 shrink-0 rounded-full" />
                <div class="flex flex-1 flex-col gap-2">
                    <SweepBlock class="h-3.5 w-2/5 rounded-full" />
                    <SweepBlock class="h-3 w-1/4 rounded-full" />
                </div>
            </div>
            <div class="flex flex-col gap-2">
                <SweepBlock class="h-7 w-1/3 rounded-md" />
                <SweepBlock class="h-3 w-1/4 rounded-full" />
            </div>
            <div class="flex flex-col gap-2.5">
                <SweepBlock class="h-3.5 w-full rounded-full" />
                <SweepBlock class="h-3.5 w-full rounded-full" />
                <SweepBlock class="h-3.5 w-full rounded-full" />
            </div>
        </div>
    }
}

#[component]
fn InvoiceRow(label: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="flex h-5 items-center justify-between gap-3 text-[13px]">
            <dt class="text-muted-foreground">{label}</dt>
            <dd class="flex items-center tabular-nums">{children()}</dd>
        </div>
    }
}

#[component]
fn InvoiceSummary() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <div class="flex items-center gap-3">
                <Avatar seed="Amani Kasongo" class="size-10" />
                <div class="flex min-w-0 flex-col">
                    <p class="truncate text-sm font-medium">"Amani Kasongo"</p>
                    <p class="text-muted-foreground text-xs">"Invoice INV-2048"</p>
                </div>
            </div>
            <div class="flex flex-col">
                <p class="text-2xl font-semibold tabular-nums">"$1,284.00"</p>
                <p class="text-muted-foreground text-xs">"Illustrative amount"</p>
            </div>
            <dl class="flex flex-col gap-2">
                <InvoiceRow label="Issued">"12 Nov 2026"</InvoiceRow>
                <InvoiceRow label="Due">"26 Nov 2026"</InvoiceRow>
                <InvoiceRow label="Status">
                    <Badge variant=BadgeVariant::Success>"Paid"</Badge>
                </InvoiceRow>
            </dl>
        </div>
    }
}

/// The control a demonstration presses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Reload,
    Retry,
}
