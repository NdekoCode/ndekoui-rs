use std::borrow::Cow;

use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BriefcaseIcon, CheckIcon, ClockIcon, DownloadIcon};
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::ButtonVariant;
use crate::components::ui::chip::Chip;

use super::parts::action_button::{ActionButton, ActionLabels, use_timed_action};
use super::parts::modal_frame::{
    ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize, ModalTitle,
};
use super::parts::swap::Swap;

#[derive(Clone)]
struct TimeEntry {
    id: &'static str,
    task: &'static str,
    date: &'static str,
    minutes: u32,
}

const ENTRIES: [TimeEntry; 3] = [
    TimeEntry {
        id: "entry-1",
        task: "Design system audit",
        date: "Mon 5 Oct",
        minutes: 270,
    },
    TimeEntry {
        id: "entry-2",
        task: "Onboarding screens",
        date: "Wed 7 Oct",
        minutes: 90,
    },
    TimeEntry {
        id: "entry-3",
        task: "Review with the client",
        date: "Fri 9 Oct",
        minutes: 120,
    },
];

const HOURLY_RATE: f64 = 62.0;

const FEE_PERCENT: f64 = 10.0;

const MINUTES_PER_HOUR: u32 = 60;

fn client_gem_look() -> Look {
    Look::new().var("gem", theme().info)
}

const EXPORT_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Export invoice"),
    working: Cow::Borrowed("Exporting"),
    done: Cow::Borrowed("Exported"),
};

fn money(value: f64) -> String {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn duration_of(minutes: u32) -> String {
    let hours = minutes / MINUTES_PER_HOUR;
    let rest = minutes % MINUTES_PER_HOUR;
    format!("{hours}h {rest:02}m")
}

fn total_minutes_of(entries: &[TimeEntry]) -> u32 {
    let mut total = 0;
    for entry in entries {
        total += entry.minutes;
    }
    total
}

fn payment_labels_of(is_paid: bool) -> ActionLabels {
    if is_paid {
        return ActionLabels {
            idle: Cow::Borrowed("Mark as unpaid"),
            working: Cow::Borrowed("Saving"),
            done: Cow::Borrowed("Saved"),
        };
    }
    ActionLabels {
        idle: Cow::Borrowed("Mark as paid"),
        working: Cow::Borrowed("Saving"),
        done: Cow::Borrowed("Saved"),
    }
}

struct StatusChip {
    key: Key,
    is_paid: bool,
}

component!(StatusChip);

impl StatusChip {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_paid: false,
        }
    }

    pub fn is_paid(mut self, is_paid: bool) -> Self {
        self.is_paid = is_paid;
        self
    }
}

impl RenderOnce for StatusChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { is_paid, .. } = self;

        let status_key = is_paid.to_string();
        Swap::new().swap_key(status_key).content(move || {
            Roots::new()
                .when(is_paid, |parent| {
                    parent.child(
                        Chip::new()
                            .color(theme().success)
                            .child(CheckIcon::new().stroke_width(2.5))
                            .child("Paid"),
                    )
                })
                .when(!is_paid, |parent| {
                    parent.child(
                        Chip::new()
                            .color(theme().warning)
                            .child(ClockIcon::new().stroke_width(2.25))
                            .child("Pending"),
                    )
                })
        })
    }
}

struct EntriesTable {
    key: Key,
    total_minutes: u32,
}

component!(EntriesTable);

impl EntriesTable {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            total_minutes: 0,
        }
    }

    pub fn total_minutes(mut self, total_minutes: u32) -> Self {
        self.total_minutes = total_minutes;
        self
    }
}

impl RenderOnce for EntriesTable {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { total_minutes, .. } = self;

        let total = duration_of(total_minutes);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .overflow_hidden()
                    .rounded(theme().radius_xl),
            )
            .child(
                html::table()
                    .look(Look::new().w_full().text_size(px(13.0)))
                    .child(
                        html::caption()
                            .look(Look::new().sr_only())
                            .child("Time entries of the invoice"),
                    )
                    .child(
                        html::table_part().child(
                            html::table_row()
                                .look(
                                    Look::new()
                                        .hairline_b()
                                        .border_color(theme().border)
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .px_3()
                                                .py_2()
                                                .text_left()
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Task"),
                                )
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .px_3()
                                                .py_2()
                                                .text_left()
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Date"),
                                )
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .px_3()
                                                .py_2()
                                                .text_right()
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Time"),
                                ),
                        ),
                    )
                    .child(html::table_part().children(ENTRIES.iter().map(|entry| {
                        html::table_row()
                            .key(entry.id)
                            .look(Look::new().hairline_b().border_color(theme().border))
                            .child(
                                html::table_cell()
                                    .look(Look::new().w_full().max_w_0().truncate().px_3().py_2p5())
                                    .child(entry.task),
                            )
                            .child(
                                html::table_cell()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_3()
                                            .py_2p5()
                                            .whitespace_nowrap(),
                                    )
                                    .child(entry.date),
                            )
                            .child(
                                html::table_cell()
                                    .look(
                                        Look::new()
                                            .px_3()
                                            .py_2p5()
                                            .text_right()
                                            .whitespace_nowrap()
                                            .tabular(),
                                    )
                                    .child(duration_of(entry.minutes)),
                            )
                    })))
                    .child(
                        html::table_part().child(
                            html::table_row()
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .px_3()
                                                .py_2p5()
                                                .text_left()
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .colspan(2)
                                        .child("Total"),
                                )
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .px_3()
                                                .py_2p5()
                                                .text_right()
                                                .font_weight(FontWeight::MEDIUM)
                                                .whitespace_nowrap()
                                                .tabular(),
                                        )
                                        .child(total),
                                ),
                        ),
                    ),
            )
    }
}

struct PaymentRecordContent {
    key: Key,
}

roots!(PaymentRecordContent);

impl PaymentRecordContent {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for PaymentRecordContent {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let is_paid = use_signal(window, cx, || false);
        let payment = use_timed_action(window, cx);
        let exporting = use_timed_action(window, cx);
        let total_minutes = total_minutes_of(&ENTRIES);
        let hours = f64::from(total_minutes) / f64::from(MINUTES_PER_HOUR);
        let earned = hours * HOURLY_RATE;
        let fee = earned * FEE_PERCENT / 100.0;
        let take_home = earned - fee;
        let payment_labels = payment_labels_of(is_paid());
        let toggle_paid = {
            let is_paid = is_paid.clone();
            let payment = payment.clone();
            move |_| {
                let flip = {
                    let is_paid = is_paid.clone();
                    move || {
                        let paid = is_paid;
                        let next = !paid();
                        paid.set(next);
                    }
                };
                payment.run(flip);
            }
        };
        let export_invoice = {
            let exporting = exporting.clone();
            move |_| exporting.run(|| {})
        };
        let rate = money(HOURLY_RATE);
        let rate_chip = format!("Hourly · {rate}");
        let worked = format!("{hours} h × {rate}");
        let fee_label = format!("Platform fee, {FEE_PERCENT}%");
        let fee_amount = money(fee);
        let fee_text = format!("−{fee_amount}");
        let earned_text = money(earned);
        let take_home_text = money(take_home);
        Roots::new()
            .child(
                ModalHeader::new()
                    .child(ModalTitle::new().child("Payment record"))
                    .child(ModalDescription::new().child("Invoice INV-2026-118 · October 2026")),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(2).gap_4())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Client"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .items_center()
                                            .gap_2()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(
                                        div()
                                            .look(cn([
                                                client_gem_look(),
                                                Look::new()
                                                    .using(|look, vars| {
                                                        look.gem_plate(
                                                            vars.color_or("gem", vars.current()),
                                                        )
                                                    })
                                                    .flex()
                                                    .size_5()
                                                    .flex_shrink_0()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(px(5.0)),
                                            ]))
                                            .child(
                                                BriefcaseIcon::new()
                                                    .look(Look::new().size_3())
                                                    .stroke_width(2.25),
                                            ),
                                    )
                                    .child(
                                        div().look(Look::new().truncate()).child("Fernwick Studio"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Job"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Product design"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_1p5())
                    .child(StatusChip::new().is_paid(is_paid()))
                    .child(Chip::new().color(theme().info).child(rate_chip)),
            )
            .child(EntriesTable::new().total_minutes(total_minutes))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2().text_size(px(13.0)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_4(),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(worked),
                            )
                            .child(div().look(Look::new().tabular()).child(earned_text)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_4(),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(fee_label),
                            )
                            .child(div().look(Look::new().tabular()).child(fee_text)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_end()
                                    .justify_between()
                                    .gap_4()
                                    .pt_2(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_0p5())
                                    .child(
                                        div()
                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                            .child("Take-home"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Illustrative figures"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .child(take_home_text),
                            ),
                    ),
            )
            .child(
                ModalFooter::new()
                    .child(
                        ActionButton::new(payment.state(), payment_labels)
                            .variant(ButtonVariant::Outline)
                            .on_click(toggle_paid),
                    )
                    .child(
                        ActionButton::new(exporting.state(), EXPORT_LABELS)
                            .idle_icon(|| DownloadIcon::new().into_any_element())
                            .on_click(export_invoice),
                    ),
            )
    }
}

fn payment_record(_: ()) -> AnyElement {
    PaymentRecordContent::new().into_any_element()
}

pub struct Modal14 {
    key: Key,
}

component!(Modal14);
ndekoui_gpui::default_new!(Modal14);

#[allow(dead_code)]
impl Modal14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal14 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(payment_record)
            .trigger_label("Open payment record")
            .size(ModalSize::Md)
    }
}
