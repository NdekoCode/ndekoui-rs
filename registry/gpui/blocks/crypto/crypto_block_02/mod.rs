pub mod data;
pub mod panel;
pub mod swap_card;
pub mod swap_quote;
pub mod token_field;
pub mod wallet;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::address_text::AddressText;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

use self::data::{POOLS, QUESTIONS, depth_words_of};
use self::panel::surface_look;
use self::swap_card::SwapCard;
use self::wallet::{WALLET_ADDRESS, WALLET_NAME, usd_of};

fn page_look() -> Look {
    Look::new()
        .bg(theme().background)
        .text_color(theme().foreground)
        .min_h(vh(100.0))
        .w_full()
}

fn content_look() -> Look {
    Look::new()
        .mx_auto()
        .flex()
        .w_full()
        .max_w(rems(64.0))
        .flex_col()
        .gap_8()
        .px_4()
        .py_6()
        .md(|look| look.px_6().py_12())
}

fn figure_look() -> Look {
    Look::new().px_3().py_2p5().text_right().tabular()
}

struct PoolTable {
    key: Key,
}

component!(PoolTable);

impl PoolTable {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PoolTable {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(cn([surface_look(), Look::new().overflow_hidden()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .px_5()
                            .pt_4()
                            .pb_2()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Pools this page uses"),
            )
            .child(
                div()
                    .look(Look::new().overflow_x_scroll().px_2().pb_2())
                    .child(
                        html::table()
                            .look(Look::new().w_full().text_size(px(13.0)))
                            .child(
                                html::table_part().child(
                                    html::table_row()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(
                                            html::table_cell()
                                                .look(
                                                    Look::new()
                                                        .px_3()
                                                        .py_2()
                                                        .text_left()
                                                        .font_weight(FontWeight::NORMAL),
                                                )
                                                .child("Pair"),
                                        )
                                        .child(
                                            html::table_cell()
                                                .look(
                                                    Look::new()
                                                        .px_3()
                                                        .py_2()
                                                        .text_right()
                                                        .font_weight(FontWeight::NORMAL),
                                                )
                                                .child("Depth"),
                                        )
                                        .child(
                                            html::table_cell()
                                                .look(
                                                    Look::new()
                                                        .px_3()
                                                        .py_2()
                                                        .text_right()
                                                        .font_weight(FontWeight::NORMAL)
                                                        .max_sm(|look| look.hidden()),
                                                )
                                                .child("Traded today"),
                                        ),
                                ),
                            )
                            .child(html::table_part().children(POOLS.iter().map(|pool| {
                                html::table_row()
                                    .key(pool.first)
                                    .look(Look::new().border_color(theme().border).border_t_1())
                                    .child(
                                        html::table_cell().look(Look::new().px_3().py_2p5()).child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .items_center()
                                                        .gap_2()
                                                        .whitespace_nowrap(),
                                                )
                                                .child(
                                                    TokenMark::new()
                                                        .seed(pool.first)
                                                        .size(TokenMarkSize::Sm),
                                                )
                                                .child(format!(
                                                    "{} and {}",
                                                    pool.first, pool.second
                                                )),
                                        ),
                                    )
                                    .child(
                                        html::table_cell()
                                            .look(figure_look())
                                            .child(usd_of(pool.depth_usd))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .block()
                                                            .w_full()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(depth_words_of(pool)),
                                            ),
                                    )
                                    .child(
                                        html::table_cell()
                                            .look(cn([
                                                figure_look(),
                                                Look::new().max_sm(|look| look.hidden()),
                                            ]))
                                            .child(usd_of(pool.traded_usd)),
                                    )
                            }))),
                    ),
            )
    }
}

pub struct CryptoBlock02 {
    key: Key,
}

component!(CryptoBlock02);
ndekoui_gpui::default_new!(CryptoBlock02);

#[allow(dead_code)]
impl CryptoBlock02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CryptoBlock02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(page_look())
            .child(
                div()
                    .look(content_look())
                    .role(Role::Main)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_xl()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance(),
                                            )
                                            .child("Swap tokens"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(
                                                "The route, the fee and the least you receive are shown before you confirm.",
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.04))
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .rounded(theme().radius_md)
                                            .px_2p5()
                                            .py_1p5(),
                                    )
                                    .child(
                                        TokenMark::new().seed(WALLET_NAME).size(TokenMarkSize::Xs),
                                    )
                                    .child(
                                        AddressText::new().value(WALLET_ADDRESS).is_copyable(false),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .items_start()
                                    .gap_6()
                                    .lg(|look| {
                                        look.grid_columns(&[Track::UpTo(28.0), Track::Fr(1.0)])
                                    }),
                            )
                            .child(SwapCard::new())
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_6())
                                    .child(PoolTable::new())
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_5().px_1())
                                            .children(
                                                QUESTIONS
                                                    .iter()
                                                    .map(|question| {
                                                        div()
                                                            .id(question.title)
                                                            .look(Look::new().flex().flex_col().gap_1())
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_size(px(13.0))
                                                                            .font_weight(FontWeight::MEDIUM),
                                                                    )
                                                                    .child(question.title),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .max_w(rems(35.0))
                                                                            .text_size(px(13.0)),
                                                                    )
                                                                    .child(question.answer),
                                                            )
                                                    }),
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
