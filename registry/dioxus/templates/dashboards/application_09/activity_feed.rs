use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleXIcon, LoaderIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::motion_presets::{fade_presence, row_presence_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::activity_view::{EntryMark, EntryView, view_of_entry};
use super::data::{AgentId, CURRENT_PERSON, agent_of};
use super::session::{ActivityEntry, EntryKey};

/// The list keeps its length: a new line arrives at the top and the oldest
/// one leaves.
const SHOWN_ENTRIES: usize = 6;

fn shown_of(activity: &[ActivityEntry]) -> Vec<ActivityEntry> {
    let shown = activity.iter().take(SHOWN_ENTRIES);
    shown.copied().collect()
}

fn key_of_entry(entry: &ActivityEntry) -> EntryKey {
    entry.key()
}

/// A key the page can tell apart from every other row's.
fn key_text_of(key: EntryKey) -> String {
    match key {
        EntryKey::Run(id) => format!("run-{}", id.value()),
        EntryKey::Decision(id) => format!("decision-{}", id.value()),
    }
}

fn text_of(lines: &EntryView) -> String {
    lines.text.clone()
}

fn mark_glyph_of(mark: EntryMark, starts_at_rest: bool) -> Element {
    if mark == EntryMark::Running {
        return rsx! {
            LoaderIcon { class: "text-muted-foreground size-4 animate-spin" }
        };
    }
    if mark == EntryMark::Denied {
        return rsx! {
            CircleXIcon { class: "text-muted-foreground size-4" }
        };
    }
    rsx! {
        DrawnCheck {
            tone: DrawnCheckTone::Success,
            entrance: DrawnCheckEntrance::Draw,
            starts_at_rest,
        }
    }
}

fn who_of(agent_id: Option<AgentId>) -> Element {
    let Some(agent_id) = agent_id else {
        return rsx! {
            Avatar { seed: CURRENT_PERSON.name, class: "size-7" }
        };
    };
    let agent = agent_of(agent_id);
    let color = series_color_of(agent.series);
    rsx! {
        MeshTile { seed: agent.name, color, size: MeshTileSize::Lg }
    }
}

/// The two lines of an entry, fading out in place as new ones fade in.
#[component]
fn EntryLines(lines: EntryView, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            p { class: "text-[13px] leading-5 text-pretty", "{lines.text}" }
            p { class: "text-muted-foreground text-xs text-pretty", "{lines.detail}" }
        }
    }
}

/// A line of the feed: who did it, what, and a mark that swaps as a run
/// ends. A run done when the line first shows has its check drawn at once.
#[component]
fn ActivityRow(entry: ActivityEntry) -> Element {
    let entry_view = view_of_entry(&entry);
    let mark = entry_view.mark;
    let who = who_of(entry_view.agent_id);
    let lines = [entry_view];
    let line_list = use_presence_list(&lines, text_of, PresenceMode::PopLayout);
    let line_rows = line_list.rows();
    let mut has_rendered = use_hook(|| CopyValue::new(false));
    // Effects run once the page has the render, and never on the server.
    use_effect(move || has_rendered.set(true));
    let starts_at_rest = !has_rendered.cloned();
    let mark_glyph = mark_glyph_of(mark, starts_at_rest);
    rsx! {
        div { class: "flex items-start gap-3 px-4 py-2.5",
            {who}
            div { class: "relative min-w-0 flex-1",
                for row in line_rows {
                    EntryLines {
                        key: "{row.key}",
                        lines: row.item,
                        presence: row.presence,
                    }
                }
            }
            span { class: "mt-0.5 flex size-[18px] shrink-0 items-center justify-center",
                Swap { swap_key: mark.value(), {mark_glyph} }
            }
        }
    }
}

/// A row of the list, sliding open as it arrives and closed as it leaves.
#[component]
fn ActivityItem(entry: ActivityEntry, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            ActivityRow { entry }
        }
    }
}

/// What the agents and the person did lately, newest first.
#[component]
pub fn ActivityFeed(activity: Vec<ActivityEntry>) -> Element {
    let title_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let shown = shown_of(&activity);
    let list = use_presence_list(&shown, key_of_entry, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        section {
            "aria-labelledby": "{title_id}",
            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col rounded-xl pt-4 pb-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            h2 { id: "{title_id}", class: "px-4 pb-2 text-sm font-medium", "Recent activity" }
            ul { class: "flex flex-col",
                for row in rows {
                    ActivityItem {
                        key: "{key_text_of(row.key)}",
                        entry: row.item,
                        presence: row.presence,
                        motion: row_motion,
                    }
                }
            }
        }
    }
}
