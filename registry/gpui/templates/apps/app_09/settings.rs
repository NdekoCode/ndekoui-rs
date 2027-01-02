use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::segments::Segments;
use crate::components::ui::switch::Switch;

use super::format::money_of;
use super::model::Wallet;
use super::parts::PageCard;
use super::send::speed_segments;

struct SettingRow {
    key: Key,
    title: &'static str,
    line: &'static str,
    is_on: bool,
    on_change: EventHandler<bool>,
}

component!(SettingRow);

impl SettingRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            line: "",
            is_on: false,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }

    pub fn is_on(mut self, is_on: bool) -> Self {
        self.is_on = is_on;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(bool) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for SettingRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            line,
            is_on,
            on_change,
            ..
        } = self;

        div()
            .look(Look::new().flex().items_center().justify_between().gap_4())
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(line),
                    ),
            )
            .child(
                Switch::new()
                    .checked(is_on)
                    .on_checked_change(move |next: bool| on_change.call(next))
                    .aria_label(title),
            )
    }
}

pub struct SettingsPage {
    key: Key,
    wallet: Signal<Wallet>,
}

component!(SettingsPage);

#[allow(dead_code)]
impl SettingsPage {
    #[track_caller]
    pub fn new(wallet: Signal<Wallet>) -> Self {
        Self {
            key: Key::here(),
            wallet,
        }
    }
}

impl RenderOnce for SettingsPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { wallet, .. } = self;

        let wallet = wallet;
        let is_hidden = wallet.read().is_hidden;
        let asks_first = wallet.read().asks_first;
        let speed = wallet.read().speed;
        PageCard::new()
            .title("Settings")
            .line("These apply to every token of this wallet.")
            .child(
                SettingRow::new()
                    .title("Hide amounts")
                    .line("Covers balances on every page until you show them again.")
                    .is_on(is_hidden)
                    .on_change({
                        let wallet = wallet.clone();
                        move |next: bool| wallet.write().is_hidden = next
                    }),
            )
            .child(
                SettingRow::new()
                    .title("Review before sending")
                    .line("Shows the address and the fee once more.")
                    .is_on(asks_first)
                    .on_change({
                        let wallet = wallet.clone();
                        move |next: bool| wallet.write().asks_first = next
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Usual speed"),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child("Fee ")
                                    .child(money_of(speed.fee()))
                                    .child(format!(", arrives in {}", speed.wait())),
                            ),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().w_full())
                            .label("Usual speed")
                            .value(speed.id())
                            .segments(speed_segments())
                            .on_value_change(move |id: String| wallet.write().change_speed(&id))
                            .item_look(Look::new().flex_1()),
                    ),
            )
    }
}
