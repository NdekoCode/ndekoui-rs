use ndekoui_gpui::html;
use ndekoui_gpui::motion::{CubicBezier, Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone)]
struct BillingPeriod {
    value: &'static str,
    label: &'static str,
    saving: Option<&'static str>,
}

const BILLING_PERIODS: [BillingPeriod; 2] = [
    BillingPeriod {
        value: "monthly",
        label: "Monthly",
        saving: None,
    },
    BillingPeriod {
        value: "yearly",
        label: "Yearly",
        saving: Some("-20%"),
    },
];

const INDICATOR_TRANSITION: Transition =
    Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

fn indicator_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .z(-10)
        .rounded(theme().radius_md)
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn period_option_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_7()
        .cursor_pointer()
        .select_none()
        .items_center()
        .justify_center()
        .gap_1p5()
        .whitespace_nowrap()
        .rounded(theme().radius_md)
        .px_3()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .has_data("checked", |look| look.text_color(theme().foreground))
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn indicator_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    INDICATOR_TRANSITION
}

fn saving_tone_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new()
            .text_color(theme().success_foreground)
            .transition(Moves::COLORS, 150, Curve::Default);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
}

struct Indicator {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(Indicator);

impl Indicator {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for Indicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div().look(indicator_look()).carried(mark)
    }
}

pub struct Radio20 {
    key: Key,
}

component!(Radio20);
ndekoui_gpui::default_new!(Radio20);

#[allow(dead_code)]
impl Radio20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio20 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let indicator = use_travel_group(window, cx);
        let period = use_signal(window, cx, || "yearly".to_string());
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let indicator_transition = indicator_transition_of(should_reduce_motion());
        let picked = period();
        let change_period = move |next: String| period.set(next);
        RadioGroup::new()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .flex()
                    .gap_0p5()
                    .rounded(theme().radius_lg)
                    .p_0p5(),
            )
            .value(picked.clone())
            .on_value_change(change_period)
            .aria_label("Billing period")
            .children(BILLING_PERIODS.iter().map(|option| {
                html::label()
                    .key(option.value)
                    .look(period_option_look())
                    .child(
                        RadioGroupItem::new()
                            .look(Look::new().sr_only())
                            .value(option.value),
                    )
                    .when(picked == option.value, |parent| {
                        parent.child(Indicator::new(indicator, indicator_transition))
                    })
                    .child(option.label)
                    .when_some(option.saving, |parent, saving| {
                        parent.child(
                            div()
                                .look(saving_tone_of(picked == option.value))
                                .child(saving),
                        )
                    })
            }))
    }
}
