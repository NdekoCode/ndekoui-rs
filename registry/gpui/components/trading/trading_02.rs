use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, SlidersIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::candle_chart::{Candle, CandleChart};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuSeparator,
    DropdownMenuTrigger,
};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::{TrendText, figure_of};
use crate::components::ui::spinner::Spinner;

use super::parts::market::{INTERVALS, Interval, candles_of, listing_of};
use super::parts::panel::{SIMULATED, SymbolCell};

const SYMBOL: &str = "HLDN";

const CANDLES: usize = 160;

const LOAD_MS: u64 = 450;

const PERIODS: [usize; 3] = [10, 20, 50];

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .max_w(rems(48.0))
        .min_w_0()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn stage_look() -> Look {
    Look::new()
        .relative()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .when_data("loading", |look| look.opacity(0.4))
}

fn interval_segments() -> Vec<Segment> {
    INTERVALS
        .iter()
        .map(|interval| Segment::new(interval.id(), interval.id()))
        .collect()
}

fn with_period(periods: &[usize], period: usize, is_on: bool) -> Vec<usize> {
    PERIODS
        .into_iter()
        .filter(|candidate| {
            if *candidate == period {
                return is_on;
            }
            periods.contains(candidate)
        })
        .collect()
}

fn chart_label_of(interval: Interval) -> String {
    let words = interval.words();
    format!("{SYMBOL}, {words} candles")
}

fn interval_candles(interval: Interval) -> Vec<Candle> {
    candles_of(listing_of(SYMBOL), interval, CANDLES)
}

pub struct Trading02 {
    key: Key,
}

component!(Trading02);
ndekoui_gpui::default_new!(Trading02);

#[allow(dead_code)]
impl Trading02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let listing = listing_of(SYMBOL);
        let wanted = use_signal(window, cx, || Interval::Day);
        let loaded = use_signal(window, cx, || Interval::Day);
        let periods = use_signal(window, cx, || vec![20_usize]);
        let shows_volume = use_signal(window, cx, || true);
        let candles = use_memo(window, cx, {
            let loaded = loaded.clone();
            move || interval_candles(loaded())
        });
        let is_loading = wanted() != loaded();

        use_cleanup_effect(window, cx, {
            let loaded = loaded.clone();
            let wanted = wanted.clone();
            move || {
                let next = wanted();
                let is_ready = next == loaded();
                if is_ready {
                    return;
                }
                let timer = start_timeout(
                    {
                        let loaded = loaded.clone();
                        move || loaded.set(next)
                    },
                    LOAD_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });

        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Price chart")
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
                            .look(Look::new().flex().min_w_0().items_center().gap_4())
                            .child(SymbolCell::new().symbol(listing.symbol).name(listing.name))
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().items_end().tabular())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_base()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child(figure_of(listing.price, 2)),
                                    )
                                    .child(
                                        TrendText::new()
                                            .look(Look::new().text_xs().line_height(rems(1.0)))
                                            .value(listing.change()),
                                    ),
                            ),
                    )
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Secondary)
                            .child(SIMULATED),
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
                            .gap_2(),
                    )
                    .child(
                        Segments::new()
                            .value(wanted().id())
                            .segments(interval_segments())
                            .label("Candle interval")
                            .on_value_change(move |id: String| wanted.set(Interval::from_id(&id))),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .when(is_loading, |parent| {
                                parent.child(
                                    Spinner::new()
                                        .look(Look::new().size_4())
                                        .label("Loading candles"),
                                )
                            })
                            .child(
                                DropdownMenu::new()
                                    .child(
                                        DropdownMenuTrigger::new()
                                            .look(button_variants(
                                                ButtonVariant::Outline,
                                                ButtonSize::Sm,
                                            ))
                                            .child(SlidersIcon::new().look(Look::new().size_3p5()))
                                            .child("Indicators")
                                            .child(
                                                ChevronDownIcon::new().look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .size_3p5(),
                                                ),
                                            ),
                                    )
                                    .child(
                                        DropdownMenuContent::new()
                                            .look(Look::new().min_w_48())
                                            .children(PERIODS.into_iter().map(|period| {
                                                DropdownMenuCheckboxItem::new()
                                                    .key(period)
                                                    .checked(periods.read().contains(&period))
                                                    .on_checked_change({
                                                        let period = period.clone();
                                                        let periods = periods.clone();
                                                        move |is_on: bool| {
                                                            let next = with_period(
                                                                &periods.peek(),
                                                                period,
                                                                is_on,
                                                            );
                                                            periods.set(next);
                                                        }
                                                    })
                                                    .child(format!("Moving average {period}"))
                                            }))
                                            .child(DropdownMenuSeparator::new())
                                            .child(
                                                DropdownMenuCheckboxItem::new()
                                                    .checked(shows_volume())
                                                    .on_checked_change({
                                                        let shows_volume = shows_volume.clone();
                                                        move |is_on: bool| shows_volume.set(is_on)
                                                    })
                                                    .child("Volume"),
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(
                html::tag()
                    .look(stage_look())
                    .aria_busy(is_loading)
                    .data("loading", is_loading)
                    .child(
                        CandleChart::new()
                            .candles(candles())
                            .label(chart_label_of(loaded()))
                            .averages(periods())
                            .shows_volume(shows_volume()),
                    ),
            )
    }
}
