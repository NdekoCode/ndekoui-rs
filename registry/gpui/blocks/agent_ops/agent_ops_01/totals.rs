use gpui::Empty;
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;

use super::data::PeriodId;
use super::session::Totals;

const USD: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

const PERIOD_IDS: [PeriodId; 2] = [PeriodId::Today, PeriodId::Week];

fn total_value_look() -> Look {
    Look::new()
        .text_2xl()
        .line_height(rems(2.0))
        .font_weight(FontWeight::SEMIBOLD)
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn period_words_of(period: PeriodId) -> &'static str {
    match period {
        PeriodId::Today => "today",
        PeriodId::Week => "this week",
    }
}

fn label_of(subject: &str, period: PeriodId) -> String {
    let words = period_words_of(period);
    format!("{subject} {words}")
}

fn labels_of(subject: &str) -> Vec<String> {
    let labels = PERIOD_IDS.iter();
    let labels = labels.map(|period| label_of(subject, *period));
    labels.collect()
}

fn waiting_tone_of(waiting: usize) -> Look {
    if waiting > 0 {
        return Look::new().text_color(theme().warning_foreground);
    }
    Look::new().text_color(theme().foreground)
}

struct TotalCell {
    key: Key,
    label: AnyElement,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(TotalCell);

impl TotalCell {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: Empty.into_any_element(),
            look: None,
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl IntoElement) -> Self {
        self.label = label.into_any_element();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for TotalCell {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TotalCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            look,
            children,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([total_value_look(), caller_looks]);

        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .gap_1()
                    .px_3()
                    .py_2p5()
                    .at_container(px(672.0), |look| look.px_4()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(label),
            )
            .child(div().look(looks).children(children))
    }
}

struct PeriodLabel {
    key: Key,
    subject: &'static str,
    period: PeriodId,
}

component!(PeriodLabel);

impl PeriodLabel {
    #[track_caller]
    pub fn new(period: PeriodId) -> Self {
        Self {
            key: Key::here(),
            subject: "",
            period,
        }
    }

    pub fn subject(mut self, subject: &'static str) -> Self {
        self.subject = subject;
        self
    }
}

impl RenderOnce for PeriodLabel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            subject, period, ..
        } = self;

        let text = label_of(subject, period);

        WordRoll::new().text(text).labels(labels_of(subject))
    }
}

pub struct TotalsBand {
    key: Key,
    totals: Totals,
    period: PeriodId,
}

component!(TotalsBand);

#[allow(dead_code)]
impl TotalsBand {
    #[track_caller]
    pub fn new(totals: Totals, period: PeriodId) -> Self {
        Self {
            key: Key::here(),
            totals,
            period,
        }
    }
}

impl RenderOnce for TotalsBand {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { totals, period, .. } = self;

        let runs = f64::from(totals.runs);
        let waiting = totals.waiting as f64;
        let failed = f64::from(totals.failed);
        let waiting_tone = waiting_tone_of(totals.waiting);

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .grid()
                    .grid_cols(2)
                    .gap_y_1()
                    .rounded(theme().radius_xl)
                    .p_2()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .at_container(px(672.0), |look| look.grid_cols(4))
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .child(
                TotalCell::new()
                    .label(PeriodLabel::new(period).subject("Runs").into_any_element())
                    .child(MotionNumber::new().value(runs)),
            )
            .child(
                TotalCell::new()
                    .look(waiting_tone)
                    .label("Waiting on you".into_any_element())
                    .child(MotionNumber::new().value(waiting)),
            )
            .child(
                TotalCell::new()
                    .label(
                        PeriodLabel::new(period)
                            .subject("Failed")
                            .into_any_element(),
                    )
                    .child(MotionNumber::new().value(failed)),
            )
            .child(
                TotalCell::new()
                    .label(PeriodLabel::new(period).subject("Spend").into_any_element())
                    .child(MotionNumber::new().value(totals.spend_usd).format(USD)),
            )
    }
}
