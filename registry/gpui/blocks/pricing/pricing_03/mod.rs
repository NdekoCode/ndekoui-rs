pub mod data;
pub mod estimate_card;
pub mod meter_slider;
pub mod plan_columns;
pub mod pricing_model;

use ndekoui_gpui::motion::use_travel_group;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, key_delay_of, spoken_unless, use_press,
};
use crate::components::lib::words::count_of;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::data::{BillingPeriod, HOUR_RANGE, Plan, SEAT_RANGE, SECTION, START};
use self::estimate_card::EstimateCard;
use self::meter_slider::MeterSlider;
use self::plan_columns::PlanColumns;
use self::pricing_model::{
    CapNotice, MONEY_FORMAT, Usage, cap_notice_of, estimate_of, fitting_plan_of, format_money,
    hour_ticks_of, period_order_of, seat_ticks_of, yearly_saving_of,
};

const MONTHLY: &str = "monthly";

const YEARLY: &str = "yearly";

const FIX: &str = "fix";

const DEMO_SEATS: f64 = 14.0;

const DEMO_HOURS_PER_PERSON: f64 = 30.0;

const DRAG_STEP_MS: u64 = 110;

const LOOP_AFTER_MS: f64 = 3200.0;

fn numbers_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .grid()
        .grid_cols(1)
        .gap_x_8()
        .gap_y_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .at_container(px(448.0), |look| look.p_5())
        .at_container(px(672.0), |look| look.grid_cols(2))
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn periods() -> Vec<Segment> {
    vec![
        Segment::new(MONTHLY, "Monthly"),
        Segment::new(YEARLY, "Yearly"),
    ]
}

fn period_value_of(period: BillingPeriod) -> &'static str {
    match period {
        BillingPeriod::Monthly => MONTHLY,
        BillingPeriod::Yearly => YEARLY,
    }
}

fn period_of_value(value: &str) -> Option<BillingPeriod> {
    match value {
        MONTHLY => Some(BillingPeriod::Monthly),
        YEARLY => Some(BillingPeriod::Yearly),
        _ => None,
    }
}

fn drag_steps(
    from: f64,
    to: f64,
    write: impl Fn(f64) + Copy + 'static,
    start_after: u64,
) -> Vec<AutoplayStep> {
    let distance = to - from;
    let direction = distance.signum();
    let span = distance.abs();
    let count = span as usize;
    let mut steps = Vec::new();
    for index in 0..count {
        let walked = index + 1;
        let walked_notches = walked as f64;
        let offset = walked_notches * direction;
        let value = from + offset;
        let delay = key_delay_of(index, start_after, DRAG_STEP_MS);
        let after = delay as f64;
        let step = AutoplayStep::new(after, {
            let write = write.clone();
            move || write(value)
        });
        steps.push(step);
    }
    steps
}

fn saving_words_of(period: BillingPeriod, saving: f64) -> Vec<WordRollWord> {
    let text = format_money(saving);
    let number = MotionNumber::new()
        .look(
            Look::new()
                .text_color(theme().foreground)
                .font_weight(FontWeight::MEDIUM),
        )
        .value(saving)
        .format(MONEY_FORMAT)
        .into_any_element();
    let amount = WordRollWord::node("saving", text, number);
    if period == BillingPeriod::Yearly {
        return vec!["Saving".into(), amount, "a".into(), "year".into()];
    }
    vec!["Yearly".into(), "billing".into(), "saves".into(), amount]
}

fn announcement_of(fit: &Plan, notice: Option<CapNotice>) -> String {
    let fit_name = fit.name;
    let Some(notice) = notice else {
        return format!("{fit_name} fits your numbers.");
    };
    let notice_name = notice.plan.name;
    let seats = notice.seats;
    format!("{fit_name} fits. {notice_name} holds up to {seats} seats.")
}

pub struct Pricing03 {
    key: Key,
}

component!(Pricing03);
ndekoui_gpui::default_new!(Pricing03);

#[allow(dead_code)]
impl Pricing03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Pricing03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let seats = use_signal(window, cx, || START.seats);
        let hours_per_person = use_signal(window, cx, || START.hours_per_person);
        let period = use_signal(window, cx, || START.period);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let marker = use_travel_group(window, cx);
        let seats_id = use_id(window, cx);
        let hours_id = use_id(window, cx);
        let usage = Usage {
            seats: seats(),
            hours_per_person: hours_per_person(),
            period: period(),
        };
        let fit = fitting_plan_of(usage);
        let estimate = estimate_of(fit, usage);
        let notice = cap_notice_of(usage, fit);
        let seat_ticks = seat_ticks_of(usage);
        let hour_ticks = hour_ticks_of(usage);
        let saving = yearly_saving_of(fit, usage.seats);
        let saving_words = saving_words_of(usage.period, saving);
        let period_order = period_order_of(usage.period);
        let period_value = period_value_of(usage.period);
        let is_fix_pressed = pressed() == Some(FIX);
        let fix_seats = {
            let notice = notice.clone();
            let seats = seats.clone();
            move || {
                let Some(notice) = notice else {
                    return;
                };
                seats.set(notice.seats);
            }
        };
        let start_over = {
            let hours_per_person = hours_per_person.clone();
            let period = period.clone();
            let seats = seats.clone();
            move || {
                seats.set(START.seats);
                hours_per_person.set(START.hours_per_person);
                period.set(START.period);
            }
        };
        let seats_text_of = use_callback(window, cx, {
            let usage = usage.clone();
            move |value: f64| {
                let value_usage = Usage {
                    seats: value,
                    ..usage
                };
                let plan = fitting_plan_of(value_usage);
                let label = count_of(value as usize, "seat", None);
                format!("{label}, {} fits", plan.name)
            }
        });
        let hours_text_of = use_callback(window, cx, {
            let usage = usage.clone();
            move |value: f64| {
                let value_usage = Usage {
                    hours_per_person: value,
                    ..usage
                };
                let plan = fitting_plan_of(value_usage);
                let label = count_of(value as usize, "hour", None);
                format!("{label} each, {} fits", plan.name)
            }
        });
        let write_seats = move |value: f64| seats.set(value);
        let write_hours = move |value: f64| hours_per_person.set(value);
        let change_period = {
            let period = period.clone();
            move |value: String| {
                let Some(next) = period_of_value(&value) else {
                    return;
                };
                period.set(next);
            }
        };
        let mut steps = drag_steps(START.seats, DEMO_SEATS, write_seats, 1400);
        steps.push(AutoplayStep::new(1700.0, move || press.call(FIX)));
        let press_lead = PRESS_LEAD_MS as f64;
        steps.push(AutoplayStep::new(press_lead, fix_seats));
        let hour_drag = drag_steps(
            START.hours_per_person,
            DEMO_HOURS_PER_PERSON,
            write_hours,
            1500,
        );
        steps.extend(hour_drag);
        steps.push(AutoplayStep::new(1600.0, move || {
            period.set(BillingPeriod::Yearly);
        }));
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(start_over);
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let is_autoplaying = autoplay.is_autoplaying();
        let announcement = announcement_of(fit, notice);
        let spoken = spoken_unless(is_autoplaying, &announcement);
        let message = spoken.to_string();
        div()
            .look(Look::new().container())
            .child(
                div()
                    .look(cn([
                        Look::new()
                            .mx_auto()
                            .flex()
                            .min_h(rems(55.0))
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_8()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.gap_10().px_6().py_24()),
                        Look::new().min_h(kept.min_height()),
                    ]))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_6()
                                    .at_container(px(896.0), |look| {
                                        look.flex_row().items_end().justify_between()
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance()
                                                    .at_container(px(672.0), |look| {
                                                        look.text_3xl().line_height(rems(2.25))
                                                    }),
                                            )
                                            .child(SECTION.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_base()
                                                    .line_height(rems(1.5)),
                                            )
                                            .child(SECTION.description),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_3()
                                            .gap_y_2(),
                                    )
                                    .child(
                                        Segments::new()
                                            .value(period_value)
                                            .segments(periods())
                                            .on_value_change(change_period)
                                            .label("Billing period"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(
                                                WordRoll::new()
                                                    .words(saving_words)
                                                    .value(period_order),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .grid_cols(1)
                                    .items_start()
                                    .gap_6()
                                    .at_container(px(896.0), |look| {
                                        look.grid_columns(&[Track::Fr(1.0), Track::Rem(20.0)])
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_4())
                                    .child(
                                        div()
                                            .look(numbers_look())
                                            .child(
                                                MeterSlider::new(
                                                    SEAT_RANGE,
                                                    seat_ticks,
                                                    move |event| seats_text_of.call(event),
                                                )
                                                .id(seats_id)
                                                .label("People who record")
                                                .unit("seats")
                                                .value(usage.seats)
                                                .on_value_change(move |value: f64| {
                                                    write_seats(value)
                                                }),
                                            )
                                            .child(
                                                MeterSlider::new(
                                                    HOUR_RANGE,
                                                    hour_ticks,
                                                    move |event| hours_text_of.call(event),
                                                )
                                                .id(hours_id)
                                                .label("Hours each one records a month")
                                                .unit("hours")
                                                .value(usage.hours_per_person)
                                                .on_value_change(move |value: f64| {
                                                    write_hours(value)
                                                }),
                                            ),
                                    )
                                    .child(PlanColumns::new(usage.period, fit, marker)),
                            )
                            .child(
                                EstimateCard::new(estimate, usage.period)
                                    .when_some(notice, |parent, notice| parent.notice(notice))
                                    .is_fix_pressed(is_fix_pressed)
                                    .on_fix(move |()| fix_seats()),
                            ),
                    )
                    .child(autoplay.probe())
                    .child(kept.probe()),
            )
            .child(LiveRegion::new().message(message))
    }
}
