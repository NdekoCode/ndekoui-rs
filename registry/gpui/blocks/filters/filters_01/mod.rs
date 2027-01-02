pub mod amount_filter;
pub mod data;
pub mod invoice_model;
pub mod motion_parts;

use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FileTextIcon, XIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::amount_filter::AmountFilter;
use self::data::{
    AmountRange, INVOICES, Invoice, STATUS_FILTERS, StatusFilter, WORKSPACE, status_details_of,
    status_value_of,
};
use self::invoice_model::{
    CURRENCY_FORMAT, CURRENCY_LOCALE, FULL_RANGE, empty_line_of, format_amount,
    invoice_count_label, invoices_in_range, matches_status, total_of,
};
use self::motion_parts::height_presence_of;

fn list_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn status_filter_of(value: &str) -> Option<StatusFilter> {
    let found = STATUS_FILTERS
        .iter()
        .find(|filter| status_value_of(filter.id) == value);
    let filter = found?;
    Some(filter.id)
}

fn invoices_of_status(status: StatusFilter) -> Vec<&'static Invoice> {
    let kept = INVOICES
        .iter()
        .filter(|invoice| matches_status(invoice, status));
    kept.collect()
}

fn invoice_key_of(invoice: &&'static Invoice) -> &'static str {
    invoice.id
}

struct InvoiceRow {
    key: Key,
    invoice: &'static Invoice,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(InvoiceRow);

impl InvoiceRow {
    #[track_caller]
    pub fn new(invoice: &'static Invoice, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            invoice,
            presence,
            motion,
        }
    }
}

impl RenderOnce for InvoiceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            invoice,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let status = status_details_of(invoice.status);
        let amount = format_amount(invoice.amount);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(rems(3.5))
                            .items_center()
                            .gap_3()
                            .px_4(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().muted_foreground)
                                    .hidden()
                                    .size_8()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg)
                                    .sm(|look| look.flex()),
                            )
                            .child(FileTextIcon::new()),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(invoice.client),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(format!("{} · {}", invoice.number, invoice.issued_on)),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .items_end()
                                    .gap_1()
                                    .sm(|look| look.flex_row_reverse().items_center().gap_4()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular()
                                            .sm(|look| look.w_20().text_right()),
                                    )
                                    .child(amount),
                            )
                            .child(
                                Chip::new()
                                    .color(css_color(status.color))
                                    .child(status.label),
                            ),
                    ),
            )
            .carried(presence)
    }
}

struct NoMatch {
    key: Key,
    line: String,
    on_reset: EventHandler<()>,
}

component!(NoMatch);

impl NoMatch {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            line: String::new(),
            on_reset: Callback::new(|_| {}),
        }
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn on_reset(mut self, on_reset: impl Fn(()) + 'static) -> Self {
        self.on_reset = Callback::new(on_reset);
        self
    }
}

impl RenderOnce for NoMatch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { line, on_reset, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .px_6()
                    .py_10()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_9()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(FileTextIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_4()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Nothing matches these filters"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_1()
                            .max_w_96()
                            .text_size(px(13.0))
                            .balance(),
                    )
                    .child(line),
            )
            .child(
                Button::new()
                    .look(Look::new().mt_4())
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| on_reset.call(()))
                    .child(XIcon::new())
                    .child("Reset filters"),
            )
    }
}

pub struct Filters01 {
    key: Key,
}

component!(Filters01);
ndekoui_gpui::default_new!(Filters01);

#[allow(dead_code)]
impl Filters01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Filters01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let status = use_signal(window, cx, || StatusFilter::All);
        let range = use_signal(window, cx, || FULL_RANGE);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let height_presence = height_presence_of(should_reduce_motion());
        let current_status = status();
        let current_range = range();
        let status_invoices = invoices_of_status(current_status);
        let shown = invoices_in_range(&status_invoices, current_range);
        let shown_count = shown.len();
        let shown_value = shown_count as f64;
        let shown_total = total_of(&shown);
        let is_empty = shown_count == 0;
        let count_noun = invoice_count_label(shown_count);
        let status_value = status_value_of(current_status);
        let list = use_presence_list(window, cx, &shown, invoice_key_of, PresenceMode::Sync);
        let rows = list.rows();
        let no_match = use_presence(window, cx, is_empty, height_presence);
        let kept_line = use_hook(window, cx, || CopyValue::new(String::new()));
        if is_empty {
            let line = empty_line_of(current_status, current_range);
            kept_line.set(line);
        }
        let line = kept_line.cloned();
        let pick_status = {
            let status = status.clone();
            move |value: String| {
                if let Some(filter) = status_filter_of(&value) {
                    status.set(filter);
                }
            }
        };
        let reset_filters = {
            let range = range.clone();
            move |()| {
                status.set(StatusFilter::All);
                range.set(FULL_RANGE);
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .w_full(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(48.0))
                            .flex_col()
                            .gap_4()
                            .px_4()
                            .py_6()
                            .md(|look| look.px_6().py_10()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_end()
                                    .justify_between()
                                    .gap_x_4()
                                    .gap_y_1(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_0p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance(),
                                            )
                                            .child(WORKSPACE.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(format!(
                                                "{} · Illustrative figures",
                                                WORKSPACE.period
                                            )),
                                    ),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        MotionNumber::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .value(shown_value),
                                    )
                                    .child(format!(" {count_noun} · "))
                                    .child(
                                        MotionNumber::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .value(shown_total)
                                            .locale(CURRENCY_LOCALE)
                                            .format(CURRENCY_FORMAT),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_2())
                            .child(
                                Tabs::new()
                                    .value(status_value)
                                    .on_value_change(pick_status)
                                    .child(
                                        TabsList::new()
                                            .variant(TabsListVariant::Segmented)
                                            .aria_label("Status")
                                            .children(STATUS_FILTERS.iter().map(|filter| {
                                                TabsTab::new()
                                                    .key(filter.label)
                                                    .value(status_value_of(filter.id))
                                                    .child(filter.label)
                                            })),
                                    ),
                            )
                            .child(
                                AmountFilter::new(status_invoices, current_range)
                                    .on_value_change(move |next: AmountRange| range.set(next)),
                            ),
                    )
                    .child(
                        div()
                            .look(list_surface_look())
                            .role(Role::Region)
                            .aria_label("Matching invoices")
                            .child(
                                div()
                                    .look(Look::new().max_h(rems(30.0)).overflow_y_scroll())
                                    .role(Role::List)
                                    .children(rows.into_iter().map(|row| {
                                        InvoiceRow::new(row.item, row.presence, height_presence)
                                            .key(row.key)
                                    })),
                            )
                            .when(no_match.is_mounted(), |parent| {
                                parent.child(
                                    div()
                                        .look(cn([Look::new().overflow_hidden(), no_match.look()]))
                                        .child(NoMatch::new().line(line).on_reset(reset_filters))
                                        .carried(no_match),
                                )
                            }),
                    ),
            )
    }
}
