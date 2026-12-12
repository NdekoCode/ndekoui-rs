use dioxus::prelude::*;
use ndekoui_dioxus::icons::CheckIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::agent_run::format_tokens;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::button::ButtonSize;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::context::{
    Compaction, ContextBudget, ContextLevel, compaction_line_of, free_tokens_of, level_of,
};
use super::use_context_demo::CompactStatus;

/// What the offer row shows: Compact on offer, or the line a compaction
/// left.
#[derive(Clone, Copy, Debug, PartialEq)]
enum OfferEntry {
    Offer,
    Trace(Compaction),
}

fn entry_key_of(entry: &OfferEntry) -> &'static str {
    match entry {
        OfferEntry::Offer => "offer",
        OfferEntry::Trace(_) => "trace",
    }
}

fn compact_labels() -> MorphLabels {
    MorphLabels::new("Compact", "Compacting", "Compacted")
}

fn morph_state_of(status: CompactStatus) -> MorphState {
    if status == CompactStatus::Compacting {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn is_offer_shown(level: ContextLevel, can_compact: bool, status: CompactStatus) -> bool {
    let is_compact_soon = level == ContextLevel::Compact;
    let is_compacting = status == CompactStatus::Compacting;
    let is_available = can_compact || is_compacting;
    is_compact_soon && is_available
}

fn entries_of(
    budget: &ContextBudget,
    can_compact: bool,
    status: CompactStatus,
    compaction: Option<Compaction>,
) -> Vec<OfferEntry> {
    let level = level_of(budget);
    let is_offered = is_offer_shown(level, can_compact, status);
    if is_offered {
        return vec![OfferEntry::Offer];
    }
    let Some(compaction) = compaction else {
        return Vec::new();
    };
    vec![OfferEntry::Trace(compaction)]
}

fn offer_text_of(budget: &ContextBudget) -> String {
    let free = free_tokens_of(budget);
    let free_text = format_tokens(free);
    format!(
        "{free_text} tokens left before the reserve. Fold the older turns into a summary to keep going."
    )
}

/// What a screen reader hears of a context: how full it is, and the
/// compaction once one landed.
pub fn context_announcement_of(
    level: ContextLevel,
    level_word: &str,
    compaction: Option<Compaction>,
) -> String {
    if let Some(compaction) = compaction {
        let line = compaction_line_of(compaction);
        return format!("{line}. Context: {level_word}");
    }
    if level == ContextLevel::Compact {
        return format!("Context: {level_word}. Compact is available");
    }
    format!("Context: {level_word}")
}

/// Near the limit, Compact on offer with the tokens left; once a compaction
/// landed, the line it left. One rises in as the other leaves.
#[component]
pub fn CompactOffer(
    budget: ContextBudget,
    can_compact: bool,
    compact_status: CompactStatus,
    compaction: Option<Compaction>,
    on_compact: EventHandler<()>,
    /// Shows Compact held down, for a demonstration that presses it.
    #[props(default)]
    is_pressed: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = rise_presence_of(should_reduce_motion());
    let entries = entries_of(&budget, can_compact, compact_status, compaction);
    let list = use_presence_list(&entries, entry_key_of, PresenceMode::PopLayout);
    rsx! {
        for row in list.rows() {
            OfferRow {
                key: "{row.key}",
                entry: row.item,
                presence: row.presence,
                motion,
                budget: budget.clone(),
                compact_status,
                on_compact,
                is_pressed,
            }
        }
    }
}

/// The offer or the trace, entering, at rest or leaving.
#[component]
fn OfferRow(
    entry: OfferEntry,
    presence: PresenceRow,
    motion: PresenceMotion,
    budget: ContextBudget,
    compact_status: CompactStatus,
    on_compact: EventHandler<()>,
    is_pressed: bool,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let OfferEntry::Trace(trace) = entry else {
        let text = offer_text_of(&budget);
        return rsx! {
            div {
                class: "@container",
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                div { class: "bg-warning/10 flex flex-col gap-2.5 rounded-lg p-3 @lg:flex-row @lg:items-center",
                    p { class: "text-warning-foreground min-w-0 flex-1 text-xs leading-5",
                        "{text}"
                    }
                    MorphButton {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        state: morph_state_of(compact_status),
                        labels: compact_labels(),
                        onclick: move |_: MouseEvent| on_compact.call(()),
                        class: pressed_solid_of(is_pressed),
                    }
                }
            }
        };
    };
    let line = compaction_line_of(trace);
    rsx! {
        p {
            class: "text-muted-foreground flex items-center gap-2 text-xs",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            CheckIcon { class: "text-success-foreground size-3.5" }
            "{line}"
        }
    }
}
