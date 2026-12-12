use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::CheckIcon;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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
    #[prop(into)] budget: Signal<ContextBudget>,
    #[prop(into)] can_compact: Signal<bool>,
    #[prop(into)] compact_status: Signal<CompactStatus>,
    #[prop(into)] compaction: Signal<Option<Compaction>>,
    #[prop(into)] on_compact: Callback<()>,
    /// Shows Compact held down, for a demonstration that presses it.
    #[prop(into, optional)]
    is_pressed: Signal<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let entries = Signal::derive(move || {
        let can = can_compact.get();
        let status = compact_status.get();
        let done = compaction.get();
        budget.with(|budget| entries_of(budget, can, status, done))
    });
    let list = use_presence_list(entries, entry_key_of, PresenceMode::PopLayout);
    view! {
        <For each=move || list.rows() key=|row| row.key let:row>
            <OfferRow
                entry=row.item
                presence=row.presence
                motion=motion
                budget=budget
                compact_status=compact_status
                on_compact=on_compact
                is_pressed=is_pressed
            />
        </For>
    }
}

/// The offer or the trace, entering, at rest or leaving.
#[component]
fn OfferRow(
    entry: OfferEntry,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    budget: Signal<ContextBudget>,
    compact_status: Signal<CompactStatus>,
    on_compact: Callback<()>,
    is_pressed: Signal<bool>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let OfferEntry::Trace(trace) = entry else {
        let text = move || budget.with(offer_text_of);
        let state = Signal::derive(move || morph_state_of(compact_status.get()));
        let button_class = Signal::derive(move || pressed_solid_of(is_pressed.get()).to_string());
        return view! {
            <div class="@container" style=move || presence.style() node_ref=presence.node()>
                <div class="bg-warning/10 flex flex-col gap-2.5 rounded-lg p-3 @lg:flex-row @lg:items-center">
                    <p class="text-warning-foreground min-w-0 flex-1 text-xs leading-5">{text}</p>
                    <MorphButton
                        r#type="button"
                        size=ButtonSize::Sm
                        state=state
                        labels=compact_labels()
                        on_click=move |_: ev::MouseEvent| on_compact.run(())
                        class=button_class
                    />
                </div>
            </div>
        }
        .into_any();
    };
    let line = compaction_line_of(trace);
    view! {
        <p
            class="text-muted-foreground flex items-center gap-2 text-xs"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <CheckIcon class="text-success-foreground size-3.5" />
            {line}
        </p>
    }
    .into_any()
}
