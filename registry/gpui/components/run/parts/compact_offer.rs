use gpui::ClickEvent;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::format_tokens;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::button::ButtonSize;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::context::{
    Compaction, ContextBudget, ContextLevel, compaction_line_of, free_tokens_of, level_of,
};
use super::use_context_demo::CompactStatus;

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

pub struct CompactOffer {
    key: Key,
    budget: ContextBudget,
    can_compact: bool,
    compact_status: CompactStatus,
    compaction: Option<Compaction>,
    on_compact: EventHandler<()>,
    is_pressed: bool,
}

component!(CompactOffer);

#[allow(dead_code)]
impl CompactOffer {
    #[track_caller]
    pub fn new(budget: ContextBudget, compact_status: CompactStatus) -> Self {
        Self {
            key: Key::here(),
            budget,
            can_compact: false,
            compact_status,
            compaction: None,
            on_compact: Callback::new(|_| {}),
            is_pressed: false,
        }
    }

    pub fn can_compact(mut self, can_compact: bool) -> Self {
        self.can_compact = can_compact;
        self
    }

    pub fn compaction(mut self, compaction: Compaction) -> Self {
        self.compaction = Some(compaction);
        self
    }

    pub fn on_compact(mut self, on_compact: impl Fn(()) + 'static) -> Self {
        self.on_compact = Callback::new(on_compact);
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }
}

impl RenderOnce for CompactOffer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            budget,
            can_compact,
            compact_status,
            compaction,
            on_compact,
            is_pressed,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = rise_presence_of(should_reduce_motion());
        let entries = entries_of(&budget, can_compact, compact_status, compaction);
        let list = use_presence_list(window, cx, &entries, entry_key_of, PresenceMode::PopLayout);
        div()
            .children(list.rows().into_iter().map(|row| {
                OfferRow::new(
                    row.item,
                    row.presence,
                    motion,
                    budget.clone(),
                    compact_status,
                )
                .key(row.key)
                .on_compact({
                    let on_compact = on_compact.clone();
                    move |event| on_compact.call(event)
                })
                .is_pressed(is_pressed)
            }))
            .into_any_element()
    }
}

struct OfferRow {
    key: Key,
    entry: OfferEntry,
    presence: PresenceRow,
    motion: PresenceMotion,
    budget: ContextBudget,
    compact_status: CompactStatus,
    on_compact: EventHandler<()>,
    is_pressed: bool,
}

component!(OfferRow);

impl OfferRow {
    #[track_caller]
    pub fn new(
        entry: OfferEntry,
        presence: PresenceRow,
        motion: PresenceMotion,
        budget: ContextBudget,
        compact_status: CompactStatus,
    ) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            motion,
            budget,
            compact_status,
            on_compact: Callback::new(|_| {}),
            is_pressed: false,
        }
    }

    pub fn on_compact(mut self, on_compact: impl Fn(()) + 'static) -> Self {
        self.on_compact = Callback::new(on_compact);
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }
}

impl RenderOnce for OfferRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            motion,
            budget,
            compact_status,
            on_compact,
            is_pressed,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let OfferEntry::Trace(trace) = entry else {
            let text = offer_text_of(&budget);
            return div()
                .look(cn([Look::new().container(), presence.look()]))
                .child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().warning.opacity(0.1))
                                .flex()
                                .flex_col()
                                .gap_2p5()
                                .rounded(theme().radius_lg)
                                .p_3()
                                .at_container(px(512.0), |look| look.flex_row().items_center()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().warning_foreground)
                                        .min_w_0()
                                        .flex_1()
                                        .text_xs()
                                        .line_height(rems(1.25)),
                                )
                                .child(text),
                        )
                        .child(
                            MorphButton::new()
                                .look(pressed_solid_of(is_pressed))
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .state(morph_state_of(compact_status))
                                .labels(compact_labels())
                                .on_click(move |_: ClickEvent| on_compact.call(())),
                        ),
                )
                .carried(presence)
                .into_any_element();
        };
        let line = compaction_line_of(trace);
        div()
            .look(cn([
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .line_height(rems(1.0)),
                presence.look(),
            ]))
            .child(
                CheckIcon::new().look(
                    Look::new()
                        .text_color(theme().success_foreground)
                        .size_3p5(),
                ),
            )
            .child(line)
            .carried(presence)
            .into_any_element()
    }
}
