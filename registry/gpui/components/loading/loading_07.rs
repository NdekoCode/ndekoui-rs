use gpui::Empty;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CircleAlertIcon, RefreshCwIcon};
use ndekoui_gpui::prelude::*;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateStatus {
    Loading,
    Ready,
    Error,
}

fn layer_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_duration(150))
}

fn hidden_layer_look() -> Look {
    Look::new().pointer_events_none().opacity(0.0)
}

fn shown_layer_look() -> Look {
    Look::new().opacity(1.0)
}

fn error_layer_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .text_center()
}

const DEFAULT_ERROR_TITLE: &str = "Could not load this";

const DEFAULT_ERROR_HINT: &str = "Check your connection, then try again.";

fn inert_of(is_shown: bool) -> Option<bool> {
    if is_shown {
        return None;
    }
    Some(true)
}

fn layer_state_of(is_shown: bool) -> Look {
    if is_shown {
        return shown_layer_look();
    }
    hidden_layer_look()
}

pub struct Loading07 {
    key: Key,
}

component!(Loading07);
ndekoui_gpui::default_new!(Loading07);

#[allow(dead_code)]
impl Loading07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Loading07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let status = use_signal(window, cx, || GateStatus::Ready);
        let is_slow = use_signal(window, cx, || false);
        let should_fail = use_signal(window, cx, || false);
        let (pressed, press) = use_press::<Control>(window, cx);
        let timeouts = use_timeouts(window, cx);
        let load = {
            let is_slow = is_slow.clone();
            let should_fail = should_fail.clone();
            let status = status.clone();
            let timeouts = timeouts.clone();
            move || {
                timeouts.clear_all();
                status.set(GateStatus::Loading);
                let duration = load_duration_of(*is_slow.peek());
                let outcome = outcome_of(*should_fail.peek());
                timeouts.schedule(
                    {
                        let status = status.clone();
                        move || status.set(outcome)
                    },
                    duration,
                );
            }
        };
        let press_lead_ms = PRESS_LEAD_MS as f64;
        let steps = vec![
            AutoplayStep::new(2600.0, {
                let press = press.clone();
                move || press.call(Control::Reload)
            }),
            AutoplayStep::new(press_lead_ms, load),
            AutoplayStep::new(2200.0, {
                let is_slow = is_slow.clone();
                move || is_slow.set(true)
            }),
            AutoplayStep::new(800.0, {
                let press = press.clone();
                move || press.call(Control::Reload)
            }),
            AutoplayStep::new(press_lead_ms, load),
            AutoplayStep::new(4600.0, {
                let is_slow = is_slow.clone();
                move || is_slow.set(false)
            }),
            AutoplayStep::new(600.0, {
                let should_fail = should_fail.clone();
                move || should_fail.set(true)
            }),
            AutoplayStep::new(800.0, {
                let press = press.clone();
                move || press.call(Control::Reload)
            }),
            AutoplayStep::new(press_lead_ms, load),
            AutoplayStep::new(2600.0, {
                let should_fail = should_fail.clone();
                move || should_fail.set(false)
            }),
            AutoplayStep::new(900.0, move || press.call(Control::Retry)),
            AutoplayStep::new(press_lead_ms, load),
        ];
        let autoplay = use_autoplay(
            window,
            cx,
            steps,
            AutoplayOptions::new().loop_after(LOOP_AFTER_MS).on_reset({
                let is_slow = is_slow.clone();
                let should_fail = should_fail.clone();
                let status = status.clone();
                move || {
                    timeouts.clear_all();
                    status.set(GateStatus::Ready);
                    is_slow.set(false);
                    should_fail.set(false);
                }
            }),
        );
        let kept = use_kept_height(window, cx);
        let shown_status = status();
        let is_loading = shown_status == GateStatus::Loading;
        let text = status_message_of(shown_status);
        let message = spoken_unless(autoplay.is_autoplaying(), text).to_string();
        let pressed_control = pressed();
        let is_retry_pressed = pressed_control == Some(Control::Retry);
        let is_reload_pressed = pressed_control == Some(Control::Reload);
        let retry_look = pressed_quiet_of(is_retry_pressed);
        let reload_look = cn([Look::new().ml_auto(), pressed_quiet_of(is_reload_pressed)]);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(25.0))
                    .w_full()
                    .max_w_96()
                    .flex_col()
                    .gap_3(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                Card::new().look(Look::new().px_5()).child(
                    LoadingGate::new(shown_status)
                        .look(Look::new().min_h(rems(12.25)))
                        .skeleton(InvoiceSkeleton::new().into_any_element())
                        .on_retry({
                            let load = load.clone();
                            move |()| load()
                        })
                        .error_title("Could not load the invoice")
                        .error_hint("The connection dropped. Nothing was lost.")
                        .retry_look(retry_look)
                        .child(InvoiceSummary::new()),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_4()
                            .gap_y_2()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                Switch::new()
                                    .id(SLOW_ID)
                                    .checked(is_slow())
                                    .on_checked_change(move |checked: bool| is_slow.set(checked)),
                            )
                            .child(
                                Label::new()
                                    .look(Look::new().text_xs().line_height(rems(1.0)))
                                    .r#for(SLOW_ID)
                                    .child("Simulate slow"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                Switch::new()
                                    .id(FAIL_ID)
                                    .checked(should_fail())
                                    .on_checked_change(move |checked: bool| {
                                        should_fail.set(checked)
                                    }),
                            )
                            .child(
                                Label::new()
                                    .look(Look::new().text_xs().line_height(rems(1.0)))
                                    .r#for(FAIL_ID)
                                    .child("Simulate error"),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(reload_look)
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(is_loading)
                            .on_click(move |_| load())
                            .child(RefreshCwIcon::new().look(Look::new().size_3p5().opacity(0.6)))
                            .child("Reload"),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

struct LoadingGate {
    key: Key,
    status: GateStatus,
    skeleton: AnyElement,
    on_retry: EventHandler<()>,
    error_title: String,
    error_hint: String,
    retry_look: Option<Look>,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(LoadingGate);

impl LoadingGate {
    #[track_caller]
    pub fn new(status: GateStatus) -> Self {
        Self {
            key: Key::here(),
            status,
            skeleton: Empty.into_any_element(),
            on_retry: Callback::new(|_| {}),
            error_title: DEFAULT_ERROR_TITLE.to_string(),
            error_hint: DEFAULT_ERROR_HINT.to_string(),
            retry_look: None,
            look: None,
            children: Vec::new(),
        }
    }

    pub fn skeleton(mut self, skeleton: impl IntoElement) -> Self {
        self.skeleton = skeleton.into_any_element();
        self
    }

    pub fn on_retry(mut self, on_retry: impl Fn(()) + 'static) -> Self {
        self.on_retry = Callback::new(on_retry);
        self
    }

    pub fn error_title(mut self, error_title: impl Into<String>) -> Self {
        self.error_title = error_title.into();
        self
    }

    pub fn error_hint(mut self, error_hint: impl Into<String>) -> Self {
        self.error_hint = error_hint.into();
        self
    }

    pub fn retry_look(mut self, retry_look: Look) -> Self {
        self.retry_look = Some(retry_look);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for LoadingGate {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for LoadingGate {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            status,
            skeleton,
            on_retry,
            error_title,
            error_hint,
            retry_look,
            look,
            children,
            ..
        } = self;

        let is_loading = status == GateStatus::Loading;
        let is_ready = status == GateStatus::Ready;
        let is_failed = status == GateStatus::Error;
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().relative().min_h(rems(11.0)), caller_looks]);
        let content_look = cn([layer_look(), layer_state_of(is_ready)]);
        let skeleton_look = cn([
            Look::new().absolute().inset_0(),
            layer_look(),
            layer_state_of(is_loading),
        ]);
        let error_look = cn([error_layer_look(), layer_look(), layer_state_of(is_failed)]);
        let content_inert = inert_of(is_ready);
        let error_inert = inert_of(is_failed);
        html::tag()
            .look(looks)
            .data("slot=loading-gate", true)
            .aria_busy(is_loading)
            .child(
                html::tag()
                    .look(content_look)
                    .inert(content_inert.is_some())
                    .children(children),
            )
            .child(
                div()
                    .look(skeleton_look)
                    .data("aria-hidden", true)
                    .child(SweepScope::new().is_active(is_loading).child(skeleton)),
            )
            .child(
                html::tag()
                    .look(error_look)
                    .inert(error_inert.is_some())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().destructive.opacity(0.1))
                                    .text_color(theme().destructive_ink)
                                    .flex()
                                    .size_9()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(CircleAlertIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(error_title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(error_hint),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(retry_look.unwrap_or_default())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_retry.call(()))
                            .child(RefreshCwIcon::new().look(Look::new().size_3p5().opacity(0.6)))
                            .child("Retry"),
                    ),
            )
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

struct InvoiceSkeleton {
    key: Key,
}

component!(InvoiceSkeleton);

impl InvoiceSkeleton {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for InvoiceSkeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().h_full().flex_col().gap_4())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        SweepBlock::new()
                            .look(Look::new().size_10().flex_shrink_0().rounded_full()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_1().flex_col().gap_2())
                            .child(
                                SweepBlock::new().look(Look::new().h_3p5().w_2_5().rounded_full()),
                            )
                            .child(
                                SweepBlock::new().look(Look::new().h_3().w_1_4().rounded_full()),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        SweepBlock::new()
                            .look(Look::new().h_7().w_1_3().rounded(theme().radius_md)),
                    )
                    .child(SweepBlock::new().look(Look::new().h_3().w_1_4().rounded_full())),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2p5())
                    .child(SweepBlock::new().look(Look::new().h_3p5().w_full().rounded_full()))
                    .child(SweepBlock::new().look(Look::new().h_3p5().w_full().rounded_full()))
                    .child(SweepBlock::new().look(Look::new().h_3p5().w_full().rounded_full())),
            )
    }
}

struct InvoiceRow {
    key: Key,
    label: &'static str,
    children: Vec<AnyElement>,
}

component!(InvoiceRow);

impl InvoiceRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl ParentElement for InvoiceRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for InvoiceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label, children, ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .h_5()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child(label),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().tabular())
                    .children(children),
            )
    }
}

struct InvoiceSummary {
    key: Key,
}

component!(InvoiceSummary);

impl InvoiceSummary {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for InvoiceSummary {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        Avatar::new()
                            .look(Look::new().size_10())
                            .seed("Amani Kasongo"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Amani Kasongo"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Invoice INV-2048"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child("$1,284.00"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Illustrative amount"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(InvoiceRow::new().label("Issued").child("12 Nov 2026"))
                    .child(InvoiceRow::new().label("Due").child("26 Nov 2026"))
                    .child(
                        InvoiceRow::new()
                            .label("Status")
                            .child(Badge::new().variant(BadgeVariant::Success).child("Paid")),
                    ),
            )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Reload,
    Retry,
}
