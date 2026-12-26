use leptos::prelude::*;

use ndekoui_leptos::cn;

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;
use crate::components::ui::switch::Switch;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::parts::panel::PanelCard;

const TOKENS_PER_MILLION: f64 = 1_000_000.0;

const FIGURE: &str = "text-right tabular-nums";

const BAR: &str = "bg-primary block h-full origin-left rounded-full transition-[scale] duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

struct Model {
    name: &'static str,
    good_at: &'static str,
    context: u32,
    input_price: f64,
    output_price: f64,
    first_word_ms: u32,
}

static MODELS: [Model; 5] = [
    Model {
        name: "Alder Large",
        good_at: "Long reasoning",
        context: 200_000,
        input_price: 4.0,
        output_price: 16.0,
        first_word_ms: 820,
    },
    Model {
        name: "Alder Small",
        good_at: "Everyday replies",
        context: 128_000,
        input_price: 0.6,
        output_price: 2.4,
        first_word_ms: 310,
    },
    Model {
        name: "Birch Mini",
        good_at: "Labels and routing",
        context: 32_000,
        input_price: 0.1,
        output_price: 0.4,
        first_word_ms: 140,
    },
    Model {
        name: "Cedar Pro",
        good_at: "Code and tables",
        context: 400_000,
        input_price: 2.5,
        output_price: 10.0,
        first_word_ms: 560,
    },
    Model {
        name: "Willow Open",
        good_at: "Runs on your servers",
        context: 64_000,
        input_price: 0.3,
        output_price: 0.9,
        first_word_ms: 450,
    },
];

#[derive(Clone, Copy, PartialEq)]
struct Load {
    input: f64,
    output: f64,
    requests: f64,
}

const START_LOAD: Load = Load {
    input: 6_000.0,
    output: 800.0,
    requests: 20_000.0,
};

#[derive(Clone, Copy)]
struct Dial {
    label: &'static str,
    unit: &'static str,
    min: f64,
    max: f64,
    step: f64,
    value_of: fn(&Load) -> f64,
    write: fn(&mut Load, f64),
}

const DIALS: [Dial; 3] = [
    Dial {
        label: "Tokens sent",
        unit: "per request",
        min: 1_000.0,
        max: 80_000.0,
        step: 1_000.0,
        value_of: |load| load.input,
        write: |load, value| load.input = value,
    },
    Dial {
        label: "Tokens written",
        unit: "per request",
        min: 100.0,
        max: 4_000.0,
        step: 100.0,
        value_of: |load| load.output,
        write: |load, value| load.output = value,
    },
    Dial {
        label: "Requests",
        unit: "per month",
        min: 1_000.0,
        max: 100_000.0,
        step: 1_000.0,
        value_of: |load| load.requests,
        write: |load, value| load.requests = value,
    },
];

fn monthly_cost_of(model: &Model, load: Load) -> f64 {
    let input_cost = load.input * model.input_price;
    let output_cost = load.output * model.output_price;
    let request_cost = (input_cost + output_cost) / TOKENS_PER_MILLION;
    request_cost * load.requests
}

fn fits(model: &Model, load: Load) -> bool {
    let needed = load.input + load.output;
    needed <= f64::from(model.context)
}

fn ranked_models(load: Load, only_fitting: bool) -> Vec<&'static Model> {
    let mut models: Vec<&'static Model> = MODELS.iter().collect();
    if only_fitting {
        models.retain(|model| fits(model, load));
    }
    models.sort_by(|left, right| {
        let left_cost = monthly_cost_of(left, load);
        let right_cost = monthly_cost_of(right, load);
        left_cost.total_cmp(&right_cost)
    });
    models
}

fn cheapest_name_of(load: Load) -> Option<&'static str> {
    let fitting = ranked_models(load, true);
    let cheapest = fitting.first()?;
    Some(cheapest.name)
}

fn share_of(model: &Model, load: Load) -> f64 {
    let mut highest = 0.0_f64;
    for candidate in MODELS.iter() {
        highest = highest.max(monthly_cost_of(candidate, load));
    }
    monthly_cost_of(model, load) / highest
}

fn grouped(value: f64) -> String {
    let digits = format!("{value:.0}");
    let count = digits.len();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        let left = count - index;
        let is_group_start = left.is_multiple_of(3);
        let needs_comma = is_group_start && index > 0;
        if needs_comma {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

fn cost_label_of(cost: f64) -> String {
    let amount = grouped(cost);
    format!("${amount}")
}

fn price_label_of(price: f64) -> String {
    format!("${price:.2}")
}

fn context_label_of(context: u32) -> String {
    let thousands = context / 1_000;
    format!("{thousands}k")
}

fn row_class_of(is_fitting: bool) -> &'static str {
    if is_fitting {
        return "";
    }
    "text-muted-foreground"
}

fn bar_style_of(share: f64) -> String {
    format!("scale:{share:.4} 1")
}

fn summary_of(load: Load) -> String {
    let fitting = ranked_models(load, true);
    let count = count_of(fitting.len(), "model", None);
    format!("{count} can hold a request of this size")
}

#[component]
fn ModelRow(model: &'static Model, load: RwSignal<Load>) -> impl IntoView {
    let is_fitting = move || fits(model, load.get());
    let is_too_long = move || !is_fitting();
    let is_cheapest = move || cheapest_name_of(load.get()) == Some(model.name);
    let row_class =
        Signal::derive(move || cn(&["transition-colors duration-200", row_class_of(is_fitting())]));
    let cost = move || cost_label_of(monthly_cost_of(model, load.get()));
    let bar_style = move || bar_style_of(share_of(model, load.get()));
    view! {
        <TableRow class=row_class>
            <TableCell>
                <div class="flex flex-wrap items-center gap-x-2 gap-y-1">
                    <span class="font-medium whitespace-nowrap">{model.name}</span>
                    <Show when=is_cheapest>
                        <Badge variant=BadgeVariant::Success>"Cheapest that fits"</Badge>
                    </Show>
                    <Show when=is_too_long>
                        <Badge variant=BadgeVariant::Warning>"Request too long"</Badge>
                    </Show>
                </div>
                <span class="text-muted-foreground text-xs">{model.good_at}</span>
            </TableCell>
            <TableCell class=FIGURE>{context_label_of(model.context)}</TableCell>
            <TableCell class=FIGURE>{price_label_of(model.input_price)}</TableCell>
            <TableCell class=FIGURE>{price_label_of(model.output_price)}</TableCell>
            <TableCell class=FIGURE>{format!("{} ms", model.first_word_ms)}</TableCell>
            <TableCell class="min-w-32 text-right">
                <span class="font-medium tabular-nums">{cost}</span>
                <span
                    aria-hidden="true"
                    class="bg-foreground/10 mt-1.5 block h-1 overflow-hidden rounded-full"
                >
                    <span class=BAR style=bar_style></span>
                </span>
            </TableCell>
        </TableRow>
    }
}

fn dial_view(dial: &'static Dial, load: RwSignal<Load>) -> impl IntoView {
    let value = move || load.with(|current| (dial.value_of)(current));
    let slider_value = Signal::derive(move || vec![value()]);
    let change = move |next: Vec<f64>| load.update(|current| (dial.write)(current, next[0]));
    view! {
        <div class="flex flex-col gap-2.5">
            <div class="flex items-baseline justify-between gap-2 text-[13px]">
                <span>
                    {dial.label} " "
                    <span class="text-muted-foreground text-xs">{dial.unit}</span>
                </span>
                <span class="font-medium tabular-nums">{move || grouped(value())}</span>
            </div>
            <Slider
                value=slider_value
                min=dial.min
                max=dial.max
                step=dial.step
                thumb_labels=vec![dial.label.to_string()]
                on_value_change=change
            />
        </div>
    }
}

#[component]
pub fn AiStudio02() -> impl IntoView {
    let load = RwSignal::new(START_LOAD);
    let only_fitting = RwSignal::new(false);
    let change_fitting = move |next: bool| only_fitting.set(next);
    let dials = DIALS.iter().map(move |dial| dial_view(dial, load));

    view! {
        <PanelCard
            class="max-w-4xl"
            title="Compare models"
            hint="Set the size of your traffic, the monthly cost follows."
            note="Illustrative prices for fictional models, in dollars per million tokens."
            action=move || {
                view! {
                    <Label class="font-normal">
                        <Switch checked=only_fitting on_checked_change=change_fitting />
                        "Only models that fit"
                    </Label>
                }
            }
        >
            <div class="grid gap-5 sm:grid-cols-3">{dials.collect_view()}</div>
            <div
                role="group"
                tabindex="0"
                aria-label="Models"
                class="focus-visible:ring-ring/25 overflow-x-auto outline-none focus-visible:ring-[3px] focus-visible:ring-inset [&>div]:overflow-visible"
            >
                <Table>
                    <TableHeader>
                        <TableRow>
                            <TableHead>"Model"</TableHead>
                            <TableHead class="text-right">"Context"</TableHead>
                            <TableHead class="text-right">"Sent"</TableHead>
                            <TableHead class="text-right">"Written"</TableHead>
                            <TableHead class="text-right">"First word"</TableHead>
                            <TableHead class="text-right">"Cost a month"</TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        <For
                            each=move || ranked_models(load.get(), only_fitting.get())
                            key=|model| model.name
                            let:model
                        >
                            <ModelRow model=model load=load />
                        </For>
                    </TableBody>
                </Table>
            </div>
            <p aria-live="polite" class="text-[13px]">
                {move || summary_of(load.get())}
            </p>
        </PanelCard>
    }
}
