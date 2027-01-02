use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::model::{DayBar, Ledger};

fn bar_look() -> Look {
    Look::new().w_full().rounded_t(px(3.0)).transition(
        Moves::OPACITY | Moves::COLORS,
        150,
        Curve::Default,
    )
}

fn bar_look_of(bar: &DayBar, pointed: Option<u32>) -> Look {
    if bar.is_ahead {
        return Look::new().bg(theme().foreground.opacity(0.1));
    }
    match pointed {
        None => Look::new().bg(theme().primary),
        Some(day) if day == bar.day => Look::new().bg(theme().primary),
        Some(_) => Look::new().bg(theme().primary).opacity(0.3),
    }
}

fn bar_style_of(height: f64) -> Look {
    let shown = height.max(2.0);
    Look::new().h(relative(shown as f32 / 100.0))
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowRight" => 1,
        "ArrowLeft" => -1,
        _ => 0,
    }
}

pub struct DayChart {
    key: Key,
    ledger: Signal<Ledger>,
}

component!(DayChart);

#[allow(dead_code)]
impl DayChart {
    #[track_caller]
    pub fn new(ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            ledger,
        }
    }
}

impl RenderOnce for DayChart {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { ledger, .. } = self;

        let ledger = ledger;
        let bars = ledger.read().day_bars();
        let pointed = ledger.read().pointed_day;
        let reading = ledger.read().day_reading();
        let short = ledger.read().month().short;
        let days = ledger.read().month().days;
        let walk = {
            let ledger = ledger.clone();
            move |event: KeyDownEvent| {
                let step = step_of(&html::key_of(&event).to_string());
                if step == 0 {
                    return;
                }
                prevent_default();
                ledger.write().step_day(step);
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Spending by day"),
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
                            .child(reading),
                    ),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .flex()
                            .h(rems(9.0))
                            .items_stretch()
                            .rounded(theme().radius_md)
                            .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                    )
                    .role(Role::Group)
                    .tabindex(0)
                    .aria_label("Spending by day, arrow keys read each day")
                    .on_key_down(walk)
                    .on_pointer_leave({
                        let ledger = ledger.clone();
                        move |_| ledger.write().point_at(None)
                    })
                    .children(bars.into_iter().map(|bar| {
                        html::tag()
                            .key(bar.day.to_string())
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .justify_end()
                                    .px_px()
                                    .at_container(px(512.0), |look| look.px_0p5()),
                            )
                            .title(bar.label.clone())
                            .on_pointer_enter({
                                let bar = bar.clone();
                                let ledger = ledger.clone();
                                move |_| ledger.write().point_at(Some(bar.day))
                            })
                            .child(div().look(cn([
                                cn([bar_look(), bar_look_of(&bar, pointed)]),
                                bar_style_of(bar.height),
                            ])))
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .justify_between()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(div().child(format!("{short} 1")))
                    .child(div().child("Bar heights use a square root scale"))
                    .child(div().child(format!("{short} {days}"))),
            )
    }
}
