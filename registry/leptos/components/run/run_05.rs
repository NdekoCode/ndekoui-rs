use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, FileIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::progress::number_text;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::agent_run::format_tokens;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::compact_offer::{CompactOffer, context_announcement_of};
use super::parts::context::{
    Compaction, ContextBudget, ContextItem, ContextPart, ContextPartId, foldable_tokens_of,
    free_tokens_of, level_of, percent_of, reserve_style, share_of, used_tokens_of,
};
use super::parts::context_header::ContextHeader;
use super::parts::token_count::TokenCount;
use super::parts::use_context_demo::{CompactStatus, filling_session, use_context_session};

/// A part's place on the bar.
#[derive(Clone, Copy, Debug, PartialEq)]
struct BarSegment {
    id: ContextPartId,
    /// Where the segment starts on the bar, from 0 to 1.
    start: f64,
    /// How much of the bar is its own, from 0 to 1.
    share: f64,
}

/// The order of the parts along the bar. The summary sits where the turns
/// it replaces were.
const BAR_ORDER: [ContextPartId; 5] = [
    ContextPartId::System,
    ContextPartId::Tools,
    ContextPartId::Files,
    ContextPartId::Summary,
    ContextPartId::Conversation,
];

/// The summary is drawn last, over the conversation, so it can cover the
/// turns it is folding.
const PAINT_ORDER: [ContextPartId; 5] = [
    ContextPartId::System,
    ContextPartId::Tools,
    ContextPartId::Files,
    ContextPartId::Conversation,
    ContextPartId::Summary,
];

const PAINTED_CLASS: &str = "absolute inset-0 origin-left transition-transform duration-500 ease-(--ease-out-strong) motion-reduce:transition-none";

const GAP_CLASS: &str = "absolute inset-0 transition-transform duration-500 ease-(--ease-out-strong) motion-reduce:transition-none";

const FILES_TOGGLE: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex h-8 w-full cursor-pointer items-center gap-2.5 rounded-md px-2 text-start text-[13px] outline-none focus-visible:ring-[3px]";

const REMOVE_BUTTON: &str = "text-muted-foreground hover:text-foreground hover:bg-foreground/5 focus-visible:ring-ring/25 inline-flex size-6 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px] active:scale-[0.97]";

const CHEVRON: &str = "text-muted-foreground size-4 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn tokens_of_part(budget: &ContextBudget, id: ContextPartId) -> f64 {
    let part = budget.parts.iter().find(|candidate| candidate.id == id);
    part.map_or(0.0, |part| part.tokens)
}

fn segments_of(budget: &ContextBudget) -> Vec<BarSegment> {
    let mut segments = Vec::new();
    let mut start = 0.0;
    for id in BAR_ORDER {
        let tokens = tokens_of_part(budget, id);
        let share = share_of(tokens, budget);
        segments.push(BarSegment { id, start, share });
        start += share;
    }
    segments
}

/// While the context is compacted, the summary spreads over the turns it
/// folds. When the compaction lands it shrinks to its own size and the
/// turns that stay slide against it: the bar folds.
fn with_folding(segments: Vec<BarSegment>, folding_share: f64) -> Vec<BarSegment> {
    let folded = segments.into_iter().map(|segment| {
        if segment.id != ContextPartId::Summary {
            return segment;
        }
        BarSegment {
            share: segment.share + folding_share,
            ..segment
        }
    });
    folded.collect()
}

fn folding_share_of(budget: &ContextBudget, compact_status: CompactStatus) -> f64 {
    if compact_status != CompactStatus::Compacting {
        return 0.0;
    }
    let folding = foldable_tokens_of(budget);
    share_of(folding, budget)
}

fn bar_segments_of(budget: &ContextBudget, compact_status: CompactStatus) -> Vec<BarSegment> {
    let folding_share = folding_share_of(budget, compact_status);
    let laid_out = segments_of(budget);
    with_folding(laid_out, folding_share)
}

fn segment_in(segments: &[BarSegment], id: ContextPartId) -> Option<BarSegment> {
    let found = segments.iter().find(|segment| segment.id == id);
    found.copied()
}

/// A segment is the whole bar, moved to its start and scaled to its share:
/// no width to lay out.
fn segment_style_of(segment: BarSegment) -> String {
    let offset = segment.start * 100.0;
    let offset_text = number_text(offset);
    let share_text = number_text(segment.share);
    let fill = segment.id.fill();
    format!("background-color:{fill};transform:translateX({offset_text}%) scaleX({share_text})")
}

/// A gap after a segment: a mark of the surface behind the bar, moved to
/// where the segment ends.
fn gap_style_of(segment: BarSegment) -> String {
    let end = segment.start + segment.share;
    let offset = end * 100.0;
    let offset_text = number_text(offset);
    format!("transform:translateX({offset_text}%)")
}

fn filled_ids_of(segments: &[BarSegment]) -> Vec<ContextPartId> {
    let filled = segments.iter().filter(|segment| segment.share > 0.0);
    let ids = filled.map(|segment| segment.id);
    ids.collect()
}

fn spoken_usage_of(budget: &ContextBudget) -> String {
    let used = used_tokens_of(budget);
    let level = level_of(budget);
    let used_text = format_tokens(used);
    let limit_text = format_tokens(budget.limit);
    let word = level.word();
    format!("{used_text} of {limit_text} tokens used, {word}")
}

fn reserve_bar_style_of(budget: &ContextBudget) -> String {
    let percent = percent_of(budget.reserve, budget);
    let percent_text = number_text(percent);
    let look = reserve_style();
    format!("{look};width:{percent_text}%")
}

fn part_in(budget: &ContextBudget, id: ContextPartId) -> Option<ContextPart> {
    let found = budget.parts.iter().find(|part| part.id == id);
    found.cloned()
}

fn part_key_of(part: &ContextPart) -> ContextPartId {
    part.id
}

fn file_key_of(file: &ContextItem) -> String {
    file.id.clone()
}

#[component]
fn PartDot(fill: &'static str) -> impl IntoView {
    let style = format!("background-color:{fill}");
    view! { <span aria-hidden="true" class="size-2 shrink-0 rounded-full" style=style></span> }
}

/// The parts of the context on one bar, then the reserve, hatched, at its
/// end.
#[component]
fn SegmentBar(
    budget: Signal<ContextBudget>,
    compact_status: Signal<CompactStatus>,
) -> impl IntoView {
    let segments = Memo::new(move |_| {
        let status = compact_status.get();
        budget.with(|budget| bar_segments_of(budget, status))
    });
    let value_max = move || budget.with(|budget| number_text(budget.limit));
    let value_now = move || budget.with(|budget| number_text(used_tokens_of(budget)));
    let spoken = move || budget.with(spoken_usage_of);
    let reserve_bar_style = move || budget.with(reserve_bar_style_of);
    let painted = move || {
        let spans = PAINT_ORDER.iter().map(|id| {
            let id = *id;
            let style = move || {
                let segment = segments.with(|all| segment_in(all, id));
                segment.map(segment_style_of)
            };
            view! { <span class=PAINTED_CLASS style=style></span> }
        });
        spans.collect_view()
    };
    let filled_ids = move || segments.with(|all| filled_ids_of(all));
    view! {
        <div
            role="meter"
            aria-label="Context used"
            aria-valuemin="0"
            aria-valuemax=value_max
            aria-valuenow=value_now
            aria-valuetext=spoken
            class="bg-foreground/[0.05] relative h-3 overflow-hidden rounded-full"
        >
            {painted}
            <For each=filled_ids key=|id| *id let:id>
                <span
                    class=GAP_CLASS
                    style=move || {
                        let segment = segments.with(|all| segment_in(all, id));
                        segment.map(gap_style_of)
                    }
                >
                    <span class="bg-card absolute inset-y-0 start-0 w-0.5"></span>
                </span>
            </For>
            <span class="border-card absolute inset-y-0 end-0 border-s-2" style=reserve_bar_style></span>
        </div>
    }
}

/// A part of the legend: its dot, its name and its tokens.
#[component]
fn PartRow(part: Signal<ContextPart>, id: ContextPartId) -> impl IntoView {
    let label = move || part.with(|part| part.label);
    let tokens = Signal::derive(move || part.with(|part| part.tokens));
    view! {
        <div class="flex h-8 items-center gap-2.5 px-2 text-[13px]">
            <PartDot fill=id.fill() />
            <span class="min-w-0 flex-1 truncate">{label}</span>
            <TokenCount tokens=tokens class="text-muted-foreground" />
        </div>
    }
}

/// A file of the context, with the button that takes it out.
#[component]
fn FileRow(file: ContextItem, on_remove: Callback<String>) -> impl IntoView {
    let remove_label = format!("Remove {} from the context", file.label);
    let file_id = file.id.clone();
    view! {
        <div class="flex h-8 items-center gap-2.5 ps-6 pe-1 text-[13px]">
            <FileIcon class="text-muted-foreground size-3.5 shrink-0" />
            <span class="min-w-0 flex-1 truncate font-mono text-xs">{file.label}</span>
            <TokenCount tokens=file.tokens class="text-muted-foreground" />
            <button
                type="button"
                aria-label=remove_label
                on:click=move |_| on_remove.run(file_id.clone())
                class=REMOVE_BUTTON
            >
                <XIcon class="size-3.5" />
            </button>
        </div>
    }
}

/// A file row of the open files part, entering, at rest or leaving.
#[component]
fn FileItem(
    file: ContextItem,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <FileRow file=file on_remove=on_remove />
        </li>
    }
}

/// The files part: it opens on the files it holds, each one removable.
#[component]
fn FilesRow(part: Signal<ContextPart>, on_remove: Callback<String>) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let panel_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let files = Signal::derive(move || part.with(|part| part.items.clone()));
    let list = use_presence_list(files, file_key_of, PresenceMode::Sync);
    let has_no_files = move || files.with(Vec::is_empty);
    let label = move || part.with(|part| part.label);
    let file_count = move || files.with(Vec::len);
    let tokens = Signal::derive(move || part.with(|part| part.tokens));
    let expanded = move || is_open.get().to_string();
    let chevron_class = Signal::derive(move || {
        let turn = chevron_turn_of(is_open.get());
        cn(&[CHEVRON, turn])
    });
    let controls = panel_id.clone();
    view! {
        <div>
            <button
                type="button"
                aria-expanded=expanded
                aria-controls=controls
                on:click=move |_| is_open.update(|open| *open = !*open)
                class=FILES_TOGGLE
            >
                <PartDot fill=ContextPartId::Files.fill() />
                <span class="min-w-0 flex-1 truncate">
                    {label}
                    <span class="text-muted-foreground ms-1.5 tabular-nums">{file_count}</span>
                </span>
                <TokenCount tokens=tokens class="text-muted-foreground" />
                <ChevronDownIcon class=chevron_class />
            </button>
            <Fold open=is_open id=panel_id>
                <ul aria-label="Files in the context">
                    <For each=move || list.rows() key=|row| row.key.clone() let:row>
                        <FileItem file=row.item presence=row.presence motion=motion on_remove=on_remove />
                    </For>
                </ul>
                <Show when=has_no_files>
                    <p class="text-muted-foreground ps-6 text-xs leading-8">
                        "No file left in the context"
                    </p>
                </Show>
            </Fold>
        </div>
    }
}

/// A row of the legend, entering, at rest or leaving. It follows its part
/// in the budget, and keeps the last one while it leaves.
#[component]
fn LegendItem(
    part: ContextPart,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    budget: Signal<ContextBudget>,
    on_remove_item: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = part.id;
    let last = StoredValue::new(part);
    let current = Signal::derive(move || {
        let found = budget.with(|budget| part_in(budget, id));
        found.unwrap_or_else(|| last.get_value())
    });
    let row = move || {
        if id == ContextPartId::Files {
            return view! { <FilesRow part=current on_remove=on_remove_item /> }.into_any();
        }
        view! { <PartRow part=current id=id /> }.into_any()
    };
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            {row}
        </li>
    }
}

/// How full a model context is, its parts on one bar with removable files:
/// near the limit, Compact spreads a summary over the old turns and the bar
/// folds.
#[component]
pub fn ContextWindowBar(
    budget: Signal<ContextBudget>,
    on_remove_item: Callback<String>,
    on_compact: Callback<()>,
    compact_status: Signal<CompactStatus>,
    can_compact: Signal<bool>,
    compaction: Signal<Option<Compaction>>,
    is_compact_pressed: Signal<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let free = Signal::derive(move || budget.with(free_tokens_of));
    let reserve = Signal::derive(move || budget.with(|budget| budget.reserve));
    let title_id = use_id();
    let parts = Signal::derive(move || budget.with(|budget| budget.parts.clone()));
    let list = use_presence_list(parts, part_key_of, PresenceMode::Sync);
    let labelled_by = title_id.clone();
    let reserve_dot = reserve_style();
    view! {
        <section
            aria-labelledby=labelled_by
            class="bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <ContextHeader budget=budget title_id=title_id />
            <SegmentBar budget=budget compact_status=compact_status />
            <ul aria-label="What fills the context" class="-mx-2 flex flex-col">
                <For each=move || list.rows() key=|row| row.key let:row>
                    <LegendItem
                        part=row.item
                        presence=row.presence
                        motion=motion
                        budget=budget
                        on_remove_item=on_remove_item
                    />
                </For>
                <li class="flex h-8 items-center gap-2.5 px-2 text-[13px]">
                    <span aria-hidden="true" class="bg-foreground/[0.08] size-2 shrink-0 rounded-full"></span>
                    <span class="min-w-0 flex-1 truncate">"Free"</span>
                    <TokenCount tokens=free class="text-muted-foreground" />
                </li>
                <li class="flex h-8 items-center gap-2.5 px-2 text-[13px]">
                    <span aria-hidden="true" class="size-2 shrink-0 rounded-full" style=reserve_dot></span>
                    <span class="min-w-0 flex-1 truncate">"Held for the answer"</span>
                    <TokenCount tokens=reserve class="text-muted-foreground" />
                </li>
            </ul>
            <CompactOffer
                budget=budget
                can_compact=can_compact
                compact_status=compact_status
                compaction=compaction
                on_compact=on_compact
                is_pressed=is_compact_pressed
            />
        </section>
    }
}

/// How full a model context is, its parts on one bar with removable files:
/// near the limit, Compact spreads a summary over the old turns and the bar
/// folds.
#[component]
pub fn Run05() -> impl IntoView {
    let demo = use_context_session(filling_session());
    let session = demo.session;
    let budget = Signal::from(demo.budget);
    let is_autoplaying = session.is_autoplaying;
    let pressed = session.pressed;
    let can_replay = Signal::derive(move || demo.can_replay());
    let compaction = Signal::derive(move || demo.compaction());
    let compact_status = Signal::derive(move || demo.compact_status());
    let can_compact = Signal::from(demo.can_compact);
    let is_compact_pressed = Signal::derive(move || pressed.get() == Some("compact"));
    let spoken = Signal::derive(move || {
        let level = budget.with(level_of);
        let announcement = context_announcement_of(level, level.word(), compaction.get());
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let remove_file = Callback::new(move |file_id: String| demo.remove_file(file_id));
    let compact = Callback::new(move |()| demo.compact());
    let replay = Callback::new(move |()| demo.replay());
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[29.5rem] w-full max-w-[26rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <ContextWindowBar
                    budget=budget
                    on_remove_item=remove_file
                    on_compact=compact
                    compact_status=compact_status
                    can_compact=can_compact
                    compaction=compaction
                    is_compact_pressed=is_compact_pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=replay label="Replay the conversation" />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}
