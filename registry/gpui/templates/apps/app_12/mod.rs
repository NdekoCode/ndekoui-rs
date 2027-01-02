pub mod budget;
pub mod choice_menu;
pub mod data;
pub mod day_chart;
pub mod dom;
pub mod format;
pub mod glyphs;
pub mod goals;
pub mod model;
pub mod overview;
pub mod parts;
pub mod subscriptions;
pub mod top_bar;
pub mod transaction_form;
pub mod transactions;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::live_region::LiveRegion;

use self::budget::BudgetPage;
use self::dom::keep_focus;
use self::goals::GoalsPage;
use self::model::{Ledger, Page};
use self::overview::OverviewPage;
use self::subscriptions::SubscriptionsPage;
use self::top_bar::TopBar;
use self::transaction_form::TransactionForm;
use self::transactions::TransactionsPage;

fn landings_of(before: Option<&str>, now: Option<&str>) -> Vec<String> {
    let mut landings = Vec::new();
    if now.is_some() {
        landings.push("main form input".to_string());
    }
    if let Some(id) = before {
        landings.push(format!("[data-goal='{id}']"));
    }
    landings
}

pub struct App12 {
    key: Key,
}

component!(App12);
ndekoui_gpui::default_new!(App12);

#[allow(dead_code)]
impl App12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ledger = use_signal(window, cx, Ledger::new);
        let page = ledger.read().page;
        let message = ledger.read().spoken.clone();
        let last = use_signal(window, cx, || ledger.peek().open_goal);
        let keep = {
            let ledger = ledger.clone();
            move || {
                let now = ledger.peek().open_goal;
                let before = std::mem::replace(&mut *last.write(), now);
                keep_focus(landings_of(before, now));
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(vh(100.0))
                    .w_full(),
            )
            .child(TopBar::new(ledger))
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_5()
                            .px_4()
                            .pt_6()
                            .pb_12(),
                    )
                    .role(Role::Main)
                    .tabindex(-1)
                    .on_click(move |_| keep())
                    .child(match page {
                        Page::Overview => OverviewPage::new(ledger).into_any_element(),
                        Page::Transactions => TransactionsPage::new(ledger).into_any_element(),
                        Page::Budget => BudgetPage::new(ledger).into_any_element(),
                        Page::Subscriptions => SubscriptionsPage::new(ledger).into_any_element(),
                        Page::Goals => GoalsPage::new(ledger).into_any_element(),
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Illustrative accounts and amounts."),
                    ),
            )
            .child(TransactionForm::new(ledger))
            .child(LiveRegion::new().message(message))
    }
}
