use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::icons::{ArrowDownIcon, ArrowUpIcon, PauseIcon, PlayIcon};

use super::parts::market::{Noise, listing_of, ticked_price_of};
use super::parts::panel::{Panel, SIMULATED};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::figure_of;

const SYMBOL: &str = "SLTA";

const PRINT_MS: u64 = 800;

const KEPT: usize = 80;

const SHOWN: usize = 12;

const FIRST_SECOND: u32 = 52_338;

const BLOCK_SIZE: u32 = 1_000;

const COLUMNS: &str = "grid grid-cols-[4.5rem_1fr_1fr] items-center gap-3 px-4 text-[13px]";

const PRINT_ROW: &str = "relative isolate h-7 tabular-nums transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-1 starting:opacity-0 motion-reduce:translate-y-0";

const SIZE_BAR: &str = "absolute inset-y-1 right-4 -z-10 w-24 origin-right rounded-sm";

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

fn price_ink_of(is_buy: bool) -> &'static str {
    if is_buy {
        return "text-success-foreground";
    }
    "text-destructive-ink"
}

fn side_word_of(is_buy: bool) -> &'static str {
    if is_buy {
        return "Bought at";
    }
    "Sold at"
}

fn bar_class_of(is_buy: bool) -> String {
    if is_buy {
        return cn(&[SIZE_BAR, "bg-success/15"]);
    }
    cn(&[SIZE_BAR, "bg-destructive/12"])
}

fn bar_style_of(size: u32) -> String {
    let share = (f64::from(size) / 2_400.0).sqrt().min(1.0);
    format!("transform:scaleX({share:.3})")
}

fn size_class_of(size: u32) -> &'static str {
    if size >= BLOCK_SIZE {
        return "text-end font-semibold";
    }
    "text-end"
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

#[component]
fn PrintRow(print: Print) -> impl IntoView {
    let price_class = cn(&[
        "inline-flex items-center justify-end gap-1",
        price_ink_of(print.is_buy),
    ]);
    view! {
        <li class=cn(&[COLUMNS, PRINT_ROW])>
            <span class="text-muted-foreground text-xs">{clock_of(print.second)}</span>
            <span class=price_class>
                <span class="sr-only">{side_word_of(print.is_buy)}</span>
                <Show
                    when=move || print.is_buy
                    fallback=|| view! { <ArrowDownIcon class="size-3" /> }
                >
                    <ArrowUpIcon class="size-3" />
                </Show>
                {figure_of(print.price, 2)}
            </span>
            <span class=size_class_of(print.size)>{figure_of(f64::from(print.size), 0)}</span>
            <span
                aria-hidden="true"
                class=bar_class_of(print.is_buy)
                style=bar_style_of(print.size)
            ></span>
        </li>
    }
}

#[component]
pub fn Trading08() -> impl IntoView {
    let is_running = RwSignal::new(true);
    let tape = RwSignal::new(Tape::new());
    let least = RwSignal::new("0".to_string());
    Effect::new(move |_| {
        if !is_running.get() {
            return;
        }
        let timer = start_interval(move || tape.update(Tape::print), PRINT_MS);
        on_cleanup(move || timer.clear());
    });
    let prints = Memo::new(move |_| {
        let least = least.get();
        tape.with(|tape| shown_prints_of(&tape.prints, &least))
    });
    let toggle =
        move |_: ev::MouseEvent| is_running.update(|is_running| *is_running = !*is_running);
    let pause_label = move || pause_label_of(is_running.get());
    let is_empty = move || prints.with(Vec::is_empty);
    view! {
        <Panel
            title=format!("{SYMBOL} trades")
            note=SIMULATED
            class="max-w-sm"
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
            <div class="px-4 pb-3">
                <Segments
                    value=least
                    segments=size_segments()
                    label="Smallest trade shown"
                    class="w-full"
                    on_value_change=move |id: String| least.set(id)
                />
            </div>
            <div
                aria-hidden="true"
                class=cn(&[COLUMNS, "text-muted-foreground pb-1 text-xs"])
            >
                <span>"Time"</span>
                <span class="text-end">"Price"</span>
                <span class="text-end">"Shares"</span>
            </div>
            <ol class="flex h-[21rem] flex-col overflow-hidden">
                <Show when=is_empty>
                    <li class="text-muted-foreground flex h-full items-center justify-center px-6 text-center text-[13px]">
                        "No trade that large yet"
                    </li>
                </Show>
                <For each=move || prints.get() key=|print| print.number let:print>
                    <PrintRow print=print />
                </For>
            </ol>
            <p class="text-muted-foreground px-4 py-3 text-xs">
                {move || status_of(is_running.get())}
            </p>
        </Panel>
    }
}
