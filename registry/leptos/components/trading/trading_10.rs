use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::parts::live::{Board, Quote, use_live_board};
use super::parts::panel::{Panel, SIMULATED, SymbolCell};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{Trend, TrendText, compact_of, figure_of, trend_of};

const ROW: &str = "absolute inset-x-0 top-0 grid h-14 grid-cols-[1.25rem_minmax(0,1fr)_5rem] items-center gap-3 px-4 transition-[transform,opacity] duration-300 ease-(--ease-in-out-strong) motion-reduce:transition-opacity @sm:grid-cols-[1.25rem_minmax(0,1fr)_auto_5rem]";

const ROW_HEIGHT: usize = 56;

const SHOWN: usize = 5;

const BAR_TRACK: &str = "bg-foreground/[0.06] relative block h-1 w-20 overflow-hidden rounded-full";

const BAR: &str = "absolute inset-0 origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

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

fn row_style_of(rank: usize) -> String {
    let top = rank.min(SHOWN) * ROW_HEIGHT;
    if rank >= SHOWN {
        return format!("transform:translateY({top}px);opacity:0;visibility:hidden");
    }
    format!("transform:translateY({top}px)")
}

fn bar_class_of(change: f64) -> String {
    match trend_of(change) {
        Trend::Up => cn(&[BAR, "bg-success"]),
        Trend::Down => cn(&[BAR, "bg-destructive"]),
        Trend::Flat => cn(&[BAR, "bg-foreground/30"]),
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

#[component]
fn MoverRow(symbol: &'static str, #[prop(into)] mover: Signal<Mover>) -> impl IntoView {
    let name = mover.with_untracked(|mover| mover.quote.listing.name);
    let volume = mover.with_untracked(|mover| volume_words_of(&mover.quote));
    let change = Signal::derive(move || mover.get().quote.change());
    let bar_style = move || {
        let share = mover.get().share;
        format!("transform:scaleX({share:.3})")
    };
    let is_hidden = move || {
        let is_out = mover.get().rank >= SHOWN;
        is_out.then_some("true")
    };
    view! {
        <li class=ROW style=move || row_style_of(mover.get().rank) aria-hidden=is_hidden>
            <span class="text-muted-foreground text-xs tabular-nums">
                {move || mover.get().rank + 1}
            </span>
            <SymbolCell symbol=symbol name=name />
            <span class="hidden flex-col items-end gap-1.5 @sm:flex">
                <span class="text-muted-foreground text-xs tabular-nums">{volume}</span>
                <span aria-hidden="true" class=BAR_TRACK>
                    <span class=move || bar_class_of(change.get()) style=bar_style></span>
                </span>
            </span>
            <span class="flex flex-col items-end gap-0.5 text-[13px] font-medium tabular-nums">
                {move || figure_of(mover.get().quote.price, 2)}
                <TrendText value=change class="text-xs" />
            </span>
        </li>
    }
}

#[component]
pub fn Trading10() -> impl IntoView {
    let is_running = RwSignal::new(true);
    let board = use_live_board(is_running);
    let ranking = RwSignal::new(Ranking::Gainers);
    let ranking_id = Signal::derive(move || id_of(ranking.get()).to_string());
    let list_height = SHOWN * ROW_HEIGHT;
    let symbols = board.with_untracked(|live| {
        live.quotes
            .iter()
            .map(|quote| quote.listing.symbol)
            .collect::<Vec<_>>()
    });
    let rows = symbols
        .into_iter()
        .map(move |symbol| {
            let mover = Memo::new(move |_| {
                let ranking = ranking.get();
                board.with(|live| ranked_mover_of(live, ranking, symbol))
            });
            view! { <MoverRow symbol=symbol mover=mover /> }
        })
        .collect_view();
    view! {
        <Panel title="Market movers" note=SIMULATED class="max-w-md">
            <div class="px-4 pb-2">
                <Segments
                    value=ranking_id
                    segments=ranking_segments()
                    label="Ranking"
                    class="w-full"
                    on_value_change=move |id: String| ranking.set(ranking_from(&id))
                />
            </div>
            <ol
                aria-label=move || list_label_of(ranking.get())
                class="relative mb-2 overflow-hidden"
                style=format!("height:{list_height}px")
            >
                {rows}
            </ol>
        </Panel>
    }
}
