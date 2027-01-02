use gpui::{Empty, FocusHandle, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::InfoIcon;
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{BillingPeriod, SECTION};
use super::pricing_model::{
    CapNotice, Estimate, MONEY_FORMAT, format_money, format_rate, period_order_of,
    yearly_seat_bill_of,
};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn billing_words_of(period: BillingPeriod, estimate: &Estimate) -> Vec<WordRollWord> {
    if period == BillingPeriod::Monthly {
        return vec!["Billed".into(), "every".into(), "month".into()];
    }
    let yearly_bill = yearly_seat_bill_of(estimate);
    let text = format_money(yearly_bill);
    let number = MotionNumber::new()
        .value(yearly_bill)
        .format(MONEY_FORMAT)
        .into_any_element();
    let amount = WordRollWord::node("yearly-bill", text, number);
    vec![
        "Seats".into(),
        "billed".into(),
        amount,
        "once".into(),
        "a".into(),
        "year".into(),
    ]
}

struct Line {
    key: Key,
    term: &'static str,
    detail: AnyElement,
    children: Vec<AnyElement>,
}

component!(Line);

impl Line {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            term: "",
            detail: Empty.into_any_element(),
            children: Vec::new(),
        }
    }

    pub fn term(mut self, term: &'static str) -> Self {
        self.term = term;
        self
    }

    pub fn detail(mut self, detail: impl IntoElement) -> Self {
        self.detail = detail.into_any_element();
        self
    }
}

impl ParentElement for Line {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Line {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            term,
            detail,
            children,
            ..
        } = self;

        div()
            .look(Look::new().flex().items_start().justify_between().gap_3())
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                    .child(div().child(term))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(detail),
                    ),
            )
            .child(
                div()
                    .look(Look::new().font_weight(FontWeight::MEDIUM).tabular())
                    .children(children),
            )
    }
}

struct Notice {
    key: Key,
    notice: CapNotice,
    is_fix_pressed: bool,
    on_fix: EventHandler<()>,
}

component!(Notice);

impl Notice {
    #[track_caller]
    pub fn new(notice: CapNotice) -> Self {
        Self {
            key: Key::here(),
            notice,
            is_fix_pressed: false,
            on_fix: Callback::new(|_| {}),
        }
    }

    pub fn is_fix_pressed(mut self, is_fix_pressed: bool) -> Self {
        self.is_fix_pressed = is_fix_pressed;
        self
    }

    pub fn on_fix(mut self, on_fix: impl Fn(()) + 'static) -> Self {
        self.on_fix = Callback::new(on_fix);
        self
    }
}

impl RenderOnce for Notice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            notice,
            is_fix_pressed,
            on_fix,
            ..
        } = self;

        let total = format_money(notice.total);
        let name = notice.plan.name;
        let seats = notice.seats;
        let sentence = format!(
            "{name} holds up to {seats} seats. With {seats} seats there, your month comes to {total}."
        );
        let action = format!("Use {seats} seats on {name}");
        let pressed = pressed_quiet_of(is_fix_pressed);
        let looks = cn([Look::new().ml_6().self_start(), pressed]);
        div().look(Look::new().pt_4()).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().info.opacity(0.1))
                        .flex()
                        .flex_col()
                        .gap_2p5()
                        .rounded(theme().radius_lg)
                        .p_3(),
                )
                .child(
                    div()
                        .look(Look::new().flex().gap_2().text_size(px(13.0)))
                        .child(
                            InfoIcon::new().look(
                                Look::new()
                                    .text_color(theme().info_foreground)
                                    .mt_0p5()
                                    .size_4()
                                    .flex_shrink_0(),
                            ),
                        )
                        .child(div().look(Look::new().min_w_0()).child(sentence)),
                )
                .child(
                    Button::new()
                        .look(looks)
                        .r#type("button")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| on_fix.call(()))
                        .child(action),
                ),
        )
    }
}

pub struct EstimateCard {
    key: Key,
    estimate: Estimate,
    period: BillingPeriod,
    notice: Option<CapNotice>,
    is_fix_pressed: bool,
    on_fix: EventHandler<()>,
}

component!(EstimateCard);

#[allow(dead_code)]
impl EstimateCard {
    #[track_caller]
    pub fn new(estimate: Estimate, period: BillingPeriod) -> Self {
        Self {
            key: Key::here(),
            estimate,
            period,
            notice: None,
            is_fix_pressed: false,
            on_fix: Callback::new(|_| {}),
        }
    }

    pub fn notice(mut self, notice: CapNotice) -> Self {
        self.notice = Some(notice);
        self
    }

    pub fn is_fix_pressed(mut self, is_fix_pressed: bool) -> Self {
        self.is_fix_pressed = is_fix_pressed;
        self
    }

    pub fn on_fix(mut self, on_fix: impl Fn(()) + 'static) -> Self {
        self.on_fix = Callback::new(on_fix);
        self
    }
}

impl RenderOnce for EstimateCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            estimate,
            period,
            notice,
            is_fix_pressed,
            on_fix,
            ..
        } = self;

        let start_link = use_signal(window, cx, || None::<FocusHandle>);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let presence_motion = row_presence_of(should_reduce_motion());
        let has_notice = notice.is_some();
        let presence = use_presence(window, cx, has_notice, presence_motion);
        let kept_notice = use_hook(window, cx, || CopyValue::new(notice));
        let last_notice = kept_notice.cloned();
        let shown_notice = notice.or(last_notice);
        kept_notice.set(shown_notice);
        let plan_name = estimate.plan.name;
        let title = format!("Your month on {plan_name}");
        let action = format!("Start with {plan_name}");
        let extra_hour_price = format_rate(estimate.plan.price_per_extra_hour);
        let billing_words = billing_words_of(period, &estimate);
        let period_order = period_order_of(period);
        let fix_by_hand = {
            let start_link = start_link.clone();
            move |()| {
                on_fix.call(());
                let Some(link) = start_link.cloned() else {
                    return;
                };
                spawn(async move {
                    control::focus(&link);
                });
            }
        };
        let seats_detail = Roots::new()
            .child(MotionNumber::new().value(estimate.seats))
            .child(" × ")
            .child(
                MotionNumber::new()
                    .value(estimate.seat_price)
                    .format(MONEY_FORMAT),
            )
            .into_any_element();
        let hours_detail = Roots::new()
            .child(MotionNumber::new().value(estimate.included_hours))
            .child(" included with the seats")
            .into_any_element();
        let extra_detail = Roots::new()
            .child(MotionNumber::new().value(estimate.extra_hours))
            .child(format!(" × {extra_hour_price}"))
            .into_any_element();
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Your estimate")
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(WordRoll::new().text(title)),
                    )
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Secondary)
                            .child("Illustrative"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_4()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .text_size(px(13.0)),
                    )
                    .child(
                        Line::new().term("Seats").detail(seats_detail).child(
                            MotionNumber::new()
                                .value(estimate.seat_cost)
                                .format(MONEY_FORMAT),
                        ),
                    )
                    .child(
                        Line::new()
                            .term("Hours recorded")
                            .detail(hours_detail)
                            .child(
                                MotionNumber::new()
                                    .value(estimate.recorded_hours)
                                    .suffix(" h"),
                            ),
                    )
                    .child(
                        Line::new().term("Extra hours").detail(extra_detail).child(
                            MotionNumber::new()
                                .value(estimate.extra_cost)
                                .format(MONEY_FORMAT),
                        ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .mt_4()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(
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
                                    .look(Look::new().text_size(px(13.0)))
                                    .child("Total per month"),
                            )
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_size(rems(1.75))
                                            .line_height(relative(1.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(estimate.total)
                                    .format(MONEY_FORMAT),
                            ),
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
                            .child(WordRoll::new().words(billing_words).value(period_order)),
                    ),
            )
            .when(presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden(), presence.look()]))
                        .when_some(shown_notice, |parent, shown| {
                            parent.child(
                                Notice::new(shown)
                                    .is_fix_pressed(is_fix_pressed)
                                    .on_fix(fix_by_hand),
                            )
                        })
                        .carried(presence),
                )
            })
            .child(
                Button::new()
                    .look(Look::new().mt_5().w_full())
                    .size(ButtonSize::Lg)
                    .href("#")
                    .on_mounted(move |event: FocusHandle| start_link.set(Some(event)))
                    .child(WordRoll::new().text(action)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_3()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(SECTION.footnote),
            )
    }
}
