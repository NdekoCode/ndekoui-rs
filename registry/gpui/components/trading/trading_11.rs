use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{PauseIcon, PlayIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::sparkline::{Trend, TrendText, figure_of, signed_money_of};

use super::parts::live::{Quote, flash_look_of, use_live_board};
use super::parts::panel::SIMULATED;

fn strip_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .items_center()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn window_look() -> Look {
    Look::new()
        .group("tape")
        .relative()
        .min_w_0()
        .flex_1()
        .overflow_hidden()
        .mask_fade(Edge::Left, px(0.0), rems(2.0))
        .mask_fade(Edge::Right, px(0.0), rems(2.0))
        .motion_reduce(|look| look.overflow_x_scroll().no_mask())
}

fn track_look() -> Look {
    Look::new()
        .flex()
        .w_fit()
        .var("marquee-duration", 48000.0)
        .group_focus_within("tape", |look| look.animation_paused())
        .group_hover("tape", |look| look.animation_paused())
        .group_data("tape", "held=true", |look| look.animation_paused())
        .motion_safe(|look| look.animate(Animation::Marquee))
}

fn item_look() -> Look {
    Look::new()
        .mx_0p5()
        .flex()
        .h_9()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_size(px(13.0))
        .whitespace_nowrap()
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
        .when_data("aria-pressed", |look| {
            look.bg(theme().foreground.opacity(0.06))
        })
}

fn detail_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .min_h_5()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap_x_4()
        .gap_y_1()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

fn pause_label_of(is_held: bool) -> &'static str {
    if is_held {
        return "Start the ticker tape";
    }
    "Pause the ticker tape"
}

struct TapeItem {
    key: Key,
    quote: Quote,
    fresh: Option<Trend>,
    is_picked: bool,
    is_copy: bool,
    on_pick: EventHandler<&'static str>,
}

component!(TapeItem);

impl TapeItem {
    #[track_caller]
    pub fn new(quote: Quote) -> Self {
        Self {
            key: Key::here(),
            quote,
            fresh: None,
            is_picked: false,
            is_copy: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn fresh(mut self, fresh: Trend) -> Self {
        self.fresh = Some(fresh);
        self
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn is_copy(mut self, is_copy: bool) -> Self {
        self.is_copy = is_copy;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for TapeItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            quote,
            fresh,
            is_picked,
            is_copy,
            on_pick,
            ..
        } = self;

        let symbol = quote.listing.symbol;
        let mut tab_stop = 0;
        if is_copy {
            tab_stop = -1;
        }
        html::button()
            .look(item_look())
            .tabindex(tab_stop)
            .aria_pressed(is_picked)
            .on_click({
                let symbol = symbol;
                move |_| on_pick.call(symbol)
            })
            .child(CompanyMark::new().seed(quote.listing.name))
            .child(
                div()
                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                    .child(symbol),
            )
            .child(
                div()
                    .look(cn([Look::new().px_1(), flash_look_of(fresh)]))
                    .child(figure_of(quote.price, 2)),
            )
            .child(
                TrendText::new()
                    .look(Look::new().text_xs().line_height(rems(1.0)))
                    .value(quote.change()),
            )
    }
}

pub struct Trading11 {
    key: Key,
}

component!(Trading11);
ndekoui_gpui::default_new!(Trading11);

#[allow(dead_code)]
impl Trading11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_held = use_signal(window, cx, || false);
        let is_running = use_signal(window, cx, || true);
        let board = use_live_board(window, cx, is_running);
        let picked = use_signal(window, cx, || None::<&'static str>);
        let live = board();
        let shown = picked().map(|symbol| live.quote(symbol));
        let pick = {
            let picked = picked.clone();
            move |symbol: &'static str| {
                let is_same = picked() == Some(symbol);
                if is_same {
                    picked.set(None);
                    return;
                }
                picked.set(Some(symbol));
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(56.0))
                    .min_w_0()
                    .flex_col()
                    .gap_3(),
            )
            .role(Role::Region)
            .aria_label("Ticker tape")
            .child(
                div()
                    .look(strip_look())
                    .child(
                        Button::new()
                            .look(Look::new().ml_2().flex_shrink_0())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(pause_label_of(is_held()))
                            .on_click({
                                let is_held = is_held.clone();
                                move |_| is_held.toggle()
                            })
                            .map(|parent| {
                                if is_held() {
                                    return parent.child(PlayIcon::new());
                                }
                                parent.child(PauseIcon::new())
                            }),
                    )
                    .child(
                        div().look(window_look()).data("held", true).child(
                            div()
                                .look(track_look())
                                .child(div().look(Look::new().flex().py_1()).children(
                                    live.quotes.iter().copied().map(|quote| {
                                        TapeItem::new(quote)
                                            .key(quote.listing.symbol)
                                            .when_some(
                                                live.fresh_trend(quote.listing.symbol),
                                                |parent, fresh| parent.fresh(fresh),
                                            )
                                            .is_picked(picked() == Some(quote.listing.symbol))
                                            .on_pick(pick)
                                    }),
                                ))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .py_1()
                                                .motion_reduce(|look| look.hidden()),
                                        )
                                        .data("aria-hidden", true)
                                        .children(live.quotes.iter().copied().map(|quote| {
                                            TapeItem::new(quote)
                                                .key(quote.listing.symbol)
                                                .when_some(
                                                    live.fresh_trend(quote.listing.symbol),
                                                    |parent, fresh| parent.fresh(fresh),
                                                )
                                                .is_picked(picked() == Some(quote.listing.symbol))
                                                .is_copy(true)
                                                .on_pick(pick)
                                        })),
                                ),
                        ),
                    )
                    .child(
                        Badge::new()
                            .look(
                                Look::new()
                                    .mr_3()
                                    .hidden()
                                    .flex_shrink_0()
                                    .sm(|look| look.flex()),
                            )
                            .variant(BadgeVariant::Secondary)
                            .child(SIMULATED),
                    ),
            )
            .child(div().look(detail_look()).map(|parent| {
                if let Some(quote) = shown {
                    return parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().foreground)
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(quote.listing.name),
                        )
                        .child(div().child(quote.listing.sector))
                        .child(div().child(format!(
                            "Previous close {}",
                            figure_of(quote.listing.previous, 2)
                        )))
                        .child(div().child(format!("Moved {}", signed_money_of(quote.moved()))));
                }
                parent.child(div().look(Look::new().min_w_0()).child(
                    "Pick a symbol on the tape to read more. It waits while you point at it.",
                ))
            }))
    }
}
