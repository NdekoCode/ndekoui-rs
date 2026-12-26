use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronLeftIcon;
use ndekoui_leptos::motion::use_measured_size;

use super::parts::panel::{Panel, SIMULATED};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sparkline::{compact_of, signed_percent_of};

const MAP: &str = "relative h-80 w-full overflow-hidden rounded-lg @xl:h-96";

const TILE: &str = "focus-visible:ring-ring/50 aria-pressed:ring-foreground/60 text-foreground absolute flex cursor-pointer flex-col items-start justify-start overflow-hidden rounded-md p-2 text-start outline-none transition-[left,top,width,height,background-color] duration-300 ease-(--ease-in-out-strong) hover:brightness-95 focus-visible:z-10 focus-visible:ring-[3px] focus-visible:ring-inset aria-pressed:ring-2 aria-pressed:ring-inset motion-reduce:transition-none dark:hover:brightness-110";

const FALLBACK_WIDTH: f64 = 640.0;

const FALLBACK_HEIGHT: f64 = 384.0;

const GAP: f64 = 2.0;

const SHOWN_AS_ZERO: f64 = 0.005;

const FULL_TONE: f64 = 4.0;

const STEPS: [f64; 5] = [-4.0, -2.0, 0.0, 2.0, 4.0];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Company {
    symbol: &'static str,
    sector: &'static str,
    worth: f64,
    change: f64,
}

const fn company(symbol: &'static str, sector: &'static str, worth: f64, change: f64) -> Company {
    Company {
        symbol,
        sector,
        worth,
        change,
    }
}

const SECTORS: [&str; 6] = [
    "Technology",
    "Health",
    "Industrials",
    "Consumer",
    "Energy",
    "Materials",
];

const COMPANIES: [Company; 20] = [
    company("KAIO", "Technology", 182.0, 4.97),
    company("LMRA", "Technology", 141.0, -1.56),
    company("ORTL", "Technology", 96.0, 1.21),
    company("PXLN", "Technology", 58.0, 2.84),
    company("QBTC", "Technology", 31.0, -3.4),
    company("SLTA", "Health", 118.0, 0.42),
    company("VRDN", "Health", 74.0, -2.17),
    company("OMNA", "Health", 39.0, 1.02),
    company("HLDN", "Industrials", 88.0, 1.81),
    company("TDWL", "Industrials", 46.0, -0.62),
    company("CRNE", "Industrials", 27.0, 0.35),
    company("FRNW", "Consumer", 67.0, 0.91),
    company("BRKN", "Consumer", 42.0, -1.34),
    company("PLUM", "Consumer", 24.0, 3.12),
    company("NVRA", "Energy", 61.0, -3.85),
    company("SOLM", "Energy", 33.0, 2.26),
    company("GRDL", "Energy", 18.0, -0.48),
    company("QLLN", "Materials", 29.0, -0.74),
    company("STNE", "Materials", 21.0, 0.18),
    company("CLYM", "Materials", 12.0, 1.46),
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Entry {
    name: &'static str,
    worth: f64,
    change: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Tile {
    entry: Entry,
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

fn sector_entry_of(sector: &'static str) -> Entry {
    let mut worth = 0.0;
    let mut weighted = 0.0;
    for company in COMPANIES {
        if company.sector == sector {
            worth += company.worth;
            weighted += company.worth * company.change;
        }
    }
    Entry {
        name: sector,
        worth,
        change: weighted / worth.max(1.0),
    }
}

fn entries_of(sector: Option<&'static str>) -> Vec<Entry> {
    let mut entries: Vec<Entry> = match sector {
        None => SECTORS.into_iter().map(sector_entry_of).collect(),
        Some(sector) => COMPANIES
            .into_iter()
            .filter(|company| company.sector == sector)
            .map(|company| Entry {
                name: company.symbol,
                worth: company.worth,
                change: company.change,
            })
            .collect(),
    };
    entries.sort_by(|left, right| right.worth.total_cmp(&left.worth));
    entries
}

fn worst_ratio_of(areas: &[f64], side: f64) -> f64 {
    let sum: f64 = areas.iter().sum();
    let thickness = sum / side;
    let mut worst = 1.0_f64;
    for area in areas {
        let length = area / thickness;
        let ratio = (length / thickness).max(thickness / length);
        worst = worst.max(ratio);
    }
    worst
}

fn row_length_of(areas: &[f64], side: f64) -> usize {
    let mut length = 1;
    while length < areas.len() {
        let current = worst_ratio_of(&areas[..length], side);
        let wider = worst_ratio_of(&areas[..=length], side);
        if wider > current {
            break;
        }
        length += 1;
    }
    length
}

fn tiles_of(entries: &[Entry], width: f64, height: f64) -> Vec<Tile> {
    let total: f64 = entries.iter().map(|entry| entry.worth).sum();
    let scale = width * height / total.max(1.0);
    let areas: Vec<f64> = entries.iter().map(|entry| entry.worth * scale).collect();
    let mut tiles = Vec::with_capacity(entries.len());
    let mut left = 0.0;
    let mut top = 0.0;
    let mut start = 0;
    while start < areas.len() {
        let room_width = (width - left).max(1.0);
        let room_height = (height - top).max(1.0);
        let is_column = room_width >= room_height;
        let side = room_width.min(room_height);
        let rest = &areas[start..];
        let length = row_length_of(rest, side);
        let row = &rest[..length];
        let sum: f64 = row.iter().sum();
        let thickness = sum / side;
        let mut along = 0.0;
        for (offset, area) in row.iter().enumerate() {
            let extent = area / thickness;
            let entry = entries[start + offset];
            let tile = if is_column {
                Tile {
                    entry,
                    left,
                    top: top + along,
                    width: thickness,
                    height: extent,
                }
            } else {
                Tile {
                    entry,
                    left: left + along,
                    top,
                    width: extent,
                    height: thickness,
                }
            };
            tiles.push(tile);
            along += extent;
        }
        if is_column {
            left += thickness;
        } else {
            top += thickness;
        }
        start += length;
    }
    tiles
}

fn tone_of(change: f64) -> String {
    let strength = (change.abs() / FULL_TONE).min(1.0);
    let share = 8.0 + strength * 38.0;
    let mut color = "var(--success)";
    if change < 0.0 {
        color = "var(--destructive)";
    }
    let is_flat = change.abs() < SHOWN_AS_ZERO;
    if is_flat {
        color = "var(--muted-foreground)";
    }
    format!("color-mix(in oklab, {color} {share:.0}%, var(--card))")
}

fn tile_style_of(tile: &Tile) -> String {
    let left = tile.left;
    let top = tile.top;
    let width = (tile.width - GAP).max(1.0);
    let height = (tile.height - GAP).max(1.0);
    let tone = tone_of(tile.entry.change);
    let place = format!("left:{left:.1}px;top:{top:.1}px");
    let size = format!("width:{width:.1}px;height:{height:.1}px");
    format!("{place};{size};background-color:{tone}")
}

fn has_room_for_name(tile: &Tile) -> bool {
    tile.width >= 52.0 && tile.height >= 32.0
}

fn has_room_for_change(tile: &Tile) -> bool {
    tile.width >= 60.0 && tile.height >= 50.0
}

fn worth_words_of(entry: &Entry) -> String {
    let worth = compact_of(entry.worth * 1_000_000_000.0);
    format!("${worth}")
}

fn entry_words_of(entry: &Entry) -> String {
    let name = entry.name;
    let change = signed_percent_of(entry.change);
    let worth = worth_words_of(entry);
    format!("{name}, {change} today, worth {worth}")
}

fn step_words_of(step: f64) -> String {
    if step == 0.0 {
        return "0%".to_string();
    }
    format!("{step:+.0}%")
}

const HINT: &str = "Area is what a company is worth. Open a sector to see inside.";

const SECTOR_HINT: &str = "Pick a company to read it.";

fn hint_of(sector: Option<&'static str>) -> &'static str {
    if sector.is_some() {
        return SECTOR_HINT;
    }
    HINT
}

#[component]
fn MapTile(
    #[prop(into)] tile: Signal<Tile>,
    #[prop(into)] is_picked: Signal<bool>,
    on_press: Callback<Entry>,
) -> impl IntoView {
    let entry = tile.get_untracked().entry;
    let press = move |_: ev::MouseEvent| on_press.run(entry);
    view! {
        <button
            type="button"
            aria-pressed=move || is_picked.get().then_some("true")
            aria-label=entry_words_of(&entry)
            class=TILE
            style=move || tile_style_of(&tile.get())
            on:click=press
        >
            <Show when=move || has_room_for_name(&tile.get())>
                <span class="max-w-full truncate text-[13px] leading-4 font-medium">
                    {entry.name}
                </span>
            </Show>
            <Show when=move || has_room_for_change(&tile.get())>
                <span class="text-xs tabular-nums">{signed_percent_of(entry.change)}</span>
            </Show>
        </button>
    }
}

#[component]
pub fn Trading19() -> impl IntoView {
    let measured = use_measured_size();
    let sector = RwSignal::new(None::<&'static str>);
    let picked = RwSignal::new(None::<Entry>);
    let entries = Memo::new(move |_| entries_of(sector.get()));
    let tiles = Memo::new(move |_| {
        let size = measured.size();
        let width = size.map_or(FALLBACK_WIDTH, |size| size.width);
        let height = size.map_or(FALLBACK_HEIGHT, |size| size.height);
        entries.with(|entries| tiles_of(entries, width, height))
    });
    let press = Callback::new(move |entry: Entry| {
        if sector.get_untracked().is_none() {
            picked.set(None);
            sector.set(Some(entry.name));
            return;
        }
        picked.set(Some(entry));
    });
    let go_back = move |_: ev::MouseEvent| {
        picked.set(None);
        sector.set(None);
    };
    let title = Signal::derive(move || sector.get().unwrap_or("Market by sector").to_string());
    let reading = move || {
        let hint = hint_of(sector.get());
        picked
            .get()
            .map_or(hint.to_string(), |entry| entry_words_of(&entry))
    };
    let map_tile = move |entry: Entry| {
        let start = Tile {
            entry,
            left: 0.0,
            top: 0.0,
            width: 1.0,
            height: 1.0,
        };
        let tile = Memo::new(move |last: Option<&Tile>| {
            let kept = last.copied().unwrap_or(start);
            tiles.with(|tiles| {
                let found = tiles.iter().find(|tile| tile.entry == entry);
                found.copied().unwrap_or(kept)
            })
        });
        let is_picked = Signal::derive(move || picked.get() == Some(entry));
        view! { <MapTile tile=tile is_picked=is_picked on_press=press /> }
    };
    let scale = STEPS
        .into_iter()
        .map(|step| {
            view! {
                <li
                    class="flex h-5 w-9 items-center justify-center rounded-sm text-xs tabular-nums"
                    style=format!("background-color:{}", tone_of(step))
                >
                    {step_words_of(step)}
                </li>
            }
        })
        .collect_view();
    view! {
        <Panel
            title=title
            note=SIMULATED
            class="max-w-3xl"
            actions=move || {
                view! {
                    <Show when=move || sector.get().is_some()>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            on_click=go_back
                        >
                            <ChevronLeftIcon class="size-3.5" />
                            "All sectors"
                        </Button>
                    </Show>
                }
            }
        >
            <div class="px-3">
                <div
                    node_ref=measured.node()
                    role="group"
                    aria-label="Companies by worth and change"
                    class=MAP
                >
                    <For
                        each=move || entries.get()
                        key=|entry| entry.name
                        children=map_tile
                    />
                </div>
            </div>
            <div class="flex flex-wrap items-center justify-between gap-3 px-4 py-3">
                <p aria-live="polite" class="text-muted-foreground text-xs tabular-nums">
                    {reading}
                </p>
                <ul aria-label="Color scale" class="flex gap-0.5">
                    {scale}
                </ul>
            </div>
        </Panel>
    }
}
