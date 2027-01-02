use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CoinsIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::token_mark::TokenMark;

use super::activity::MoveSummary;
use super::data::{found_tokens, recent_days};
use super::panel::{EmptyNote, surface_look};
use super::wallet::{
    Token, change_ink_of, network_of, percent_of, token_amount_of, usd_of, value_of,
};

fn list_look() -> Look {
    Look::new().flex().flex_col().gap_4().p_5()
}

const HIDDEN: &str = "••••";

fn shown_or_hidden(is_hidden: bool, text: String) -> String {
    if is_hidden {
        return HIDDEN.to_string();
    }
    text
}

struct TokenRow {
    key: Key,
    token: &'static Token,
    is_hidden: bool,
}

component!(TokenRow);

impl TokenRow {
    #[track_caller]
    pub fn new(token: &'static Token) -> Self {
        Self {
            key: Key::here(),
            token,
            is_hidden: false,
        }
    }

    pub fn is_hidden(mut self, is_hidden: bool) -> Self {
        self.is_hidden = is_hidden;
        self
    }
}

impl RenderOnce for TokenRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            token, is_hidden, ..
        } = self;

        let network = network_of(token.network);
        let worth = shown_or_hidden(is_hidden, usd_of(value_of(token)));
        let amount = shown_or_hidden(is_hidden, token_amount_of(token.balance, token.symbol));
        div()
            .look(Look::new().flex().items_center().gap_3())
            .child(TokenMark::new().seed(token.symbol).badge(network.id))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(token.name),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().text_xs().line_height(rems(1.0)).tabular())
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(usd_of(token.price)),
                            )
                            .child(
                                div()
                                    .look(cn([Look::new().ml_1p5(), change_ink_of(token.change)]))
                                    .child(percent_of(token.change)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_end().tabular())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(worth),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(amount),
                    ),
            )
    }
}

pub struct TokenList {
    key: Key,
    is_hidden: bool,
}

component!(TokenList);
ndekoui_gpui::default_new!(TokenList);

#[allow(dead_code)]
impl TokenList {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_hidden: false,
        }
    }

    pub fn is_hidden(mut self, is_hidden: bool) -> Self {
        self.is_hidden = is_hidden;
        self
    }
}

impl RenderOnce for TokenList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_hidden, .. } = self;

        let search = use_signal(window, cx, String::new);
        let found = found_tokens(&search());
        let has_none = found.is_empty();
        div()
            .look(cn([surface_look(), list_look()]))
            .role(Role::Region)
            .aria_label("Tokens")
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Tokens"),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().w_40())
                            .r#type("search")
                            .aria_label("Search a token")
                            .placeholder("Search a token")
                            .value(search())
                            .on_value_change({
                                let search = search.clone();
                                move |next: String| search.set(next)
                            }),
                    ),
            )
            .map(|parent| {
                if has_none {
                    return parent.child(
                        EmptyNote::new()
                            .icon(CoinsIcon::new().into_any_element())
                            .title("No token matches")
                            .hint("Try its name or its symbol.")
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| search.set(String::new()))
                                    .child("Show every token"),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_4())
                        .role(Role::List)
                        .children(found.into_iter().map(|token| {
                            TokenRow::new(token).key(token.symbol).is_hidden(is_hidden)
                        })),
                )
            })
    }
}

pub struct RecentActivity {
    key: Key,
    is_hidden: bool,
}

component!(RecentActivity);
ndekoui_gpui::default_new!(RecentActivity);

#[allow(dead_code)]
impl RecentActivity {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_hidden: false,
        }
    }

    pub fn is_hidden(mut self, is_hidden: bool) -> Self {
        self.is_hidden = is_hidden;
        self
    }
}

impl RenderOnce for RecentActivity {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_hidden, .. } = self;

        div()
            .look(cn([surface_look(), list_look()]))
            .role(Role::Region)
            .aria_label("Recent activity")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Recent activity"),
            )
            .children(recent_days().into_iter().map(|day| {
                div()
                    .id(day.name)
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(day.name),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .role(Role::List)
                            .children(day.moves.into_iter().map(|activity| {
                                div()
                                    .id(activity.id.to_string())
                                    .look(Look::new().flex().min_w_0().items_center().gap_3())
                                    .children(
                                        MoveSummary::new(activity)
                                            .is_hidden(is_hidden)
                                            .roots(window, cx),
                                    )
                            })),
                    )
            }))
    }
}
