use leptos::prelude::*;

use super::holdings::{Line, total_of};
use super::panel::{Panel, SIMULATED};
use crate::components::ui::sparkline::{TrendText, signed_money_of};

const ROW: &str = "grid grid-cols-[3.25rem_minmax(0,1fr)_5.5rem] items-center gap-2 text-[13px]";

const BAR: &str = "absolute inset-y-0.5 rounded-sm transition-[left,width] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

fn widest_of(lines: &[Line]) -> f64 {
    let mut widest = 1.0_f64;
    for line in lines {
        widest = widest.max(line.moved_today().abs());
    }
    widest
}

fn ranked(lines: &[Line]) -> Vec<Line> {
    let mut ranked = lines.to_vec();
    ranked.sort_by(|left, right| right.moved_today().total_cmp(&left.moved_today()));
    ranked
}

fn bar_style_of(moved: f64, widest: f64) -> String {
    let width = moved.abs() / widest * 50.0;
    let mut left = 50.0;
    let mut color = "var(--success)";
    if moved < 0.0 {
        left -= width;
        color = "var(--destructive)";
    }
    format!("left:{left:.2}%;width:{width:.2}%;background-color:{color}")
}

#[component]
pub fn DayImpact(#[prop(into)] lines: Signal<Vec<Line>>) -> impl IntoView {
    let widest = Memo::new(move |_| lines.with(|lines| widest_of(lines)));
    let total = Signal::derive(move || lines.with(|lines| total_of(lines, Line::moved_today)));
    let total_text = Signal::derive(move || signed_money_of(total.get()));
    let row = move |first: Line| {
        let symbol = first.listing.symbol;
        let moved = Memo::new(move |_| {
            lines.with(|lines| {
                let found = lines.iter().find(|line| line.listing.symbol == symbol);
                found.copied().unwrap_or(first).moved_today()
            })
        });
        let moved_text = Signal::derive(move || signed_money_of(moved.get()));
        view! {
            <li class=ROW>
                <span class="font-medium">{symbol}</span>
                <span
                    aria-hidden="true"
                    class="bg-foreground/[0.03] relative h-6 rounded-sm"
                >
                    <span class="bg-border absolute inset-y-0 left-1/2 w-px"></span>
                    <span
                        class=BAR
                        style=move || bar_style_of(moved.get(), widest.get())
                    ></span>
                </span>
                <TrendText value=moved text=moved_text class="justify-end" />
            </li>
        }
    };
    view! {
        <Panel
            title="What moved today"
            note=SIMULATED
            class="h-full"
            actions=move || {
                view! { <TrendText value=total text=total_text is_chip=true /> }
            }
        >
            <ul class="flex flex-col gap-2 px-4 pt-1 pb-4">
                <For
                    each=move || lines.with(|lines| ranked(lines))
                    key=|line| line.listing.symbol
                    children=row
                />
            </ul>
        </Panel>
    }
}
