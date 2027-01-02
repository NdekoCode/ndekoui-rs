use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{DatabaseIcon, Icon, UsersIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::magic_card::MagicCard;

struct Usage {
    title: &'static str,
    used: &'static str,
    limit: &'static str,
    share: f64,
    icon: Icon,
}

const USAGE: [Usage; 2] = [
    Usage {
        title: "Storage",
        used: "38.2 GB",
        limit: "of 100 GB",
        share: 0.38,
        icon: DatabaseIcon,
    },
    Usage {
        title: "Seats",
        used: "14",
        limit: "of 20 seats",
        share: 0.7,
        icon: UsersIcon,
    },
];

fn usage_card_of(item: Usage) -> AnyElement {
    let share = item.share * 100.0;
    let percent = share.round();
    let bar_label = format!("{} used", item.title);
    let bar_style = Look::new().w(relative(percent as f32 / 100.0));
    let icon = (item.icon)
        .draw()
        .look(Look::new().text_color(theme().muted_foreground).size_4())
        .into_any_element();

    MagicCard::new()
        .look(Look::new().p_4())
        .child(
            div()
                .look(Look::new().flex().items_center().gap_2())
                .child(icon)
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(item.title),
                ),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .mt_3()
                        .text_2xl()
                        .line_height(rems(2.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular(),
                )
                .child(item.used),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(item.limit),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.06))
                        .mt_4()
                        .h_1p5()
                        .overflow_hidden()
                        .rounded_full(),
                )
                .role(Role::ProgressIndicator)
                .aria_label(bar_label)
                .aria_numeric_value(html::number(&percent.to_string()))
                .aria_min_numeric_value(0f64)
                .aria_max_numeric_value(100f64)
                .child(div().look(cn([
                    Look::new().bg(theme().primary).h_full().rounded_full(),
                    bar_style,
                ]))),
        )
        .into_any_element()
}

pub struct MagicCardUsage {
    key: Key,
}

component!(MagicCardUsage);
ndekoui_gpui::default_new!(MagicCardUsage);

#[allow(dead_code)]
impl MagicCardUsage {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MagicCardUsage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .grid()
                    .w_full()
                    .max_w(rems(36.0))
                    .gap_4()
                    .p_6()
                    .sm(|look| look.grid_cols(2)),
            )
            .children(USAGE.into_iter().map(|item| usage_card_of(item)))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .sm(|look| look.col_span(2)),
                    )
                    .child("Illustrative figures"),
            )
    }
}
