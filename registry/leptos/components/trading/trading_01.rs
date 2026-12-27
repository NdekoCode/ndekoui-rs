use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{EyeIcon, PauseIcon, PlayIcon, XIcon};

use super::parts::live::{flash_class_of, use_live_board};
use super::parts::market::{LISTINGS, Listing, day_values_of};
use super::parts::panel::{Panel, SIMULATED, SymbolCell};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{Sparkline, TrendText, figure_of};

const SPARK_POINTS: usize = 32;

const ROW: &str = "group/row hover:bg-foreground/[0.03] relative grid h-14 grid-cols-[minmax(0,1fr)_5.5rem_1.75rem] @xs:grid-cols-[minmax(0,1fr)_4.5rem_5.5rem_1.75rem] items-center gap-3 rounded-md px-2 transition-colors duration-150";

const REMOVE: &str = "text-muted-foreground opacity-100 transition-opacity duration-150 sm:opacity-0 sm:group-focus-within/row:opacity-100 sm:group-hover/row:opacity-100";

const EMPTY: &str = "flex h-56 flex-col items-center justify-center gap-3 px-6 text-center transition-opacity duration-200 starting:opacity-0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    All,
    Rising,
    Falling,
}

fn shown_id_of(shown: Shown) -> &'static str {
    match shown {
        Shown::All => "all",
        Shown::Rising => "rising",
        Shown::Falling => "falling",
    }
}

fn shown_from(id: &str) -> Shown {
    match id {
        "rising" => Shown::Rising,
        "falling" => Shown::Falling,
        _ => Shown::All,
    }
}

fn filters() -> Vec<Segment> {
    vec![
        Segment::new("all", "All"),
        Segment::new("rising", "Rising"),
        Segment::new("falling", "Falling"),
    ]
}

fn is_shown(shown: Shown, change: f64) -> bool {
    match shown {
        Shown::All => true,
        Shown::Rising => change > 0.0,
        Shown::Falling => change < 0.0,
    }
}

fn first_symbols() -> Vec<&'static str> {
    LISTINGS
        .iter()
        .take(6)
        .map(|listing| listing.symbol)
        .collect()
}

fn empty_words_of(has_symbols: bool) -> &'static str {
    if has_symbols {
        return "No symbol moves that way right now";
    }
    "Your watchlist is empty"
}

fn pause_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Pause live prices";
    }
    "Resume live prices"
}

#[component]
fn WatchRow(
    listing: &'static Listing,
    #[prop(into)] price: Signal<f64>,
    #[prop(into)] change: Signal<f64>,
    #[prop(into)] flash: Signal<&'static str>,
    on_remove: Callback<&'static str>,
) -> impl IntoView {
    let symbol = listing.symbol;
    let remove = move |_: ev::MouseEvent| on_remove.run(symbol);
    let price_class = move || cn(&["px-1 font-medium", flash.get()]);
    view! {
        <li class=ROW>
            <SymbolCell symbol=symbol name=listing.name />
            <Sparkline
                values=day_values_of(listing, SPARK_POINTS)
                label=format!("{symbol} today")
                is_area=true
                class="hidden @xs:block"
            />
            <span class="flex flex-col items-end gap-0.5 text-[13px] tabular-nums">
                <span class=price_class>{move || figure_of(price.get(), 2)}</span>
                <TrendText value=change class="px-1 text-xs" />
            </span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class=REMOVE
                on_click=remove
                attr:aria-label=format!("Remove {symbol} from the watchlist")
            >
                <XIcon class="size-3.5" />
            </Button>
        </li>
    }
}

#[component]
pub fn Trading01() -> impl IntoView {
    let is_running = RwSignal::new(true);
    let board = use_live_board(is_running);
    let symbols = RwSignal::new(first_symbols());
    let shown = RwSignal::new(Shown::All);
    let spoken = RwSignal::new(String::new());
    let rows = Memo::new(move |_| {
        let shown = shown.get();
        let symbols = symbols.get();
        board.with(|live| {
            symbols
                .into_iter()
                .filter(|symbol| is_shown(shown, live.quote(symbol).change()))
                .collect::<Vec<_>>()
        })
    });
    let has_rows = move || rows.with(|rows| !rows.is_empty());
    let has_symbols = move || symbols.with(|symbols| !symbols.is_empty());
    let remove = Callback::new(move |symbol: &'static str| {
        symbols.update(|symbols| symbols.retain(|kept| *kept != symbol));
        spoken.set(format!("{symbol} removed from the watchlist"));
    });
    let restore = move |_: ev::MouseEvent| {
        symbols.set(first_symbols());
        shown.set(Shown::All);
        spoken.set("Watchlist restored".to_string());
    };
    let toggle =
        move |_: ev::MouseEvent| is_running.update(|is_running| *is_running = !*is_running);
    let shown_id = Signal::derive(move || shown_id_of(shown.get()).to_string());
    let pause_label = move || pause_label_of(is_running.get());
    let empty = move || {
        view! {
            <div class=EMPTY>
                <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                    <EyeIcon class="size-4" />
                </span>
                <p class="text-[13px] font-medium">{move || empty_words_of(has_symbols())}</p>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=restore>
                    "Show the starting list"
                </Button>
            </div>
        }
    };

    view! {
        <Panel
            title="Watchlist"
            note=SIMULATED
            class="max-w-md"
            actions=move || {
                view! {
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        on_click=toggle
                        attr:aria-label=pause_label
                    >
                        <Show when=move || is_running.get() fallback=|| view! { <PlayIcon /> }>
                            <PauseIcon />
                        </Show>
                    </Button>
                }
            }
        >
            <div class="px-4 pb-2">
                <Segments
                    value=shown_id
                    segments=filters()
                    label="Symbols shown"
                    class="w-full"
                    on_value_change=move |id: String| shown.set(shown_from(&id))
                />
            </div>
            <Show when=has_rows fallback=empty>
                <ul class="@container flex flex-col px-2 pb-2">
                    <For each=move || rows.get() key=|symbol| *symbol let:symbol>
                        <WatchRow
                            listing=board.with_untracked(|live| live.quote(symbol).listing)
                            price=Signal::derive(move || board.with(|live| live.price(symbol)))
                            change=Signal::derive(move || {
                                board.with(|live| live.quote(symbol).change())
                            })
                            flash=Signal::derive(move || {
                                flash_class_of(board.with(|live| live.fresh_trend(symbol)))
                            })
                            on_remove=remove
                        />
                    </For>
                </ul>
            </Show>
            <LiveRegion message=spoken />
        </Panel>
    }
}
