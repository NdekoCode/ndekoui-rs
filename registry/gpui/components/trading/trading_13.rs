use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::command::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::sparkline::{Sparkline, TrendText, figure_of};

use super::parts::market::{LISTINGS, Listing, day_values_of, listing_of};
use super::parts::panel::{SIMULATED, SymbolCell};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn command_look() -> Look {
    Look::new().h_auto().rounded_none().bg(transparent_black())
}

fn item_look() -> Look {
    Look::new().h_11().gap_3()
}

fn preview_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .flex()
        .items_center()
        .gap_3()
        .px_4()
        .py_3()
}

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

struct ListingItem {
    key: Key,
    prefix: &'static str,
    symbol: &'static str,
    on_pick: EventHandler<&'static str>,
}

component!(ListingItem);

impl ListingItem {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            prefix: "",
            symbol: "",
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn prefix(mut self, prefix: &'static str) -> Self {
        self.prefix = prefix;
        self
    }

    pub fn symbol(mut self, symbol: &'static str) -> Self {
        self.symbol = symbol;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for ListingItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            prefix,
            symbol,
            on_pick,
            ..
        } = self;

        let listing = listing_of(symbol);
        CommandItem::new()
            .look(item_look())
            .value(search_value_of(prefix, listing))
            .on_select({
                let symbol = symbol;
                move |_: String| on_pick.call(symbol)
            })
            .child(SymbolCell::new().symbol(symbol).name(listing.name))
            .child(
                div()
                    .look(
                        Look::new()
                            .ml_auto()
                            .flex()
                            .items_center()
                            .gap_3()
                            .tabular(),
                    )
                    .child(figure_of(listing.price, 2))
                    .child(
                        TrendText::new()
                            .look(
                                Look::new()
                                    .w_16()
                                    .justify_end()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .value(listing.change()),
                    ),
            )
    }
}

pub struct Trading13 {
    key: Key,
}

component!(Trading13);
ndekoui_gpui::default_new!(Trading13);

#[allow(dead_code)]
impl Trading13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let query = use_signal(window, cx, String::new);
        let recent = use_signal(window, cx, || vec!["KAIO", "TDWL"]);
        let watched = use_signal(window, cx, || vec!["HLDN"]);
        let picked = use_signal(window, cx, || "KAIO");
        let shown = listing_of(picked());
        let is_watched = watched.read().contains(&picked());
        let pick = {
            let picked = picked.clone();
            let recent = recent.clone();
            move |symbol: &'static str| {
                let next = with_recent(&recent.peek(), symbol);
                recent.set(next);
                picked.set(symbol);
            }
        };
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Symbol search")
            .child(
                Command::new()
                    .look(command_look())
                    .label("Find a symbol")
                    .child(
                        CommandInput::new()
                            .value(query())
                            .on_value_change({
                                let query = query.clone();
                                move |next: String| query.set(next)
                            })
                            .placeholder("Symbol, company or sector")
                            .aria_label("Find a symbol"),
                    )
                    .child(
                        AnimatedSize::new().child(
                            CommandList::new()
                                .look(Look::new().max_h_80())
                                .child(
                                    CommandEmpty::new()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .flex_col()
                                                .items_center()
                                                .gap_3()
                                                .py_8(),
                                        )
                                        .child(div().child(format!("Nothing matches “{query}”")))
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .size(ButtonSize::Sm)
                                                .on_click({
                                                    let query = query.clone();
                                                    move |_| query.set(String::new())
                                                })
                                                .child("Clear the search"),
                                        ),
                                )
                                .when(query.read().is_empty(), |parent| {
                                    parent.child(CommandGroup::new().heading("Recent").children(
                                        recent().into_iter().map(|symbol| {
                                            ListingItem::new()
                                                .key(symbol)
                                                .prefix("Recent")
                                                .symbol(symbol)
                                                .on_pick(pick)
                                        }),
                                    ))
                                })
                                .children(SECTORS.into_iter().map(|sector| {
                                    CommandGroup::new().key(sector).heading(sector).children(
                                        listings_in(sector).into_iter().map(|listing| {
                                            ListingItem::new()
                                                .key(listing.symbol)
                                                .prefix("All")
                                                .symbol(listing.symbol)
                                                .on_pick(pick)
                                        }),
                                    )
                                })),
                        ),
                    ),
            )
            .child(
                div()
                    .look(preview_look())
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(shown.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_2()
                                            .gap_y_1()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(shown.sector)
                                    .child(
                                        Badge::new()
                                            .variant(BadgeVariant::Outline)
                                            .child(SIMULATED),
                                    ),
                            ),
                    )
                    .child(
                        Sparkline::new()
                            .look(
                                Look::new()
                                    .w_20()
                                    .flex_shrink_0()
                                    .max_sm(|look| look.hidden()),
                            )
                            .values(day_values_of(shown, 32))
                            .label(format!("{} today", shown.symbol)),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().min_w_24().flex_shrink_0())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .aria_pressed(is_watched)
                            .on_click(move |_| {
                                let next = toggled(&watched.peek(), picked());
                                watched.set(next);
                            })
                            .map(|parent| {
                                if is_watched {
                                    return parent.child(
                                        CheckIcon::new().look(
                                            Look::new()
                                                .text_color(theme().success_foreground)
                                                .size_3p5(),
                                        ),
                                    );
                                }
                                parent.child(PlusIcon::new().look(Look::new().size_3p5()))
                            })
                            .child(watch_words_of(is_watched)),
                    ),
            )
    }
}
