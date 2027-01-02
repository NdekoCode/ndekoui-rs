pub mod activity;
pub mod choice_menu;
pub mod data;
pub mod dom;
pub mod format;
pub mod geometry;
pub mod home;
pub mod model;
pub mod navigation;
pub mod parts;
pub mod receive;
pub mod send;
pub mod settings;
pub mod swap;

use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::live_region::LiveRegion;

use self::activity::{ActivityPage, RecentAside};
use self::dom::keep_focus;
use self::home::HomePage;
use self::model::{Page, Wallet};
use self::navigation::{BottomBar, Rail};
use self::receive::ReceivePage;
use self::send::SendPage;
use self::settings::SettingsPage;
use self::swap::SwapPage;

const SETTLE_MS: u64 = 3_200;

pub struct App09 {
    key: Key,
}

component!(App09);
ndekoui_gpui::default_new!(App09);

#[allow(dead_code)]
impl App09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let wallet = use_signal(window, cx, Wallet::new);
        let page = wallet.read().page;
        let message = wallet.read().spoken.clone();
        let pending = use_memo(window, cx, {
            let wallet = wallet.clone();
            move || wallet.read().pending_count()
        });

        use_cleanup_effect(window, cx, {
            let wallet = wallet.clone();
            move || {
                if pending() == 0 {
                    return;
                }
                let timer = start_timeout(
                    {
                        let wallet = wallet.clone();
                        move || wallet.write().settle()
                    },
                    SETTLE_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });

        html::tag()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .h(vh(100.0))
                    .min_h(rems(40.0))
                    .w_full()
                    .overflow_hidden(),
            )
            .tabindex(-1)
            .on_click(move |_| keep_focus(Vec::new()))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_full()
                            .flex_col()
                            .at_container(px(768.0), |look| look.flex_row()),
                    )
                    .child(Rail::new(wallet))
                    .child(
                        html::tag()
                            .look(Look::new().min_h_0().min_w_0().flex_1().overflow_y_scroll())
                            .role(Role::Main)
                            .tabindex(-1)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mx_auto()
                                            .flex()
                                            .w_full()
                                            .max_w(rems(36.0))
                                            .flex_col()
                                            .gap_4()
                                            .px_4()
                                            .py_6(),
                                    )
                                    .child(match page {
                                        Page::Home => HomePage::new(wallet).into_any_element(),
                                        Page::Send => SendPage::new(wallet).into_any_element(),
                                        Page::Swap => SwapPage::new(wallet).into_any_element(),
                                        Page::Receive => {
                                            ReceivePage::new(wallet).into_any_element()
                                        }
                                        Page::Activity => {
                                            ActivityPage::new(wallet).into_any_element()
                                        }
                                        Page::Settings => {
                                            SettingsPage::new(wallet).into_any_element()
                                        }
                                    })
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_center()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Fictional tokens and illustrative prices."),
                                    ),
                            ),
                    )
                    .child(RecentAside::new(wallet))
                    .child(BottomBar::new(wallet))
                    .child(LiveRegion::new().message(message)),
            )
    }
}
