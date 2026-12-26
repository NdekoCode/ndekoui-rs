use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BotIcon, BrainIcon, Icon, IconProps, PlugIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::switch::Switch;

use super::parts::looks::{BAR, CARD, FACT_NAME, FACT_VALUE, ms_text_of};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Agent,
    Model,
    Tool,
}

struct Step {
    name: &'static str,
    kind: Kind,
    parent: Option<usize>,
    time: u32,
    tokens: u32,
    has_failed: bool,
    received: &'static str,
    returned: &'static str,
}

const STEPS: [Step; 8] = [
    Step {
        name: "Plan the week of deliveries",
        kind: Kind::Agent,
        parent: None,
        time: 18_400,
        tokens: 9_640,
        has_failed: false,
        received: "Plan next week for one van. Nobody waits after nine.",
        returned: "Five routes, 41 stops, one customer moved to Tuesday.",
    },
    Step {
        name: "Read the request",
        kind: Kind::Model,
        parent: Some(0),
        time: 2_100,
        tokens: 1_180,
        has_failed: false,
        received: "The request and the list of tools.",
        returned: "Look up the orders first, then the roads.",
    },
    Step {
        name: "List the orders",
        kind: Kind::Tool,
        parent: Some(0),
        time: 640,
        tokens: 0,
        has_failed: false,
        received: "{ \"from\": \"Monday\", \"to\": \"Friday\" }",
        returned: "41 orders for 23 customers.",
    },
    Step {
        name: "Draw the routes",
        kind: Kind::Agent,
        parent: Some(0),
        time: 11_900,
        tokens: 6_320,
        has_failed: false,
        received: "41 orders, one van, 60 loaves at most per trip.",
        returned: "Five routes, the longest takes 96 minutes.",
    },
    Step {
        name: "Measure the roads",
        kind: Kind::Tool,
        parent: Some(3),
        time: 3_000,
        tokens: 0,
        has_failed: true,
        received: "{ \"stops\": 41 }",
        returned: "Too many stops in one call, the limit is 25.",
    },
    Step {
        name: "Measure the roads in two halves",
        kind: Kind::Tool,
        parent: Some(3),
        time: 2_600,
        tokens: 0,
        has_failed: false,
        received: "{ \"stops\": 21 }, { \"stops\": 20 }",
        returned: "820 distances.",
    },
    Step {
        name: "Order the stops",
        kind: Kind::Model,
        parent: Some(3),
        time: 5_700,
        tokens: 6_320,
        has_failed: false,
        received: "820 distances and the opening hours.",
        returned: "Pinecrest School moves to Tuesday, the rest fits.",
    },
    Step {
        name: "Write the summary",
        kind: Kind::Model,
        parent: Some(0),
        time: 3_200,
        tokens: 2_140,
        has_failed: false,
        received: "Five routes and one change.",
        returned: "Five routes, 41 stops, one customer moved to Tuesday.",
    },
];

const ROW: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/40 aria-[current=true]:bg-foreground/[0.06] flex min-h-9 w-full cursor-pointer items-center gap-2.5 rounded-md px-2 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const ICON_BOX: &str =
    "flex size-6 shrink-0 items-center justify-center rounded-md [&_svg]:size-3.5";

const TEXT_BOX: &str =
    "bg-foreground/[0.04] rounded-lg p-3 text-[13px] text-pretty wrap-break-word";

fn icon_of(kind: Kind) -> Icon {
    match kind {
        Kind::Agent => BotIcon,
        Kind::Model => BrainIcon,
        Kind::Tool => PlugIcon,
    }
}

fn kind_name_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Agent => "Agent",
        Kind::Model => "Model",
        Kind::Tool => "Tool",
    }
}

fn icon_class_of(step: &Step) -> &'static str {
    if step.has_failed {
        return "bg-destructive/10 text-destructive-ink";
    }
    match step.kind {
        Kind::Agent => "bg-primary/12 text-primary-ink",
        Kind::Model => "bg-info/10 text-info-foreground",
        Kind::Tool => "bg-foreground/[0.06] text-muted-foreground",
    }
}

fn depth_of(index: usize) -> usize {
    match STEPS[index].parent {
        Some(parent) => 1 + depth_of(parent),
        None => 0,
    }
}

fn guides_of(index: usize) -> std::ops::Range<usize> {
    0..depth_of(index)
}

fn visible_steps(only_tools: bool) -> Vec<usize> {
    let indexes = 0..STEPS.len();
    indexes
        .filter(|index| !only_tools || STEPS[*index].kind == Kind::Tool)
        .collect()
}

fn tokens_text_of(tokens: u32) -> String {
    if tokens == 0 {
        return "None".to_string();
    }
    let thousands = tokens / 1000;
    let rest = tokens % 1000;
    if thousands == 0 {
        return rest.to_string();
    }
    format!("{thousands},{rest:03}")
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("true")
}

#[component]
pub fn Trace02() -> impl IntoView {
    let lit = RwSignal::new(4_usize);
    let only_tools = RwSignal::new(false);
    view! {
        <section aria-label="Agent run" class=cn(&[CARD, "max-w-4xl"])>
            <header class=BAR>
                <h3 class="text-sm font-medium">"Agent run"</h3>
                <Badge variant=BadgeVariant::Success>"Finished"</Badge>
                <p class="text-muted-foreground text-xs tabular-nums">
                    "18.40 s, 9,640 tokens, illustrative"
                </p>
                <label class="ml-auto flex cursor-pointer items-center gap-2 text-xs">
                    "Tools only"
                    <Switch
                        checked=Signal::derive(move || *only_tools.read())
                        on_checked_change=move |next: bool| only_tools.set(next)
                    />
                </label>
            </header>
            <div class="grid md:min-h-96 md:grid-cols-[1fr_18rem]">
                <ol aria-label="Steps" class="flex min-w-0 flex-col gap-px p-2">
                    <For
                        each=move || visible_steps(*only_tools.read())
                        key=|index| *index
                        let:index
                    >
                        <li>
                            <button
                                type="button"
                                aria-current=move || current_of(*lit.read() == index)
                                class=ROW
                                on:click=move |_| lit.set(index)
                            >
                                <Show when=move || !*only_tools.read()>
                                    <For each=move || guides_of(index) key=|guide| *guide let:_guide>
                                        <span
                                            aria-hidden="true"
                                            class="border-border ml-3 h-9 w-1.5 shrink-0 border-l"
                                        ></span>
                                    </For>
                                </Show>
                                <span
                                    aria-hidden="true"
                                    class=cn(&[ICON_BOX, icon_class_of(&STEPS[index])])
                                >
                                    {(icon_of(STEPS[index].kind))(IconProps::builder().build())}
                                </span>
                                <span class="min-w-0 flex-1 truncate">{STEPS[index].name}</span>
                                <Show when=move || STEPS[index].has_failed>
                                    <Badge variant=BadgeVariant::Destructive>"Failed"</Badge>
                                </Show>
                                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                                    {ms_text_of(STEPS[index].time)}
                                </span>
                            </button>
                        </li>
                    </For>
                </ol>
                <For each=move || [*lit.read()] key=|index| *index let:index>
                    <aside
                        aria-label="Step"
                        class="hairline-t border-border flex flex-col gap-4 p-4 transition-opacity duration-150 starting:opacity-0 md:hairline-l md:border-t-0"
                        aria-live="polite"
                    >
                        <div class="flex flex-col">
                            <p class="text-muted-foreground text-xs">
                                {kind_name_of(STEPS[index].kind)}
                            </p>
                            <h4 class="text-sm font-medium text-balance">{STEPS[index].name}</h4>
                        </div>
                        <dl class="grid grid-cols-2 gap-3">
                            <div>
                                <dt class=FACT_NAME>"Time"</dt>
                                <dd class=FACT_VALUE>{ms_text_of(STEPS[index].time)}</dd>
                            </div>
                            <div>
                                <dt class=FACT_NAME>"Tokens"</dt>
                                <dd class=FACT_VALUE>{tokens_text_of(STEPS[index].tokens)}</dd>
                            </div>
                        </dl>
                        <div class="flex flex-col gap-1.5">
                            <div class="flex h-6 items-center justify-between">
                                <p class=FACT_NAME>"Received"</p>
                                <CopyButton
                                    text=STEPS[index].received
                                    label="Copy what it received"
                                />
                            </div>
                            <p class=TEXT_BOX>{STEPS[index].received}</p>
                        </div>
                        <div class="flex flex-col gap-1.5">
                            <p class=FACT_NAME>"Returned"</p>
                            <p class=cn(&[TEXT_BOX, result_class_of(STEPS[index].has_failed)])>
                                {STEPS[index].returned}
                            </p>
                        </div>
                    </aside>
                </For>
            </div>
        </section>
    }
}

fn result_class_of(has_failed: bool) -> &'static str {
    if has_failed {
        return "bg-destructive/10 text-destructive-ink";
    }
    ""
}
