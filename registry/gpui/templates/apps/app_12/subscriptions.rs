use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::prelude::*;

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::switch::Switch;

use super::format::money_of;
use super::model::Ledger;
use super::parts::{PageTitle, card_look};

fn row_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .items_center()
        .gap_3()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn row_look_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().text_color(theme().foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn mark_look_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().size_8().rounded(theme().radius_lg).transition(
            Moves::OPACITY,
            200,
            Curve::Default,
        );
    }
    Look::new()
        .size_8()
        .rounded(theme().radius_lg)
        .opacity(0.5)
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn schedule_of(is_active: bool, day: u32) -> String {
    if is_active {
        return format!("Day {day} of the month");
    }
    "Paused".to_string()
}

pub struct SubscriptionsPage {
    key: Key,
    ledger: Signal<Ledger>,
}

roots!(SubscriptionsPage);

#[allow(dead_code)]
impl SubscriptionsPage {
    #[track_caller]
    pub fn new(ledger: Signal<Ledger>) -> Self {
        Self {
            key: Key::here(),
            ledger,
        }
    }
}

impl RenderRoots for SubscriptionsPage {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { ledger, .. } = self;

        let ledger = ledger;
        let items = ledger.read().subscriptions.clone();
        let total = ledger.read().subscription_total();
        let monthly = money_of(total);
        let yearly = money_of(total * 12);
        let paused = money_of(ledger.read().paused_total());
        Roots::new()
            .child(
                PageTitle::new()
                    .title(format!("{monthly} a month"))
                    .line(format!("{yearly} over a year, {paused} a month paused")),
            )
            .child(
                div()
                    .look(cn([card_look(), Look::new().px_4().py_1()]))
                    .role(Role::Region)
                    .aria_label("Subscriptions")
                    .child(div().look(Look::new()).role(Role::List).children(
                        items.into_iter().map(|item| {
                            div()
                                .id(item.id)
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_center()
                                        .gap_4()
                                        .py_3()
                                        .text_size(px(13.0)),
                                )
                                .child(
                                    div()
                                        .look(cn([row_look(), row_look_of(item.is_active)]))
                                        .child(
                                            CompanyMark::new()
                                                .look(mark_look_of(item.is_active))
                                                .seed(item.name),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .min_w_0()
                                                        .flex_1()
                                                        .flex_col(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .truncate()
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child(item.name),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .truncate()
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(item.note),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .flex_col()
                                                        .text_right()
                                                        .tabular(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child(money_of(item.amount)),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(schedule_of(
                                                            item.is_active,
                                                            item.day,
                                                        )),
                                                ),
                                        ),
                                )
                                .child(
                                    Switch::new()
                                        .checked(item.is_active)
                                        .on_checked_change({
                                            let item = item.clone();
                                            let ledger = ledger.clone();
                                            move |_: bool| {
                                                ledger.write().toggle_subscription(item.id)
                                            }
                                        })
                                        .aria_label(format!("Keep {}", item.name)),
                                )
                        }),
                    )),
            )
    }
}
