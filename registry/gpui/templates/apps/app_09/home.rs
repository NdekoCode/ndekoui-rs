use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{EyeIcon, EyeOffIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::format::money_of;
use super::model::{PERIODS, Page, TokenRow, Wallet};
use super::parts::{TokenMark, card_look};

fn period_segments() -> Vec<Segment> {
    let periods = PERIODS.iter();
    let segments = periods.map(|period| Segment::new(period.0, period.0));
    segments.collect()
}

fn change_look_of(is_up: bool) -> Look {
    if is_up {
        return Look::new()
            .text_color(theme().success_foreground)
            .text_xs()
            .line_height(rems(1.0));
    }
    Look::new()
        .text_color(theme().destructive_ink)
        .text_xs()
        .line_height(rems(1.0))
}

fn eye_label_of(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "Show amounts";
    }
    "Hide amounts"
}

struct TokenButton {
    key: Key,
    row: TokenRow,
    on_pick: EventHandler<usize>,
}

component!(TokenButton);

impl TokenButton {
    #[track_caller]
    pub fn new(row: TokenRow) -> Self {
        Self {
            key: Key::here(),
            row,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(usize) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for TokenButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, on_pick, .. } = self;

        let index = row.index;
        let label = format!("Send {}", row.token.name);
        div().child(
            html::button()
                .look(
                    Look::new()
                        .flex()
                        .w_full()
                        .cursor_pointer()
                        .items_center()
                        .gap_3()
                        .rounded(theme().radius_lg)
                        .px_3()
                        .py_2p5()
                        .text_left()
                        .text_size(px(13.0))
                        .transition(Moves::COLORS, 150, Curve::Default)
                        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
                        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                )
                .title(label)
                .on_click(move |_| on_pick.call(index))
                .child(TokenMark::new(row.token))
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                        .child(
                            div()
                                .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                                .child(row.token.name),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(row.amount.clone()),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().text_right().tabular())
                        .child(
                            div()
                                .look(Look::new().font_weight(FontWeight::MEDIUM))
                                .child(row.worth.clone()),
                        )
                        .child(
                            div()
                                .look(change_look_of(row.is_up))
                                .child(row.change.clone()),
                        ),
                ),
        )
    }
}

pub struct HomePage {
    key: Key,
    wallet: Signal<Wallet>,
}

roots!(HomePage);

#[allow(dead_code)]
impl HomePage {
    #[track_caller]
    pub fn new(wallet: Signal<Wallet>) -> Self {
        Self {
            key: Key::here(),
            wallet,
        }
    }
}

impl RenderRoots for HomePage {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { wallet, .. } = self;

        let wallet = wallet;
        let total = money_of(wallet.read().total());
        let shown_total = wallet.read().masked(total);
        let change = wallet.read().period_text();
        let is_up = wallet.read().period_change() >= 0;
        let is_hidden = wallet.read().is_hidden;
        let curve = wallet.read().curve();
        let period = wallet.read().period_label();
        let rows = wallet.read().token_rows();
        Roots::new()
            .child(
                div()
                    .look(cn([card_look(), Look::new().overflow_hidden()]))
                    .role(Role::Region)
                    .aria_label("Balance")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_start()
                                    .justify_between()
                                    .gap_3()
                                    .px_4()
                                    .pt_4(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Total balance"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_3xl()
                                                    .line_height(rems(2.25))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .tabular(),
                                            )
                                            .child(shown_total),
                                    )
                                    .child(
                                        div()
                                            .look(cn([
                                                Look::new().tabular(),
                                                change_look_of(is_up),
                                            ]))
                                            .child(change),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .aria_label(eye_label_of(is_hidden))
                                    .on_click({
                                        let wallet = wallet.clone();
                                        move |_| wallet.write().toggle_hidden()
                                    })
                                    .map(|parent| {
                                        if is_hidden {
                                            return parent.child(EyeOffIcon::new());
                                        }
                                        parent.child(EyeIcon::new())
                                    }),
                            ),
                    )
                    .child(
                        paint::vector(100.0, 40.0)
                            .look(Look::new().mt_4().block().h_32().w_full())
                            .stretched()
                            .data("aria-hidden", true)
                            .shape(
                                paint::path(&curve.area)
                                    .look(Look::new().fill(theme().primary.opacity(0.1))),
                            )
                            .shape(
                                paint::path(&curve.line)
                                    .look(
                                        Look::new()
                                            .stroke(theme().primary)
                                            .fill_none()
                                            .stroke_width(px(1.5)),
                                    )
                                    .attribute("vector-effect", "non-scaling-stroke"),
                            ),
                    )
                    .child(
                        div().look(Look::new().flex().justify_center().p_3()).child(
                            Segments::new()
                                .label("Period")
                                .value(period)
                                .segments(period_segments())
                                .on_value_change({
                                    let wallet = wallet.clone();
                                    move |label: String| wallet.write().change_days(&label)
                                }),
                        ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(3).gap_2())
                    .child(
                        Button::new()
                            .on_click({
                                let wallet = wallet.clone();
                                move |_| wallet.write().go_to(Page::Send)
                            })
                            .child("Send"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Secondary)
                            .on_click({
                                let wallet = wallet.clone();
                                move |_| wallet.write().go_to(Page::Receive)
                            })
                            .child("Receive"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Secondary)
                            .on_click({
                                let wallet = wallet.clone();
                                move |_| wallet.write().go_to(Page::Swap)
                            })
                            .child("Swap"),
                    ),
            )
            .child(
                div()
                    .look(cn([card_look(), Look::new().p_1()]))
                    .role(Role::Region)
                    .aria_label("Tokens")
                    .child(div().look(Look::new()).role(Role::List).children(
                        rows.into_iter().map(|row| {
                            TokenButton::new(row.clone()).key(row.index).on_pick({
                                let wallet = wallet.clone();
                                move |index: usize| wallet.write().send_token(index)
                            })
                        }),
                    )),
            )
    }
}
