use leptos::prelude::*;
use ndekoui_leptos::icons::{BrainIcon, ChevronDownIcon, CompassIcon, FileTextIcon, SearchIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{CallStatus, Timespan, elapsed_of, format_duration};
use crate::components::lib::words::count_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{ActivityKind, ActivitySeed, StepId, seed_of};
use super::session::ActivityRun;

const ROW: &str = "relative flex gap-2.5 pb-3 transition-[opacity,translate] duration-300 ease-(--ease-out-strong) last:pb-0 starting:translate-y-1 starting:opacity-0";

const KIND_TILE: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

const TOGGLE: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex h-8 w-full cursor-pointer items-center gap-2 rounded-lg px-2 text-start text-[13px] outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

/// A person's choice to open or fold the steps, which holds only while the
/// research stays in the state it was made in.
#[derive(Clone, Copy, Debug, PartialEq)]
struct OpenChoice {
    made_while_researching: bool,
    is_open: bool,
}

fn kind_word_of(kind: ActivityKind) -> &'static str {
    match kind {
        ActivityKind::Think => "Think",
        ActivityKind::Search => "Search",
        ActivityKind::Read => "Read",
    }
}

fn kind_tile_of(seed: &'static ActivitySeed) -> AnyView {
    if let Some(brand) = seed.brand {
        let title = seed.product.unwrap_or_default();
        return view! { <BrandTile brand=brand size=BrandTileSize::Lg title=title /> }.into_any();
    }
    let glyph = match seed.kind {
        ActivityKind::Think => view! { <BrainIcon class="size-3.5" /> }.into_any(),
        ActivityKind::Search => view! { <SearchIcon class="size-3.5" /> }.into_any(),
        ActivityKind::Read => view! { <FileTextIcon class="size-3.5" /> }.into_any(),
    };
    view! {
        <span aria-hidden="true" class=KIND_TILE>
            {glyph}
        </span>
    }
    .into_any()
}

fn subline_of(seed: &ActivitySeed, status: CallStatus) -> &'static str {
    if status == CallStatus::Done {
        return seed.done_summary;
    }
    seed.detail
}

fn timespan_of(run: &ActivityRun) -> Timespan {
    Timespan {
        started_at: Some(run.started_at),
        ended_at: run.ended_at,
    }
}

fn headline_of(is_researching: bool, duration: &str) -> String {
    if is_researching {
        return "Researching".to_string();
    }
    format!("Researched in {duration}")
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

/// Open while the agent works, unless the person chose otherwise since.
fn is_open_of(choice: Option<OpenChoice>, is_researching: bool) -> bool {
    let Some(choice) = choice else {
        return is_researching;
    };
    if choice.made_while_researching != is_researching {
        return is_researching;
    }
    choice.is_open
}

fn run_in(runs: &[ActivityRun], id: StepId) -> Option<ActivityRun> {
    let found = runs.iter().find(|run| run.id == id);
    found.copied()
}

fn is_last_in(runs: &[ActivityRun], id: StepId) -> bool {
    let last = runs.last();
    last.is_some_and(|run| run.id == id)
}

/// One step: what it does, its status and duration, and what it found
/// once done. It reads its run live, so a step that ends stays in place.
#[component]
fn ActivityRow(first: ActivityRun, activity: Signal<Vec<ActivityRun>>) -> impl IntoView {
    let id = first.id;
    let seed = seed_of(id);
    let run = Memo::new(move |_| {
        let found = activity.with(|runs| run_in(runs, id));
        found.unwrap_or(first)
    });
    let status = Memo::new(move |_| run.get().status);
    let is_running = Signal::derive(move || status.get() == CallStatus::Running);
    let timespan = Signal::derive(move || timespan_of(&run.get()));
    let is_last = Memo::new(move |_| activity.with(|runs| is_last_in(runs, id)));
    // Keyed by status in React: the line comes back and fades in.
    let subline = move || {
        let current = status.get();
        view! {
            <span class="transition-opacity duration-300 starting:opacity-0">
                {subline_of(seed, current)}
            </span>
        }
    };

    view! {
        <li class=ROW>
            <Show when=move || !is_last.get()>
                <span aria-hidden="true" class="bg-border absolute start-3.5 top-8 bottom-1 w-px"></span>
            </Show>
            {kind_tile_of(seed)}
            <div class="flex min-w-0 flex-1 flex-col">
                <p class="flex h-7 items-center gap-2 text-[13px]">
                    <span class="min-w-0 truncate font-medium">{seed.title}</span>
                    <CallStatusMark status=status />
                    <LiveDuration
                        item=timespan
                        is_running=is_running
                        class="text-muted-foreground ms-auto w-10 shrink-0 text-end text-xs"
                    />
                </p>
                <p class="text-muted-foreground min-h-5 text-xs leading-5">
                    <span class="text-foreground/70">{kind_word_of(seed.kind)}</span>
                    <span aria-hidden="true">" · "</span>
                    {subline}
                </p>
            </div>
        </li>
    }
}

/// Open while the agent works, then folded into one line that says how
/// long the research took.
#[component]
pub fn ActivityTimeline(
    #[prop(into)] activity: Signal<Vec<ActivityRun>>,
    #[prop(into)] is_researching: Signal<bool>,
    #[prop(into)] started_at: Signal<Option<f64>>,
    #[prop(into)] ended_at: Signal<Option<f64>>,
) -> impl IntoView {
    let choice = RwSignal::new(None::<OpenChoice>);
    let panel_id = use_id();
    let span = Signal::derive(move || Timespan {
        started_at: started_at.get(),
        ended_at: ended_at.get(),
    });
    let headline = Signal::derive(move || {
        let end = ended_at.get().unwrap_or_default();
        let elapsed = elapsed_of(span.get(), end);
        let duration = format_duration(elapsed);
        headline_of(is_researching.get(), &duration)
    });
    let is_open = Signal::derive(move || is_open_of(choice.get(), is_researching.get()));
    let expanded = move || is_open.get().to_string();
    let steps = move || {
        let count = activity.with(Vec::len);
        count_of(count, "step", None)
    };
    let chevron_class = Signal::derive(move || cn(&[CHEVRON, chevron_turn_of(is_open.get())]));
    let toggle = move |_| {
        let next = OpenChoice {
            made_while_researching: is_researching.get_untracked(),
            is_open: !is_open.get_untracked(),
        };
        choice.set(Some(next));
    };
    let controls = panel_id.clone();

    view! {
        <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] rounded-xl p-1.5">
            <button
                type="button"
                aria-expanded=expanded
                aria-controls=controls
                on:click=toggle
                class=TOGGLE
            >
                <CompassIcon class="text-muted-foreground size-4 shrink-0" />
                <span class="min-w-0 truncate font-medium">
                    <WordRoll text=headline />
                </span>
                <Show when=move || is_researching.get()>
                    <LiveDuration
                        item=span
                        is_running=true
                        class="text-muted-foreground w-10 text-xs"
                    />
                </Show>
                <span class="text-muted-foreground ms-auto shrink-0 text-xs tabular-nums">
                    {steps}
                </span>
                <ChevronDownIcon class=chevron_class />
            </button>
            <Fold open=is_open id=panel_id>
                <ol aria-label="Research steps" class="flex flex-col px-2 pt-2 pb-1.5">
                    <For each=move || activity.get() key=|run| run.id let:run>
                        <ActivityRow first=run activity=activity />
                    </For>
                </ol>
            </Fold>
        </div>
    }
}
