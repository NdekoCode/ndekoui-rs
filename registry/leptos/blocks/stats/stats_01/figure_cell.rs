use leptos::prelude::*;
use ndekoui_leptos::number_format::NumberFormatOptions;
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;

use super::data::{Figure, Reading};

const CELL: &str = "group/figure bg-foreground/[0.03] hover:bg-foreground/[0.05] focus-visible:ring-ring/25 data-[lit=true]:bg-foreground/[0.05] flex min-w-0 flex-col justify-between gap-8 rounded-2xl p-5 transition-colors duration-150 outline-none focus-visible:ring-[3px] @2xl:p-6";

const DETAIL: &str = "text-muted-foreground transition-opacity duration-150 group-hover/figure:opacity-0 group-focus-visible/figure:opacity-0 group-data-[lit=true]/figure:opacity-0";

const CONTEXT: &str = "text-foreground opacity-0 transition-opacity duration-150 group-hover/figure:opacity-100 group-focus-visible/figure:opacity-100 group-data-[lit=true]/figure:opacity-100";

fn format_of(fraction_digits: u8) -> NumberFormatOptions {
    NumberFormatOptions {
        minimum_fraction_digits: Some(fraction_digits),
        maximum_fraction_digits: Some(fraction_digits),
        ..NumberFormatOptions::new()
    }
}

fn lit_text(is_lit: bool) -> &'static str {
    if is_lit {
        return "true";
    }
    "false"
}

/// A headline figure with what it measures, the comparison behind it on
/// hover, focus or the demonstration's light, and the proof drawn below.
#[component]
pub fn FigureCell(
    figure: Figure,
    #[prop(into)] reading: Signal<Reading>,
    /// The demonstration shows the comparison as a hover would.
    #[prop(into)]
    is_lit: Signal<bool>,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    let label_id = use_id();
    let value_id = use_id();
    let context_id = use_id();
    let name_ids = format!("{label_id} {value_id}");
    let format = format_of(figure.fraction_digits);
    let classes = cn(&[CELL, class]);
    let value = Signal::derive(move || reading.get().value);
    let context = move || reading.get().context;
    let lit = move || lit_text(is_lit.get());
    let described_by = context_id.clone();
    view! {
        <div
            role="group"
            tabindex="0"
            aria-labelledby=name_ids
            aria-describedby=described_by
            data-lit=lit
            class=classes
        >
            <div class="flex flex-col gap-2">
                <p id=label_id class="text-muted-foreground text-[13px] font-medium">
                    {figure.label}
                </p>
                <span id=value_id class="flex">
                    <MotionNumber
                        value=value
                        format=format
                        suffix=figure.suffix.to_string()
                        class="text-4xl font-semibold @5xl:text-5xl"
                    />
                </span>
                <div class="grid text-[13px] leading-5 *:col-start-1 *:row-start-1">
                    <p class=DETAIL>{figure.detail}</p>
                    <p id=context_id class=CONTEXT>
                        {context}
                    </p>
                </div>
            </div>
            {children()}
        </div>
    }
}
