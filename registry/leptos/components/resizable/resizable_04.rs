use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::resizable::{
    PanelLayout, PanelRule, ResizableGroup, ResizableHandle, ResizablePanel, use_panels,
};
use leptos::ev;
use leptos::prelude::*;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-xl flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PART: &str =
    "flex h-full min-w-0 flex-col justify-between p-2.5 transition-opacity duration-150";

const YEARLY: f64 = 48_000.0;

const PANELS: [PanelRule; 4] = [
    PanelRule::new(40.0).min(8.0),
    PanelRule::new(25.0).min(8.0),
    PanelRule::new(20.0).min(8.0),
    PanelRule::new(15.0).min(8.0),
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Share {
    name: &'static str,
    handle: &'static str,
    tint: &'static str,
    buys: f64,
    single: &'static str,
    unit: &'static str,
}

const SHARES: [Share; 4] = [
    Share {
        name: "Stage",
        handle: "Between stage and artists",
        tint: "background:color-mix(in oklab,var(--series-1) 22%,transparent)",
        buys: 1_600.0,
        single: "evening of stage hire",
        unit: "evenings of stage hire",
    },
    Share {
        name: "Artists",
        handle: "Between artists and print",
        tint: "background:color-mix(in oklab,var(--series-2) 22%,transparent)",
        buys: 750.0,
        single: "artist fee",
        unit: "artist fees",
    },
    Share {
        name: "Print",
        handle: "Between print and reserve",
        tint: "background:color-mix(in oklab,var(--series-3) 22%,transparent)",
        buys: 2.0,
        single: "printed programme",
        unit: "printed programmes",
    },
    Share {
        name: "Reserve",
        handle: "",
        tint: "background:color-mix(in oklab,var(--series-4) 22%,transparent)",
        buys: 4_000.0,
        single: "month of running costs",
        unit: "months of running costs",
    },
];

fn amount_of(layout: PanelLayout, index: usize) -> f64 {
    let exact = YEARLY * layout.size_of(index) / 100.0;
    (exact / 100.0).round() * 100.0
}

fn money_of(amount: f64) -> String {
    let whole = amount as u32;
    let thousands = whole / 1000;
    let rest = whole % 1000;
    if thousands == 0 {
        return format!("${rest}");
    }
    format!("${thousands},{rest:03}")
}

fn buys_text_of(share: Share, amount: f64) -> String {
    let count = (amount / share.buys).floor();
    if count == 1.0 {
        return format!("1 {}", share.single);
    }
    format!("{count} {}", share.unit)
}

fn percent_text_of(size: f64) -> String {
    let rounded = size.round();
    format!("{rounded}%")
}

#[component]
pub fn Resizable04() -> impl IntoView {
    let layout = use_panels(&PANELS);
    let part = move |(index, share): (usize, Share)| {
        let has_handle = index + 1 < SHARES.len();
        let handle = has_handle.then(|| {
            view! { <ResizableHandle index=index label=share.handle with_grip=true /> }
        });
        view! {
            <ResizablePanel index=index>
                <div class=PART style=share.tint>
                    <span class="truncate text-xs font-medium">{share.name}</span>
                    <span class="truncate text-xs tabular-nums">
                        {move || percent_text_of(layout.size_of(index))}
                    </span>
                </div>
            </ResizablePanel>
            {handle}
        }
    };
    let rows = SHARES.into_iter().enumerate().map(move |(index, share)| {
        let amount = move || amount_of(layout, index);
        view! {
            <div class="flex items-baseline gap-3 text-[13px]">
                <dt class="w-16 shrink-0 font-medium">{share.name}</dt>
                <dd class="text-muted-foreground min-w-0 flex-1 truncate text-xs">
                    {move || buys_text_of(share, amount())}
                </dd>
                <dd class="tabular-nums">{move || money_of(amount())}</dd>
            </div>
        }
    });
    view! {
        <section aria-label="Festival budget" class=CARD>
            <div class="flex items-baseline justify-between gap-3">
                <h3 class="text-sm font-medium">"Split the festival budget"</h3>
                <p class="text-muted-foreground text-xs tabular-nums">
                    {format!("{}, illustrative", money_of(YEARLY))}
                </p>
            </div>
            <div class="bg-foreground/[0.03] h-24 overflow-hidden rounded-lg">
                <ResizableGroup layout=layout>
                    {SHARES.into_iter().enumerate().map(part).collect_view()}
                </ResizableGroup>
            </div>
            <dl class="flex flex-col gap-2">{rows.collect_view()}</dl>
            <SplitActions layout=layout />
        </section>
    }
}

#[component]
fn SplitActions(layout: PanelLayout) -> impl IntoView {
    let saved_sizes = RwSignal::new(Vec::<f64>::new());
    let sizes = move || {
        let sizes = (0..SHARES.len()).map(|index| layout.size_of(index));
        sizes.collect::<Vec<f64>>()
    };
    let is_current = Signal::derive(move || saved_sizes.with(|saved| *saved == sizes()));
    let save = move |_: ev::MouseEvent| saved_sizes.set(sizes());
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <p aria-live="polite" class="text-muted-foreground flex-1 text-xs">
                {move || status_of(is_current.get())}
            </p>
            <Button
                variant=ButtonVariant::Ghost
                on_click=move |_: ev::MouseEvent| layout.reset()
            >
                "Start over"
            </Button>
            <Button disabled=is_current on_click=save>
                "Save this split"
            </Button>
        </div>
    }
}

fn status_of(is_current: bool) -> &'static str {
    if is_current {
        return "This split is saved.";
    }
    "Drag a line to move money from one part to the next."
}
