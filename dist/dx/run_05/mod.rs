use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, FileIcon, XIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::use_kept_height::use_kept_height;
use crate::components::agent_run::format_tokens;
use crate::components::demonstration::spoken_unless;
use crate::components::motion_presets::row_presence_of;
use crate::components::chat_motion::Fold;
use crate::components::live_duration::ClockGate;
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;

use self::parts::compact_offer::{CompactOffer, context_announcement_of};
use self::parts::context::{
    Compaction, ContextBudget, ContextItem, ContextPart, ContextPartId, foldable_tokens_of,
    free_tokens_of, level_of, percent_of, reserve_style, share_of, used_tokens_of,
};
use self::parts::context_header::ContextHeader;
use self::parts::token_count::TokenCount;
use self::parts::use_context_demo::{CompactStatus, filling_session, use_context_session};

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

fn painted_segments_of(segments: &[BarSegment]) -> Vec<BarSegment> {
    let mut painted = Vec::new();
    for id in PAINT_ORDER {
        let segment = segments.iter().find(|candidate| candidate.id == id);
        if let Some(segment) = segment {
            painted.push(*segment);
        }
    }
    painted
}

fn filled_segments_of(segments: &[BarSegment]) -> Vec<BarSegment> {
    let filled = segments.iter().filter(|segment| segment.share > 0.0);
    filled.copied().collect()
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

fn part_key_of(part: &ContextPart) -> &'static str {
    part.id.key()
}

fn file_key_of(file: &ContextItem) -> String {
    file.id.clone()
}

#[component]
fn PartDot(fill: &'static str) -> Element {
    rsx! {
        span {
            "aria-hidden": "true",
            class: "size-2 shrink-0 rounded-full",
            style: "background-color:{fill}",
        }
    }
}

/// The parts of the context on one bar, then the reserve, hatched, at its
/// end.
#[component]
fn SegmentBar(budget: ContextBudget, compact_status: CompactStatus) -> Element {
    let used = used_tokens_of(&budget);
    let spoken = spoken_usage_of(&budget);
    let segments = bar_segments_of(&budget, compact_status);
    let painted = painted_segments_of(&segments);
    let filled = filled_segments_of(&segments);
    let reserve_bar_style = reserve_bar_style_of(&budget);
    rsx! {
        div {
            role: "meter",
            "aria-label": "Context used",
            "aria-valuemin": "0",
            "aria-valuemax": number_text(budget.limit),
            "aria-valuenow": number_text(used),
            "aria-valuetext": spoken,
            class: "bg-foreground/[0.05] relative h-3 overflow-hidden rounded-full",
            for segment in painted {
                span {
                    key: "{segment.id.key()}",
                    class: PAINTED_CLASS,
                    style: segment_style_of(segment),
                }
            }
            for segment in filled {
                span {
                    key: "{segment.id.key()}",
                    class: GAP_CLASS,
                    style: gap_style_of(segment),
                    span { class: "bg-card absolute inset-y-0 start-0 w-0.5" }
                }
            }
            span {
                class: "border-card absolute inset-y-0 end-0 border-s-2",
                style: reserve_bar_style,
            }
        }
    }
}

/// A part of the legend: its dot, its name and its tokens.
#[component]
fn PartRow(part: ContextPart) -> Element {
    rsx! {
        div { class: "flex h-8 items-center gap-2.5 px-2 text-[13px]",
            PartDot { fill: part.id.fill() }
            span { class: "min-w-0 flex-1 truncate", "{part.label}" }
            TokenCount { tokens: part.tokens, class: "text-muted-foreground" }
        }
    }
}

/// A file of the context, with the button that takes it out.
#[component]
fn FileRow(file: ContextItem, on_remove: EventHandler<String>) -> Element {
    let remove_label = format!("Remove {} from the context", file.label);
    let file_id = file.id.clone();
    rsx! {
        div { class: "flex h-8 items-center gap-2.5 ps-6 pe-1 text-[13px]",
            FileIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            span { class: "min-w-0 flex-1 truncate font-mono text-xs", "{file.label}" }
            TokenCount { tokens: file.tokens, class: "text-muted-foreground" }
            button {
                r#type: "button",
                "aria-label": remove_label,
                onclick: move |_| on_remove.call(file_id.clone()),
                class: REMOVE_BUTTON,
                XIcon { class: "size-3.5" }
            }
        }
    }
}

/// A file row of the open files part, entering, at rest or leaving.
#[component]
fn FileItem(
    file: ContextItem,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            FileRow { file, on_remove }
        }
    }
}

/// The files part: it opens on the files it holds, each one removable.
#[component]
fn FilesRow(part: ContextPart, on_remove: EventHandler<String>) -> Element {
    let mut is_open = use_signal(|| false);
    let panel_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let list = use_presence_list(&part.items, file_key_of, PresenceMode::Sync);
    let has_files = !part.items.is_empty();
    let file_count = part.items.len();
    let open = is_open();
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(open)]);
    rsx! {
        div {
            button {
                r#type: "button",
                "aria-expanded": "{open}",
                "aria-controls": "{panel_id}",
                onclick: move |_| is_open.set(!open),
                class: FILES_TOGGLE,
                PartDot { fill: ContextPartId::Files.fill() }
                span { class: "min-w-0 flex-1 truncate",
                    "{part.label}"
                    span { class: "text-muted-foreground ms-1.5 tabular-nums", "{file_count}" }
                }
                TokenCount { tokens: part.tokens, class: "text-muted-foreground" }
                ChevronDownIcon { class: chevron_class }
            }
            Fold { open, id: panel_id.clone(),
                ul { "aria-label": "Files in the context",
                    for row in list.rows() {
                        FileItem {
                            key: "{row.key}",
                            file: row.item,
                            presence: row.presence,
                            motion,
                            on_remove,
                        }
                    }
                }
                if !has_files {
                    p { class: "text-muted-foreground ps-6 text-xs leading-8",
                        "No file left in the context"
                    }
                }
            }
        }
    }
}

/// A row of the legend, entering, at rest or leaving.
#[component]
fn LegendItem(
    part: ContextPart,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove_item: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let is_files = part.id == ContextPartId::Files;
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if is_files {
                FilesRow { part, on_remove: on_remove_item }
            } else {
                PartRow { part }
            }
        }
    }
}

/// How full a model context is, its parts on one bar with removable files:
/// near the limit, Compact spreads a summary over the old turns and the bar
/// folds.
#[component]
pub fn ContextWindowBar(
    budget: ContextBudget,
    on_remove_item: EventHandler<String>,
    on_compact: EventHandler<()>,
    compact_status: CompactStatus,
    can_compact: bool,
    compaction: Option<Compaction>,
    is_compact_pressed: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let free = free_tokens_of(&budget);
    let title_id = use_id();
    let list = use_presence_list(&budget.parts, part_key_of, PresenceMode::Sync);
    let reserve_dot = reserve_style();
    rsx! {
        section {
            "aria-labelledby": "{title_id}",
            class: "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            ContextHeader { budget: budget.clone(), title_id: title_id.clone() }
            SegmentBar { budget: budget.clone(), compact_status }
            ul {
                "aria-label": "What fills the context",
                class: "-mx-2 flex flex-col",
                for row in list.rows() {
                    LegendItem {
                        key: "{row.key}",
                        part: row.item,
                        presence: row.presence,
                        motion,
                        on_remove_item,
                    }
                }
                li { class: "flex h-8 items-center gap-2.5 px-2 text-[13px]",
                    span {
                        "aria-hidden": "true",
                        class: "bg-foreground/[0.08] size-2 shrink-0 rounded-full",
                    }
                    span { class: "min-w-0 flex-1 truncate", "Free" }
                    TokenCount { tokens: free, class: "text-muted-foreground" }
                }
                li { class: "flex h-8 items-center gap-2.5 px-2 text-[13px]",
                    span {
                        "aria-hidden": "true",
                        class: "size-2 shrink-0 rounded-full",
                        style: reserve_dot,
                    }
                    span { class: "min-w-0 flex-1 truncate", "Held for the answer" }
                    TokenCount {
                        tokens: budget.reserve,
                        class: "text-muted-foreground",
                    }
                }
            }
            CompactOffer {
                budget: budget.clone(),
                can_compact,
                compact_status,
                compaction,
                on_compact,
                is_pressed: is_compact_pressed,
            }
        }
    }
}

/// How full a model context is, its parts on one bar with removable files:
/// near the limit, Compact spreads a summary over the old turns and the bar
/// folds.
#[component]
pub fn Run05() -> Element {
    let demo = use_context_session(filling_session());
    let session = demo.session;
    let state = demo.state();
    let budget = demo.budget();
    let level = level_of(&budget);
    let announcement = context_announcement_of(level, level.word(), state.compaction);
    let spoken = spoken_unless(session.is_autoplaying(), &announcement).to_string();
    let is_compact_pressed = session.pressed() == Some("compact");
    let kept = use_kept_height();
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[29.5rem] w-full max-w-[26rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                ContextWindowBar {
                    budget,
                    on_remove_item: move |file_id: String| demo.remove_file(file_id),
                    on_compact: move |_: ()| demo.compact(),
                    compact_status: state.compact_status,
                    can_compact: demo.can_compact(),
                    compaction: state.compaction,
                    is_compact_pressed,
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton {
                    is_shown: demo.can_replay(),
                    on_replay: move |_: ()| demo.replay(),
                    label: "Replay the conversation",
                }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
