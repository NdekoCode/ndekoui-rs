use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, TriangleAlertIcon};
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::segments::{Segment, Segments};

use super::data::ORDER;
use super::session::PageVersion;

const MONEY: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

fn note_look() -> Look {
    Look::new()
        .flex()
        .items_start()
        .gap_1p5()
        .text_xs()
        .line_height(rems(1.25))
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn money_of(value: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &MONEY);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn versions() -> Vec<Segment> {
    let before = Segment::new("before", "Before");
    let after = Segment::new("after", "After");
    vec![before, after]
}

fn version_value_of(version: PageVersion) -> String {
    let value = match version {
        PageVersion::Before => "before",
        PageVersion::After => "after",
    };
    value.to_string()
}

fn version_of(value: &str) -> PageVersion {
    if value == "after" {
        return PageVersion::After;
    }
    PageVersion::Before
}

fn total_of(version: PageVersion) -> f64 {
    if version == PageVersion::After {
        return ORDER.total_after;
    }
    ORDER.total_before
}

fn hint_of(can_compare: bool) -> &'static str {
    if can_compare {
        return "Checkout, order summary";
    }
    "The page as it is today. The fixed one shows once the tests pass"
}

struct SummaryRow {
    key: Key,
    label: String,
    value: String,
}

component!(SummaryRow);

impl SummaryRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            value: String::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }
}

impl RenderOnce for SummaryRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .items_baseline()
                    .justify_between()
                    .gap_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .truncate(),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(Look::new().flex_shrink_0().tabular())
                    .child(value),
            )
    }
}

struct OrderSummary {
    key: Key,
    version: PageVersion,
}

component!(OrderSummary);

impl OrderSummary {
    #[track_caller]
    pub fn new(version: PageVersion) -> Self {
        Self {
            key: Key::here(),
            version,
        }
    }
}

impl RenderOnce for OrderSummary {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { version, .. } = self;

        let subtotal = money_of(ORDER.subtotal);
        let discount = money_of(ORDER.discount);
        let code_label = format!("Code {}", ORDER.code);
        let discount_value = format!("-{discount}");
        let total = total_of(version);

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w_96()
                    .flex_col()
                    .gap_3()
                    .self_center()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.04))),
            )
            .role(Role::Group)
            .aria_label("Checkout page, order summary")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Order summary"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2().text_size(px(13.0)))
                    .child(SummaryRow::new().label(ORDER.item).value(subtotal))
                    .child(SummaryRow::new().label(code_label).value(discount_value))
                    .child(SummaryRow::new().label("Shipping").value("Free")),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .px_3()
                            .py_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Total"),
                    )
                    .child(
                        MotionNumber::new()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .value(total)
                            .format(MONEY),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().primary)
                            .text_color(theme().primary_foreground)
                            .pointer_events_none()
                            .flex()
                            .h_8()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .select_none(),
                    )
                    .data("aria-hidden", true)
                    .child("Pay now"),
            )
    }
}

struct VersionNote {
    key: Key,
    version: PageVersion,
}

component!(VersionNote);

impl VersionNote {
    #[track_caller]
    pub fn new(version: PageVersion) -> Self {
        Self {
            key: Key::here(),
            version,
        }
    }
}

impl RenderOnce for VersionNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { version, .. } = self;

        let subtotal = money_of(ORDER.subtotal);
        let discount = money_of(ORDER.discount);
        let right_total = money_of(ORDER.total_after);
        if version == PageVersion::After {
            return div()
                .look(cn([
                    Look::new().text_color(theme().success_foreground),
                    note_look(),
                ]))
                .child(CheckIcon::new().look(Look::new().mt_0p5().size_3p5().flex_shrink_0()))
                .child(format!(
                    "{subtotal} less {discount} is {right_total}, and the page says so"
                ))
                .into_any_element();
        }
        let wrong_total = money_of(ORDER.total_before);
        div()
            .look(cn([
                Look::new().text_color(theme().warning_foreground),
                note_look(),
            ]))
            .child(TriangleAlertIcon::new().look(Look::new().mt_0p5().size_3p5().flex_shrink_0()))
            .child(format!(
                "{subtotal} less {discount} is {right_total}. The page says {wrong_total}"
            ))
            .into_any_element()
    }
}

pub struct PreviewView {
    key: Key,
    version: PageVersion,
    can_compare: bool,
    on_version_change: EventHandler<PageVersion>,
}

component!(PreviewView);

#[allow(dead_code)]
impl PreviewView {
    #[track_caller]
    pub fn new(version: PageVersion) -> Self {
        Self {
            key: Key::here(),
            version,
            can_compare: false,
            on_version_change: Callback::new(|_| {}),
        }
    }

    pub fn can_compare(mut self, can_compare: bool) -> Self {
        self.can_compare = can_compare;
        self
    }

    pub fn on_version_change(mut self, on_version_change: impl Fn(PageVersion) + 'static) -> Self {
        self.on_version_change = Callback::new(on_version_change);
        self
    }
}

impl RenderOnce for PreviewView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            version,
            can_compare,
            on_version_change,
            ..
        } = self;

        let value = version_value_of(version);
        let hint = hint_of(can_compare);
        let version_key = version_value_of(version);
        let pick = move |value: String| {
            let picked = version_of(&value);
            on_version_change.call(picked);
        };

        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .flex_1()
                    .flex_col()
                    .gap_3()
                    .overflow_y_scroll(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_7()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2(),
                    )
                    .when(can_compare, |parent| {
                        parent.child(
                            Segments::new()
                                .label("Version of the page")
                                .value(value)
                                .segments(versions())
                                .on_value_change(pick),
                        )
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(hint),
                    ),
            )
            .child(OrderSummary::new(version))
            .child(VersionNote::new(version).key(version_key))
    }
}
