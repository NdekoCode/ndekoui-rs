use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{EyeIcon, PauseIcon, PlayIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{Sparkline, TrendText, figure_of};

use super::parts::live::{flash_look_of, use_live_board};
use super::parts::market::{LISTINGS, Listing, day_values_of};
use super::parts::panel::{Panel, SIMULATED, SymbolCell};

const SPARK_POINTS: usize = 32;

fn row_look() -> Look {
    Look::new()
        .group("row")
        .relative()
        .grid()
        .h(rems(3.5))
        .grid_columns(&[Track::Fr(1.0), Track::Rem(5.5), Track::Rem(1.75)])
        .items_center()
        .gap_3()
        .rounded(theme().radius_md)
        .px_2()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .at_container(px(320.0), |look| {
            look.grid_columns(&[
                Track::Fr(1.0),
                Track::Rem(4.5),
                Track::Rem(5.5),
                Track::Rem(1.75),
            ])
        })
}

fn remove_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .opacity(1.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .sm(|look| {
            look.opacity(0.0)
                .group_focus_within("row", |look| look.opacity(1.0))
                .group_hover("row", |look| look.opacity(1.0))
        })
}

fn empty_look() -> Look {
    Look::new()
        .flex()
        .h_56()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .px_6()
        .text_center()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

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

struct WatchRow {
    key: Key,
    listing: &'static Listing,
    price: f64,
    change: f64,
    flash: Look,
    on_remove: EventHandler<&'static str>,
}

component!(WatchRow);

impl WatchRow {
    #[track_caller]
    pub fn new(listing: &'static Listing) -> Self {
        Self {
            key: Key::here(),
            listing,
            price: 0.0,
            change: 0.0,
            flash: Look::new(),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn price(mut self, price: f64) -> Self {
        self.price = price;
        self
    }

    pub fn change(mut self, change: f64) -> Self {
        self.change = change;
        self
    }

    pub fn flash(mut self, flash: Look) -> Self {
        self.flash = flash;
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(&'static str) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for WatchRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            listing,
            price,
            change,
            flash,
            on_remove,
            ..
        } = self;

        let values = use_hook(window, cx, || day_values_of(listing, SPARK_POINTS));
        let symbol = listing.symbol;
        div()
            .look(row_look())
            .child(SymbolCell::new().symbol(symbol).name(listing.name))
            .child(
                Sparkline::new()
                    .look(
                        Look::new()
                            .hidden()
                            .at_container(px(320.0), |look| look.block()),
                    )
                    .values(values)
                    .label(format!("{symbol} today"))
                    .is_area(true),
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
                            .tabular(),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().px_1().font_weight(FontWeight::MEDIUM),
                                flash,
                            ]))
                            .child(figure_of(price, 2)),
                    )
                    .child(
                        TrendText::new()
                            .look(Look::new().px_1().text_xs().line_height(rems(1.0)))
                            .value(change),
                    ),
            )
            .child(
                Button::new()
                    .look(remove_look())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Remove {symbol} from the watchlist"))
                    .on_click(move |_| on_remove.call(symbol))
                    .child(XIcon::new().look(Look::new().size_3p5())),
            )
    }
}

pub struct Trading01 {
    key: Key,
}

component!(Trading01);
ndekoui_gpui::default_new!(Trading01);

#[allow(dead_code)]
impl Trading01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_running = use_signal(window, cx, || true);
        let board = use_live_board(window, cx, is_running);
        let symbols = use_signal(window, cx, first_symbols);
        let shown = use_signal(window, cx, || Shown::All);
        let spoken = use_signal(window, cx, String::new);
        let live = board();
        let rows: Vec<&'static str> = symbols()
            .into_iter()
            .filter(|symbol| is_shown(shown(), live.quote(symbol).change()))
            .collect();
        let has_symbols = !symbols.read().is_empty();
        let remove = {
            let spoken = spoken.clone();
            let symbols = symbols.clone();
            move |symbol: &'static str| {
                symbols.write().retain(|kept| *kept != symbol);
                spoken.set(format!("{symbol} removed from the watchlist"));
            }
        };
        let restore = {
            let shown = shown.clone();
            let spoken = spoken.clone();
            move |_: ClickEvent| {
                symbols.set(first_symbols());
                shown.set(Shown::All);
                spoken.set("Watchlist restored".to_string());
            }
        };

        Panel::new()
            .look(Look::new().max_w(rems(28.0)))
            .title("Watchlist")
            .note(SIMULATED)
            .actions(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(pause_label_of(is_running()))
                    .on_click({
                        let is_running = is_running.clone();
                        move |_| is_running.toggle()
                    })
                    .map(|parent| {
                        if is_running() {
                            return parent.child(PauseIcon::new());
                        }
                        parent.child(PlayIcon::new())
                    })
                    .into_any_element(),
            )
            .child(
                div().look(Look::new().px_4().pb_2()).child(
                    Segments::new()
                        .look(Look::new().w_full())
                        .value(shown_id_of(shown()))
                        .segments(filters())
                        .label("Symbols shown")
                        .on_value_change(move |id: String| shown.set(shown_from(&id))),
                ),
            )
            .map(|parent| {
                if rows.is_empty() {
                    return parent.child(
                        div()
                            .look(empty_look())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .size_9()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_lg),
                                    )
                                    .child(EyeIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(empty_words_of(has_symbols)),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(restore)
                                    .child("Show the starting list"),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().container().flex().flex_col().px_2().pb_2())
                        .role(Role::List)
                        .children(rows.into_iter().map(|symbol| {
                            WatchRow::new(live.quote(symbol).listing)
                                .key(symbol)
                                .price(live.price(symbol))
                                .change(live.quote(symbol).change())
                                .flash(flash_look_of(live.fresh_trend(symbol)))
                                .on_remove(remove)
                        })),
                )
            })
            .child(LiveRegion::new().message(spoken()))
    }
}
