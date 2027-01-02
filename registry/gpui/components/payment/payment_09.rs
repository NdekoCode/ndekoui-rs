use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{html, toast};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::words::count_of;
use crate::components::payment::parts::money::{MONEY, money_of_cents};
use crate::components::payment::parts::panel::{DetailRow, Panel, morph_state_of, use_work};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::ButtonSize;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::slider::Slider;

const CHANGE_MS: u64 = 1200;

const CYCLE_DAYS: i64 = 30;

const STARTING_DAYS_LEFT: f64 = 18.0;

fn row_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::COLORS, 150, Curve::Default)
        .has_data("checked", |look| look.bg(theme().foreground.opacity(0.07)))
}

#[derive(Clone)]
struct Plan {
    id: &'static str,
    name: &'static str,
    detail: &'static str,
    cents: i64,
}

static PLANS: [Plan; 3] = [
    Plan {
        id: "solo",
        name: "Solo",
        detail: "1 person, 5 projects",
        cents: 1_200,
    },
    Plan {
        id: "studio",
        name: "Studio",
        detail: "8 people, 40 projects",
        cents: 2_900,
    },
    Plan {
        id: "fleet",
        name: "Fleet",
        detail: "50 people, no project limit",
        cents: 7_900,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Proration {
    credit: i64,
    charge: i64,
}

impl Proration {
    fn due(self) -> i64 {
        let difference = self.charge - self.credit;
        difference.max(0)
    }

    fn kept_credit(self) -> i64 {
        let difference = self.credit - self.charge;
        difference.max(0)
    }
}

fn plan_of(id: &str) -> &'static Plan {
    let plan = PLANS.iter().find(|plan| plan.id == id);
    plan.unwrap_or(&PLANS[0])
}

fn part_of(cents: i64, days: i64) -> i64 {
    let whole = cents * days;
    (whole + CYCLE_DAYS / 2) / CYCLE_DAYS
}

fn proration_of(current: &str, next: &str, days: i64) -> Proration {
    Proration {
        credit: part_of(plan_of(current).cents, days),
        charge: part_of(plan_of(next).cents, days),
    }
}

fn day_words_of(days: i64) -> String {
    let count = usize::try_from(days).unwrap_or(0);
    count_of(count, "day", None)
}

fn next_bill_of(proration: Proration, next: &str) -> i64 {
    let bill = plan_of(next).cents - proration.kept_credit();
    bill.max(0)
}

fn action_of(current: &str, next: &str) -> String {
    if current == next {
        return "This is your plan".to_string();
    }
    format!("Change to {}", plan_of(next).name)
}

fn note_of(proration: Proration) -> String {
    let kept = proration.kept_credit();
    if kept > 0 {
        let kept = money_of_cents(kept);
        return format!("Nothing to pay today. {kept} is taken off your next bill.");
    }
    "You pay only for the days that are left.".to_string()
}

pub struct Payment09 {
    key: Key,
}

component!(Payment09);
ndekoui_gpui::default_new!(Payment09);

#[allow(dead_code)]
impl Payment09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Payment09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current = use_signal(window, cx, || "studio");
        let picked = use_signal(window, cx, || "fleet".to_string());
        let days = use_signal(window, cx, || STARTING_DAYS_LEFT);
        let is_changing = use_signal(window, cx, || false);
        let days_left = days() as i64;
        let proration = proration_of(current(), &picked(), days_left);
        let is_same = current() == picked();
        let old_name = plan_of(current()).name;
        let new_name = plan_of(&picked()).name;

        use_work(window, cx, is_changing, CHANGE_MS, {
            let current = current.clone();
            let picked = picked.clone();
            move || {
                let plan = plan_of(&picked());
                current.set(plan.id);
                toast::success("Plan changed", ToastOptions::new());
            }
        });

        Panel::new()
            .title("Change the plan")
            .hint(format!(
                "Billed on the 1st, {} left in this month",
                day_words_of(days_left)
            ))
            .child(
                RadioGroup::new()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .aria_label("Plan")
                    .value(picked())
                    .disabled(is_changing())
                    .on_value_change({
                        let picked = picked.clone();
                        move |next: String| picked.set(next)
                    })
                    .children(PLANS.iter().map(|plan| {
                        html::label()
                            .key(plan.id)
                            .look(row_look())
                            .child(RadioGroupItem::new().value(plan.id))
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(plan.name)
                                            .when(plan.id == current(), |parent| {
                                                parent.child(
                                                    Badge::new()
                                                        .variant(BadgeVariant::Secondary)
                                                        .child("Current"),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(plan.detail),
                                    ),
                            )
                            .child(
                                html::inline()
                                    .look(Look::new().text_size(px(13.0)).tabular())
                                    .child(money_of_cents(plan.cents))
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child(" a month"),
                                    ),
                            )
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Days left when you change"),
                            )
                            .child(
                                div()
                                    .look(Look::new().tabular())
                                    .child(format!("{days_left} of {CYCLE_DAYS}")),
                            ),
                    )
                    .child(
                        Slider::new()
                            .value(vec![days()])
                            .min(1.0)
                            .max(30.0)
                            .step(1.0)
                            .thumb_labels(vec!["Days left".to_string()])
                            .disabled(is_changing())
                            .on_value_change(move |next: Vec<f64>| {
                                let first = next.first().copied();
                                days.set(first.unwrap_or(STARTING_DAYS_LEFT));
                            }),
                    ),
            )
            .child(
                Fold::new().open(!is_same).child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.03))
                                .flex()
                                .flex_col()
                                .gap_2()
                                .rounded(theme().radius_lg)
                                .p_3(),
                        )
                        .child(
                            DetailRow::new()
                                .label(format!("{new_name}, {}", day_words_of(days_left)))
                                .child(money_of_cents(proration.charge)),
                        )
                        .child(
                            DetailRow::new()
                                .label(format!("{old_name}, not used"))
                                .child(money_of_cents(-proration.credit)),
                        )
                        .child(
                            DetailRow::new().label("Due today").child(
                                MotionNumber::new()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .value(proration.due() as f64 / 100.0)
                                    .format(MONEY),
                            ),
                        )
                        .child(
                            DetailRow::new()
                                .label("Next bill, on the 1st")
                                .child(money_of_cents(next_bill_of(proration, &picked()))),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pt_1()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(note_of(proration)),
                        ),
                ),
            )
            .child(
                MorphButton::new()
                    .look(Look::new().w_full())
                    .state(morph_state_of(is_changing()))
                    .labels(MorphLabels::new(
                        action_of(current(), &picked()),
                        "Changing the plan",
                        "Changed",
                    ))
                    .size(ButtonSize::Lg)
                    .disabled(is_same)
                    .on_click(move |_| is_changing.set(true)),
            )
    }
}
