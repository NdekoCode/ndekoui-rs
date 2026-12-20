use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, MinusIcon, WandIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::agent_run::{CallStatus, Timespan, elapsed_of, format_duration};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{StepKind, StepSeed, step_seed_of};
use super::session::{StepRun, StepStatus};

const ROW: &str = "relative flex gap-2.5 pb-3 transition-[opacity,translate] duration-300 ease-(--ease-out-strong) last:pb-0 starting:translate-y-1 starting:opacity-0";

const KIND_TILE: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

const TOGGLE: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 -mx-1.5 flex cursor-pointer flex-col rounded-md px-1.5 text-start outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

const DETAILS: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] mt-1.5 flex flex-col gap-1 rounded-lg p-2.5 font-mono text-xs leading-relaxed";

const CLOCK: &str = "text-muted-foreground w-10 shrink-0 text-end text-xs";

fn kind_word_of(kind: StepKind) -> &'static str {
    match kind {
        StepKind::Tool => "Tool",
        StepKind::Skill => "Skill",
    }
}

fn step_tile_of(seed: &'static StepSeed) -> AnyView {
    if let Some(brand) = seed.brand {
        let title = seed.product.unwrap_or_default();
        return view! { <BrandTile brand=brand size=BrandTileSize::Lg title=title /> }.into_any();
    }
    view! {
        <span aria-hidden="true" class=KIND_TILE>
            <WandIcon class="size-3.5" />
        </span>
    }
    .into_any()
}

/// The status mark's look for a step that runs, waits or is done. A
/// skipped step shows a dash in its place.
fn call_status_of(status: StepStatus) -> CallStatus {
    match status {
        StepStatus::Running => CallStatus::Running,
        StepStatus::Waiting => CallStatus::Waiting,
        StepStatus::Done | StepStatus::Skipped => CallStatus::Done,
    }
}

fn timespan_of(run: StepRun) -> Timespan {
    Timespan {
        started_at: Some(run.started_at),
        ended_at: run.ended_at,
    }
}

fn step_clock_of(run: StepRun) -> Option<AnyView> {
    let span = timespan_of(run);
    if run.status == StepStatus::Running {
        let clock = view! { <LiveDuration item=span is_running=true class=CLOCK /> };
        return Some(clock.into_any());
    }
    if run.status != StepStatus::Done {
        return None;
    }
    let end = run.ended_at.unwrap_or_default();
    let elapsed = elapsed_of(span, end);
    let duration = format_duration(elapsed);
    let clock_class = cn(&[CLOCK, "tabular-nums"]);
    let clock = view! { <span class=clock_class>{duration}</span> };
    Some(clock.into_any())
}

fn subline_of(seed: &StepSeed, status: StepStatus) -> &'static str {
    match status {
        StepStatus::Done => seed.done_summary,
        StepStatus::Skipped => "Nothing was sent",
        StepStatus::Running | StepStatus::Waiting => seed.detail,
    }
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

/// One call of the agent: what it does, its status and duration, and what
/// went in and came out once opened. What it produced shows under it.
#[component]
pub fn CallRow(
    #[prop(into)] run: Signal<StepRun>,
    #[prop(into)] is_last: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let details_id = use_id();
    let seed = step_seed_of(run.get_untracked().id);
    let status = Memo::new(move |_| run.get().status);
    let is_skipped = move || status.get() == StepStatus::Skipped;
    let mark_status = Signal::derive(move || call_status_of(status.get()));
    let clock = move || {
        status.track();
        step_clock_of(run.get_untracked())
    };
    let chevron_class = Signal::derive(move || cn(&[CHEVRON, chevron_turn_of(is_open.get())]));
    let expanded = move || is_open.get().to_string();
    // Keyed by status in React: the line comes back and fades in.
    let subline = move || {
        let current = status.get();
        view! {
            <span class="transition-opacity duration-300 starting:opacity-0">
                {subline_of(seed, current)}
            </span>
        }
    };
    let controls = details_id.clone();

    view! {
        <li class=ROW>
            <Show when=move || !is_last.get()>
                <span aria-hidden="true" class="bg-border absolute start-3.5 top-8 bottom-1 w-px"></span>
            </Show>
            {step_tile_of(seed)}
            <div class="flex min-w-0 flex-1 flex-col">
                <button
                    type="button"
                    aria-expanded=expanded
                    aria-controls=controls
                    on:click=move |_| is_open.update(|open| *open = !*open)
                    class=TOGGLE
                >
                    <span class="flex h-7 items-center gap-2 text-[13px]">
                        <span class="min-w-0 truncate font-medium">{seed.title}</span>
                        <Show
                            when=is_skipped
                            fallback=move || view! { <CallStatusMark status=mark_status /> }
                        >
                            <span class="inline-flex size-4 shrink-0 items-center justify-center">
                                <MinusIcon class="text-muted-foreground size-4" />
                                <span class="sr-only">"Not run"</span>
                            </span>
                        </Show>
                        {clock}
                        <ChevronDownIcon class=chevron_class />
                    </span>
                    <span class="text-muted-foreground min-h-5 text-xs leading-5">
                        <span class="text-foreground/70">{kind_word_of(seed.kind)}</span>
                        <span aria-hidden="true">" · "</span>
                        {subline}
                    </span>
                </button>
                <Fold open=is_open id=details_id>
                    <dl class=DETAILS>
                        <div class="flex gap-1.5">
                            <dt class="text-muted-foreground shrink-0">"Input"</dt>
                            <dd class="min-w-0 break-words">{seed.input}</dd>
                        </div>
                        <div class="flex gap-1.5">
                            <dt class="text-muted-foreground shrink-0">"Result"</dt>
                            <dd class="min-w-0 break-words">{seed.output}</dd>
                        </div>
                    </dl>
                </Fold>
                {children()}
            </div>
        </li>
    }
}
