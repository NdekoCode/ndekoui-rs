use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::icons::{ArrowDownIcon, ArrowUpIcon, PauseIcon, PlayIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::figure_of;

use super::parts::market::{Noise, listing_of, ticked_price_of};
use super::parts::panel::{Panel, SIMULATED};

const SYMBOL: &str = "SLTA";

const PRINT_MS: u64 = 800;

const KEPT: usize = 80;

const SHOWN: usize = 12;

const FIRST_SECOND: u32 = 52_338;

const BLOCK_SIZE: u32 = 1_000;

fn columns_look() -> Look {
    Look::new()
        .grid()
        .grid_columns(&[Track::Rem(4.5), Track::Fr(1.0), Track::Fr(1.0)])
        .items_center()
        .gap_3()
        .px_4()
        .text_size(px(13.0))
}

fn print_row_look() -> Look {
    Look::new()
        .relative()
        .h_7()
        .tabular()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.translate_y(px(0.0)))
        .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0))
}

fn size_bar_look() -> Look {
    Look::new()
        .absolute()
        .top_1()
        .bottom_1()
        .right_4()
        .z(-10)
        .w_24()
        .origin(1.0, 0.5)
        .rounded(theme().radius_sm)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Print {
    number: u32,
    second: u32,
    price: f64,
    size: u32,
    is_buy: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Tape {
    prints: Vec<Print>,
    noise: Noise,
}

impl Tape {
    fn new() -> Self {
        let mut tape = Self {
            prints: Vec::new(),
            noise: Noise::new(77),
        };
        for _ in 0..24 {
            tape.print();
        }
        tape
    }

    fn print(&mut self) {
        let newest = self.prints.first().copied();
        let first = Print {
            number: 0,
            second: FIRST_SECOND,
            price: listing_of(SYMBOL).price,
            size: 0,
            is_buy: true,
        };
        let last = newest.unwrap_or(first);
        let swing = self.noise.swing();
        let draw = self.noise.share();
        let size = (draw * draw * draw * 2_400.0).ceil();
        let pause = 1 + (self.noise.share() * 3.0) as u32;
        let print = Print {
            number: last.number + 1,
            second: last.second + pause,
            price: ticked_price_of(last.price, swing * 0.4),
            size: size as u32,
            is_buy: swing >= 0.0,
        };
        self.prints.insert(0, print);
        self.prints.truncate(KEPT);
    }
}

fn clock_of(second: u32) -> String {
    let hours = second / 3600;
    let minutes = second % 3600 / 60;
    let seconds = second % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

fn size_segments() -> Vec<Segment> {
    vec![
        Segment::new("0", "All sizes"),
        Segment::new("100", "100+"),
        Segment::new("1000", "1,000+"),
    ]
}

fn shown_prints_of(prints: &[Print], least: &str) -> Vec<Print> {
    let least = least.parse::<u32>().unwrap_or(0);
    prints
        .iter()
        .filter(|print| print.size >= least)
        .take(SHOWN)
        .copied()
        .collect()
}

fn price_ink_of(is_buy: bool) -> Look {
    if is_buy {
        return Look::new().text_color(theme().success_foreground);
    }
    Look::new().text_color(theme().destructive_ink)
}

fn side_word_of(is_buy: bool) -> &'static str {
    if is_buy {
        return "Bought at";
    }
    "Sold at"
}

fn bar_look_of(is_buy: bool) -> Look {
    if is_buy {
        return cn([
            size_bar_look(),
            Look::new().bg(theme().success.opacity(0.15)),
        ]);
    }
    cn([
        size_bar_look(),
        Look::new().bg(theme().destructive.opacity(0.12)),
    ])
}

fn bar_style_of(size: u32) -> Look {
    let share = (f64::from(size) / 2_400.0).sqrt().min(1.0);
    Look::new().scale_x(share as f32)
}

fn size_look_of(size: u32) -> Look {
    if size >= BLOCK_SIZE {
        return Look::new().text_right().font_weight(FontWeight::SEMIBOLD);
    }
    Look::new().text_right()
}

fn pause_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Pause the tape";
    }
    "Resume the tape"
}

fn status_of(is_running: bool) -> &'static str {
    if is_running {
        return "Heavier figures are trades of 1,000 shares or more.";
    }
    "Paused. New trades wait until you resume."
}

struct PrintRow {
    key: Key,
    print: Print,
}

component!(PrintRow);

impl PrintRow {
    #[track_caller]
    pub fn new(print: Print) -> Self {
        Self {
            key: Key::here(),
            print,
        }
    }
}

impl RenderOnce for PrintRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { print, .. } = self;

        div()
            .look(cn([columns_look(), print_row_look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(clock_of(print.second)),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().flex().items_center().justify_end().gap_1(),
                        price_ink_of(print.is_buy),
                    ]))
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(side_word_of(print.is_buy)),
                    )
                    .map(|parent| {
                        if print.is_buy {
                            return parent.child(ArrowUpIcon::new().look(Look::new().size_3()));
                        }
                        parent.child(ArrowDownIcon::new().look(Look::new().size_3()))
                    })
                    .child(figure_of(print.price, 2)),
            )
            .child(
                div()
                    .look(size_look_of(print.size))
                    .child(figure_of(f64::from(print.size), 0)),
            )
            .child(
                div()
                    .look(cn([bar_look_of(print.is_buy), bar_style_of(print.size)]))
                    .data("aria-hidden", true),
            )
    }
}

pub struct Trading08 {
    key: Key,
}

component!(Trading08);
ndekoui_gpui::default_new!(Trading08);

#[allow(dead_code)]
impl Trading08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_running = use_signal(window, cx, || true);
        let tape = use_signal(window, cx, Tape::new);
        let least = use_signal(window, cx, || "0".to_string());
        use_cleanup_effect(window, cx, {
            let is_running = is_running.clone();
            let tape = tape.clone();
            move || {
                if !is_running() {
                    return;
                }
                let timer = start_interval(
                    {
                        let tape = tape.clone();
                        move || tape.write().print()
                    },
                    PRINT_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let prints = shown_prints_of(&tape.read().prints, &least.read());
        Panel::new()
            .look(Look::new().max_w_96())
            .title(format!("{SYMBOL} trades"))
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
                div().look(Look::new().px_4().pb_3()).child(
                    Segments::new()
                        .look(Look::new().w_full())
                        .value(least())
                        .segments(size_segments())
                        .label("Smallest trade shown")
                        .on_value_change(move |id: String| least.set(id)),
                ),
            )
            .child(
                div()
                    .look(cn([
                        columns_look(),
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .pb_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    ]))
                    .data("aria-hidden", true)
                    .child(div().child("Time"))
                    .child(div().look(Look::new().text_right()).child("Price"))
                    .child(div().look(Look::new().text_right()).child("Shares")),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(rems(21.0))
                            .flex_col()
                            .overflow_hidden(),
                    )
                    .role(Role::List)
                    .when(prints.is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .h_full()
                                        .items_center()
                                        .justify_center()
                                        .px_6()
                                        .text_center()
                                        .text_size(px(13.0)),
                                )
                                .child("No trade that large yet"),
                        )
                    })
                    .children(
                        prints
                            .into_iter()
                            .map(|print| PrintRow::new(print).key(print.number.to_string())),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_4()
                            .py_3()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(status_of(is_running())),
            )
    }
}
