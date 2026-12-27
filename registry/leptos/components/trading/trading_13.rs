use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, PlusIcon};

use super::parts::market::{LISTINGS, Listing, day_values_of, listing_of};
use super::parts::panel::{SIMULATED, SymbolCell};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::sparkline::{Sparkline, TrendText, figure_of};

const CARD: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-md overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const COMMAND: &str = "h-auto rounded-none bg-transparent";

const ITEM: &str = "h-11 gap-3";

const PREVIEW: &str = "bg-foreground/[0.025] flex items-center gap-3 px-4 py-3";

const SECTORS: [&str; 6] = [
    "Technology",
    "Industrials",
    "Consumer",
    "Energy",
    "Health",
    "Materials",
];

const KEPT_RECENT: usize = 3;

fn search_value_of(prefix: &str, listing: &Listing) -> String {
    let symbol = listing.symbol;
    let name = listing.name;
    let sector = listing.sector;
    format!("{prefix} {symbol} {name} {sector}")
}

fn listings_in(sector: &str) -> Vec<&'static Listing> {
    LISTINGS
        .iter()
        .filter(|listing| listing.sector == sector)
        .collect()
}

fn with_recent(recent: &[&'static str], symbol: &'static str) -> Vec<&'static str> {
    let mut next = vec![symbol];
    for known in recent {
        if *known != symbol {
            next.push(*known);
        }
    }
    next.truncate(KEPT_RECENT);
    next
}

fn toggled(watched: &[&'static str], symbol: &'static str) -> Vec<&'static str> {
    let mut next = watched.to_vec();
    if next.contains(&symbol) {
        next.retain(|known| *known != symbol);
    } else {
        next.push(symbol);
    }
    next
}

fn watch_words_of(is_watched: bool) -> &'static str {
    if is_watched {
        return "Watching";
    }
    "Watch"
}

#[component]
fn ListingItem(
    prefix: &'static str,
    symbol: &'static str,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let listing = listing_of(symbol);
    view! {
        <CommandItem
            value=search_value_of(prefix, listing)
            class=ITEM
            on_select=move |_: String| on_pick.run(symbol)
        >
            <SymbolCell symbol=symbol name=listing.name />
            <span class="ms-auto flex items-center gap-3 tabular-nums">
                {figure_of(listing.price, 2)}
                <TrendText value=listing.change() class="w-16 justify-end text-xs" />
            </span>
        </CommandItem>
    }
}

#[component]
pub fn Trading13() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let recent = RwSignal::new(vec!["KAIO", "TDWL"]);
    let watched = RwSignal::new(vec!["HLDN"]);
    let picked = RwSignal::new("KAIO");
    let is_watched = Memo::new(move |_| {
        let symbol = picked.get();
        watched.with(|watched| watched.contains(&symbol))
    });
    let pick = Callback::new(move |symbol: &'static str| {
        let next = recent.with_untracked(|recent| with_recent(recent, symbol));
        recent.set(next);
        picked.set(symbol);
    });
    let toggle_watch = move |_: ev::MouseEvent| {
        let symbol = picked.get_untracked();
        let next = watched.with_untracked(|watched| toggled(watched, symbol));
        watched.set(next);
    };
    let clear = move |_: ev::MouseEvent| query.set(String::new());
    let has_no_query = move || query.with(String::is_empty);
    let sector_group = move |sector: &'static str| {
        let items = move || {
            listings_in(sector)
                .into_iter()
                .map(|listing| {
                    view! { <ListingItem prefix="All" symbol=listing.symbol on_pick=pick /> }
                })
                .collect_view()
        };
        view! { <CommandGroup heading=sector>{items()}</CommandGroup> }
    };
    let values = Signal::derive(move || day_values_of(listing_of(picked.get()), 32));
    let chart_label = Signal::derive(move || format!("{} today", picked.get()));
    view! {
        <section aria-label="Symbol search" class=CARD>
            <Command label="Find a symbol" class=COMMAND>
                <CommandInput
                    value=query
                    on_value_change=move |next: String| query.set(next)
                    placeholder="Symbol, company or sector"
                    aria_label="Find a symbol"
                />
                <AnimatedSize>
                    <CommandList class="max-h-80">
                        <CommandEmpty class="flex flex-col items-center gap-3 py-8">
                            <span>"Nothing matches “" {move || query.get()} "”"</span>
                            <Button
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                on_click=clear
                            >
                                "Clear the search"
                            </Button>
                        </CommandEmpty>
                        <Show when=has_no_query>
                            <CommandGroup heading="Recent">
                                <For each=move || recent.get() key=|symbol| *symbol let:symbol>
                                    <ListingItem prefix="Recent" symbol=symbol on_pick=pick />
                                </For>
                            </CommandGroup>
                        </Show>
                        {SECTORS.into_iter().map(sector_group).collect_view()}
                    </CommandList>
                </AnimatedSize>
            </Command>
            <div class=PREVIEW>
                <div class="min-w-0 flex-1">
                    <p class="truncate text-[13px] font-medium">
                        {move || listing_of(picked.get()).name}
                    </p>
                    <p class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
                        {move || listing_of(picked.get()).sector}
                        <Badge variant=BadgeVariant::Outline>{SIMULATED}</Badge>
                    </p>
                </div>
                <Sparkline values=values label=chart_label class="w-20 shrink-0 max-sm:hidden" />
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    class="min-w-24 shrink-0"
                    on_click=toggle_watch
                    attr:aria-pressed=move || is_watched.get().to_string()
                >
                    <Show
                        when=move || is_watched.get()
                        fallback=|| view! { <PlusIcon class="size-3.5" /> }
                    >
                        <CheckIcon class="text-success-foreground size-3.5" />
                    </Show>
                    {move || watch_words_of(is_watched.get())}
                </Button>
            </div>
        </section>
    }
}
