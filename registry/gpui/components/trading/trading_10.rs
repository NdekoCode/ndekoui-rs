use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{Trend, TrendText, compact_of, figure_of, trend_of};

use super::parts::live::{Board, Quote, use_live_board};
use super::parts::panel::{Panel, SIMULATED, SymbolCell};

fn row_look() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .right_0()
        .top_0()
        .grid()
        .h(rems(3.5))
        .grid_columns(&[Track::Rem(1.25), Track::Fr(1.0), Track::Rem(5.0)])
        .items_center()
        .gap_3()
        .px_4()
        .transition(Moves::MOVE | Moves::OPACITY, 300, Curve::InOutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .at_container(px(384.0), |look| {
            look.grid_columns(&[
                Track::Rem(1.25),
                Track::Fr(1.0),
                Track::Auto,
                Track::Rem(5.0),
            ])
        })
}

const ROW_HEIGHT: usize = 56;

const SHOWN: usize = 5;

fn bar_track_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .relative()
        .block()
        .h_1()
        .w_20()
        .overflow_hidden()
        .rounded_full()
}

fn bar_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ranking {
    Gainers,
    Losers,
    Active,
}

fn id_of(ranking: Ranking) -> &'static str {
    match ranking {
        Ranking::Gainers => "gainers",
        Ranking::Losers => "losers",
        Ranking::Active => "active",
    }
}

fn ranking_from(id: &str) -> Ranking {
    match id {
        "losers" => Ranking::Losers,
        "active" => Ranking::Active,
        _ => Ranking::Gainers,
    }
}

fn ranking_segments() -> Vec<Segment> {
    vec![
        Segment::new("gainers", "Gainers"),
        Segment::new("losers", "Losers"),
        Segment::new("active", "Most traded"),
    ]
}

fn score_of(quote: &Quote, ranking: Ranking) -> f64 {
    match ranking {
        Ranking::Gainers => quote.change(),
        Ranking::Losers => -quote.change(),
        Ranking::Active => quote.listing.volume,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Mover {
    quote: Quote,
    rank: usize,
    share: f64,
}

fn movers_of(board: &Board, ranking: Ranking) -> Vec<Mover> {
    let mut quotes = board.quotes.clone();
    quotes.sort_by(|left, right| {
        let left_score = score_of(left, ranking);
        let right_score = score_of(right, ranking);
        right_score.total_cmp(&left_score)
    });
    let best = quotes.first().map_or(1.0, |quote| score_of(quote, ranking));
    quotes
        .into_iter()
        .enumerate()
        .map(|(rank, quote)| {
            let share = score_of(&quote, ranking) / best.max(0.01);
            Mover {
                quote,
                rank,
                share: share.clamp(0.0, 1.0),
            }
        })
        .collect()
}

fn ranked_mover_of(board: &Board, ranking: Ranking, symbol: &str) -> Mover {
    let movers = movers_of(board, ranking);
    let found = movers
        .iter()
        .find(|mover| mover.quote.listing.symbol == symbol);
    found.copied().unwrap_or(Mover {
        quote: board.quote(symbol),
        rank: SHOWN,
        share: 0.0,
    })
}

fn row_style_of(rank: usize) -> Look {
    let top = rank.min(SHOWN) * ROW_HEIGHT;
    if rank >= SHOWN {
        return Look::new()
            .translate_y(px(top as f32))
            .opacity(0.0)
            .invisible();
    }
    Look::new()
        .translate_y(px(top as f32))
        .opacity(1.0)
        .visible()
}

fn bar_look_of(change: f64) -> Look {
    match trend_of(change) {
        Trend::Up => cn([bar_look(), Look::new().bg(theme().success)]),
        Trend::Down => cn([bar_look(), Look::new().bg(theme().destructive)]),
        Trend::Flat => cn([bar_look(), Look::new().bg(theme().foreground.opacity(0.3))]),
    }
}

fn list_label_of(ranking: Ranking) -> &'static str {
    match ranking {
        Ranking::Gainers => "Largest rises today",
        Ranking::Losers => "Largest falls today",
        Ranking::Active => "Most traded today",
    }
}

fn volume_words_of(quote: &Quote) -> String {
    let volume = compact_of(quote.listing.volume);
    format!("{volume} shares")
}

struct MoverRow {
    key: Key,
    mover: Mover,
}

component!(MoverRow);

impl MoverRow {
    #[track_caller]
    pub fn new(mover: Mover) -> Self {
        Self {
            key: Key::here(),
            mover,
        }
    }
}

impl RenderOnce for MoverRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { mover, .. } = self;

        let quote = mover.quote;
        let share = mover.share;
        div()
            .look(cn([row_look(), row_style_of(mover.rank)]))
            .data("aria-hidden", mover.rank >= SHOWN)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child((mover.rank + 1).to_string()),
            )
            .child(
                SymbolCell::new()
                    .symbol(quote.listing.symbol)
                    .name(quote.listing.name),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hidden()
                            .flex_col()
                            .items_end()
                            .gap_1p5()
                            .at_container(px(384.0), |look| look.flex()),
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
                            .child(volume_words_of(&quote)),
                    )
                    .child(
                        div()
                            .look(bar_track_look())
                            .data("aria-hidden", true)
                            .child(div().look(cn([
                                bar_look_of(quote.change()),
                                Look::new().scale_x(share as f32),
                            ]))),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .items_end()
                            .gap_0p5()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(figure_of(quote.price, 2))
                    .child(
                        TrendText::new()
                            .look(Look::new().text_xs().line_height(rems(1.0)))
                            .value(quote.change()),
                    ),
            )
    }
}

pub struct Trading10 {
    key: Key,
}

component!(Trading10);
ndekoui_gpui::default_new!(Trading10);

#[allow(dead_code)]
impl Trading10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_running = use_signal(window, cx, || true);
        let board = use_live_board(window, cx, is_running);
        let ranking = use_signal(window, cx, || Ranking::Gainers);
        let live = board();
        let list_height = SHOWN * ROW_HEIGHT;
        Panel::new()
            .look(Look::new().max_w(rems(28.0)))
            .title("Market movers")
            .note(SIMULATED)
            .child(
                div().look(Look::new().px_4().pb_2()).child(
                    Segments::new()
                        .look(Look::new().w_full())
                        .value(id_of(ranking()))
                        .segments(ranking_segments())
                        .label("Ranking")
                        .on_value_change({
                            let ranking = ranking.clone();
                            move |id: String| ranking.set(ranking_from(&id))
                        }),
                ),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().relative().mb_2().overflow_hidden(),
                        Look::new().h(px(list_height as f32)),
                    ]))
                    .role(Role::List)
                    .aria_label(list_label_of(ranking()))
                    .children(live.quotes.iter().map(|quote| {
                        MoverRow::new(ranked_mover_of(&live, ranking(), quote.listing.symbol))
                            .key(quote.listing.symbol)
                    })),
            )
    }
}
