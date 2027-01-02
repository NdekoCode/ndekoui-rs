use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::prelude::*;

use crate::components::ui::sparkline::{TrendText, signed_money_of};

use super::holdings::{Line, total_of};
use super::panel::{Panel, SIMULATED};

fn row_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Rem(3.25), Track::Fr(1.0), Track::Rem(5.5)])
        .items_center()
        .gap_2()
        .text_size(px(13.0))
}

fn bar_look() -> Look {
    Look::new()
        .absolute()
        .top_0p5()
        .bottom_0p5()
        .rounded(theme().radius_sm)
        .transition(Moves::SIZE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn widest_of(lines: &[Line]) -> f64 {
    let mut widest = 1.0_f64;
    for line in lines {
        widest = widest.max(line.moved_today().abs());
    }
    widest
}

fn ranked(lines: &[Line]) -> Vec<Line> {
    let mut ranked = lines.to_vec();
    ranked.sort_by(|left, right| right.moved_today().total_cmp(&left.moved_today()));
    ranked
}

fn bar_style_of(moved: f64, widest: f64) -> Look {
    let width = moved.abs() / widest * 50.0;
    let mut left = 50.0;
    let mut color = "var(--success)";
    if moved < 0.0 {
        left -= width;
        color = "var(--destructive)";
    }
    Look::new()
        .left(relative(left as f32 / 100.0))
        .w(relative(width as f32 / 100.0))
        .bg(css_color(color))
}

pub struct DayImpact {
    key: Key,
    lines: Vec<Line>,
}

component!(DayImpact);

#[allow(dead_code)]
impl DayImpact {
    #[track_caller]
    pub fn new(lines: Vec<Line>) -> Self {
        Self {
            key: Key::here(),
            lines,
        }
    }
}

impl RenderOnce for DayImpact {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { lines, .. } = self;

        let widest = widest_of(&lines);
        let total = total_of(&lines, Line::moved_today);
        Panel::new()
            .look(Look::new().h_full())
            .title("What moved today")
            .note(SIMULATED)
            .actions(
                TrendText::new()
                    .value(total)
                    .text(signed_money_of(total))
                    .is_chip(true)
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2().px_4().pt_1().pb_4())
                    .role(Role::List)
                    .children(ranked(&lines).into_iter().map(|line| {
                        div()
                            .id(line.listing.symbol)
                            .look(row_look())
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(line.listing.symbol),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.03))
                                            .relative()
                                            .h_6()
                                            .rounded(theme().radius_sm),
                                    )
                                    .data("aria-hidden", true)
                                    .child(
                                        div().look(
                                            Look::new()
                                                .bg(theme().border)
                                                .absolute()
                                                .top_0()
                                                .bottom_0()
                                                .left_1_2()
                                                .w_px(),
                                        ),
                                    )
                                    .child(div().look(cn([
                                        bar_look(),
                                        bar_style_of(line.moved_today(), widest),
                                    ]))),
                            )
                            .child(
                                TrendText::new()
                                    .look(Look::new().justify_end())
                                    .value(line.moved_today())
                                    .text(signed_money_of(line.moved_today())),
                            )
                    })),
            )
    }
}
