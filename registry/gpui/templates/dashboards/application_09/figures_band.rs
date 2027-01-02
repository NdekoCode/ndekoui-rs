use gpui::{Empty, Role};
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;

use super::data::{BUDGET_LABEL, FIGURE_LABELS, RequestId, request_of};

const WHOLE: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const ONE_DECIMAL: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const CENTS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

const RUNNING_LABELS: [&str; 2] = ["None running now", "1 running now"];

const OLDEST_LABELS: [&str; 5] = [
    "All answered",
    "Just arrived",
    "Waiting for 6 min",
    "Waiting for 14 min",
    "Waiting for 22 min",
];

fn dot_look() -> Look {
    Look::new()
        .bg(theme().warning)
        .size_1p5()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn labels_of(labels: &[&str]) -> Vec<String> {
    let owned = labels.iter().map(|label| label.to_string());
    owned.collect()
}

fn running_line_of(running_now: usize) -> String {
    if running_now == 0 {
        return "None running now".to_string();
    }
    format!("{running_now} running now")
}

fn oldest_line_of(pending: &[RequestId]) -> String {
    let Some(oldest) = pending.first() else {
        return "All answered".to_string();
    };
    let request = request_of(*oldest);
    request.waiting.to_string()
}

fn dot_look_of(has_dot: bool) -> Look {
    if has_dot {
        return dot_look();
    }
    cn([dot_look(), Look::new().opacity(0.0)])
}

struct Figure {
    key: Key,
    label: &'static str,
    has_dot: bool,
    detail: AnyElement,
    children: Vec<AnyElement>,
}

component!(Figure);

impl Figure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            has_dot: false,
            detail: Empty.into_any_element(),
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn has_dot(mut self, has_dot: bool) -> Self {
        self.has_dot = has_dot;
        self
    }

    pub fn detail(mut self, detail: impl IntoElement) -> Self {
        self.detail = detail.into_any_element();
        self
    }
}

impl ParentElement for Figure {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Figure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            has_dot,
            detail,
            children,
            ..
        } = self;

        let own_dot_look = dot_look_of(has_dot);
        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .flex_col()
                    .gap_1()
                    .rounded(theme().radius_lg)
                    .px_3()
                    .py_2p5(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(div().look(own_dot_look).data("aria-hidden", true))
                    .child(label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .text_2xl()
                            .line_height(rems(2.0))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .children(children),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(detail),
            )
    }
}

pub struct FiguresBand {
    key: Key,
    runs_today: u32,
    running_now: usize,
    pending: Vec<RequestId>,
    hours_saved: f64,
    spend_usd: f64,
}

component!(FiguresBand);

#[allow(dead_code)]
impl FiguresBand {
    #[track_caller]
    pub fn new(pending: Vec<RequestId>) -> Self {
        Self {
            key: Key::here(),
            runs_today: 0,
            running_now: 0,
            pending,
            hours_saved: 0.0,
            spend_usd: 0.0,
        }
    }

    pub fn runs_today(mut self, runs_today: u32) -> Self {
        self.runs_today = runs_today;
        self
    }

    pub fn running_now(mut self, running_now: usize) -> Self {
        self.running_now = running_now;
        self
    }

    pub fn hours_saved(mut self, hours_saved: f64) -> Self {
        self.hours_saved = hours_saved;
        self
    }

    pub fn spend_usd(mut self, spend_usd: f64) -> Self {
        self.spend_usd = spend_usd;
        self
    }
}

impl RenderOnce for FiguresBand {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            runs_today,
            running_now,
            pending,
            hours_saved,
            spend_usd,
            ..
        } = self;

        let pending_count = pending.len();
        let has_pending = pending_count > 0;
        let running_line = running_line_of(running_now);
        let oldest_line = oldest_line_of(&pending);
        let runs_value = f64::from(runs_today);
        let pending_value = pending_count as f64;
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .grid()
                    .grid_cols(2)
                    .gap_1()
                    .rounded(theme().radius_xl)
                    .p_1p5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .at_container_named("page", px(768.0), |look| look.grid_cols(4))
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .role(Role::Region)
            .aria_label("Figures")
            .child(
                Figure::new()
                    .label(FIGURE_LABELS.runs)
                    .detail(
                        WordRoll::new()
                            .text(running_line)
                            .labels(labels_of(&RUNNING_LABELS))
                            .into_any_element(),
                    )
                    .child(MotionNumber::new().value(runs_value).format(WHOLE)),
            )
            .child(
                Figure::new()
                    .label(FIGURE_LABELS.waiting)
                    .has_dot(has_pending)
                    .detail(
                        WordRoll::new()
                            .text(oldest_line)
                            .labels(labels_of(&OLDEST_LABELS))
                            .into_any_element(),
                    )
                    .child(MotionNumber::new().value(pending_value).format(WHOLE)),
            )
            .child(
                Figure::new()
                    .label(FIGURE_LABELS.hours)
                    .detail("Since Monday".into_any_element())
                    .child(
                        MotionNumber::new()
                            .value(hours_saved)
                            .format(ONE_DECIMAL)
                            .suffix(" h"),
                    ),
            )
            .child(
                Figure::new()
                    .label(FIGURE_LABELS.spend)
                    .detail(format!("of {BUDGET_LABEL} budget").into_any_element())
                    .child(MotionNumber::new().value(spend_usd).format(CENTS)),
            )
    }
}
