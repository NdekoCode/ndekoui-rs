use gpui::{Empty, Role};
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronLeftIcon;
use ndekoui_gpui::motion::use_measured_size;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sparkline::{compact_of, signed_percent_of};

use super::parts::panel::{Panel, SIMULATED};

fn map_look() -> Look {
    Look::new()
        .relative()
        .h_80()
        .w_full()
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .at_container(px(576.0), |look| look.h_96())
}

fn tile_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .absolute()
        .flex()
        .cursor_pointer()
        .flex_col()
        .items_start()
        .justify_start()
        .overflow_hidden()
        .rounded(theme().radius_md)
        .p_2()
        .text_left()
        .transition(Moves::SIZE | Moves::COLORS, 300, Curve::InOutStrong)
        .focus_visible(|look| {
            look.ring(px(3.0), theme().ring.opacity(0.5))
                .z(10)
                .ring_inset()
        })
        .when_data("aria-pressed", |look| {
            look.ring(px(2.0), theme().foreground.opacity(0.6))
                .ring_inset()
        })
        .motion_reduce(|look| look.no_transition())
}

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

fn tile_style_of(tile: &Tile) -> Look {
    let left = tile.left;
    let top = tile.top;
    let width = (tile.width - GAP).max(1.0);
    let height = (tile.height - GAP).max(1.0);
    let tone = tone_of(tile.entry.change);
    let place = Look::new().left(px(left as f32)).top(px(top as f32));
    let size = Look::new().w(px(width as f32)).h(px(height as f32));
    cn([place, size, Look::new().bg(css_color(&tone))])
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

struct MapTile {
    key: Key,
    tile: Tile,
    is_picked: bool,
    on_press: EventHandler<Entry>,
}

component!(MapTile);

impl MapTile {
    #[track_caller]
    pub fn new(tile: Tile) -> Self {
        Self {
            key: Key::here(),
            tile,
            is_picked: false,
            on_press: Callback::new(|_| {}),
        }
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn on_press(mut self, on_press: impl Fn(Entry) + 'static) -> Self {
        self.on_press = Callback::new(on_press);
        self
    }
}

impl RenderOnce for MapTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tile,
            is_picked,
            on_press,
            ..
        } = self;

        let entry = tile.entry;
        html::button()
            .look(cn([tile_look(), tile_style_of(&tile)]))
            .aria_pressed(is_picked)
            .aria_label(entry_words_of(&entry))
            .on_click({
                let entry = entry.clone();
                move |_| on_press.call(entry)
            })
            .when(has_room_for_name(&tile), |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .max_w_full()
                                .truncate()
                                .text_size(px(13.0))
                                .line_height(rems(1.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(entry.name),
                )
            })
            .when(has_room_for_change(&tile), |parent| {
                parent.child(
                    div()
                        .look(Look::new().text_xs().line_height(rems(1.0)).tabular())
                        .child(signed_percent_of(entry.change)),
                )
            })
    }
}

pub struct Trading19 {
    key: Key,
}

component!(Trading19);
ndekoui_gpui::default_new!(Trading19);

#[allow(dead_code)]
impl Trading19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading19 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let measured = use_measured_size(window, cx);
        let size = measured.size();
        let width = size.map_or(FALLBACK_WIDTH, |size| size.width);
        let height = size.map_or(FALLBACK_HEIGHT, |size| size.height);
        let sector = use_signal(window, cx, || None::<&'static str>);
        let picked = use_signal(window, cx, || None::<Entry>);
        let entries = entries_of(sector());
        let tiles = tiles_of(&entries, width, height);
        let reading = picked().map(|entry| entry_words_of(&entry));
        let press = {
            let picked = picked.clone();
            let sector = sector.clone();
            move |entry: Entry| {
                if sector().is_none() {
                    picked.set(None);
                    sector.set(Some(entry.name));
                    return;
                }
                picked.set(Some(entry));
            }
        };
        Panel::new()
            .look(Look::new().max_w(rems(48.0)))
            .title(sector().unwrap_or("Market by sector"))
            .note(SIMULATED)
            .actions(if sector().is_some() {
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let picked = picked.clone();
                        let sector = sector.clone();
                        move |_| {
                            picked.set(None);
                            sector.set(None);
                        }
                    })
                    .child(ChevronLeftIcon::new().look(Look::new().size_3p5()))
                    .child("All sectors")
                    .into_any_element()
            } else {
                Empty.into_any_element()
            })
            .child(
                div().look(Look::new().px_3()).child(
                    div()
                        .look(map_look())
                        .role(Role::Group)
                        .aria_label("Companies by worth and change")
                        .children(tiles.into_iter().map(|tile| {
                            MapTile::new(tile)
                                .key(tile.entry.name)
                                .is_picked(picked() == Some(tile.entry))
                                .on_press(press)
                        }))
                        .child(measured.probe()),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_4()
                            .py_3(),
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
                            .child(reading.unwrap_or(hint_of(sector()).to_string())),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().gap_0p5())
                            .role(Role::List)
                            .aria_label("Color scale")
                            .children(STEPS.into_iter().map(|step| {
                                div()
                                    .id(step.to_string())
                                    .look(cn([
                                        Look::new()
                                            .flex()
                                            .h_5()
                                            .w_9()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_sm)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                        Look::new().bg(css_color(&tone_of(step))),
                                    ]))
                                    .child(step_words_of(step))
                            })),
                    ),
            )
    }
}
