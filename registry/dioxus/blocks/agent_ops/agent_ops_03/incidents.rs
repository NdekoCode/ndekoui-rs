use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::chip::Chip;

use super::data::{
    Incident, IncidentUpdate, LIVE_INCIDENT, PAST_INCIDENTS, UpdateKind, date_label_of, service_of,
};

const fn kind_word_of(kind: UpdateKind) -> &'static str {
    match kind {
        UpdateKind::Investigating => "Investigating",
        UpdateKind::Identified => "Identified",
        UpdateKind::Monitoring => "Monitoring",
        UpdateKind::Resolved => "Resolved",
    }
}

const fn kind_color_of(kind: UpdateKind) -> &'static str {
    match kind {
        UpdateKind::Investigating | UpdateKind::Identified => "var(--warning)",
        UpdateKind::Monitoring => "var(--info)",
        UpdateKind::Resolved => "var(--success)",
    }
}

fn key_of_update(update: &&'static IncidentUpdate) -> UpdateKind {
    update.kind
}

/// The updates that are out, newest first.
fn newest_first_of(
    incident: &'static Incident,
    updates_out: usize,
) -> Vec<&'static IncidentUpdate> {
    let count = updates_out.min(incident.updates.len());
    let shown = &incident.updates[..count];
    let newest_first = shown.iter().rev();
    newest_first.collect()
}

/// One update of an incident on its timeline. The oldest one ends the line.
#[component]
fn UpdateItem(
    update: &'static IncidentUpdate,
    is_last: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "relative flex gap-3 pb-3",
                if !is_last {
                    span {
                        "aria-hidden": "true",
                        class: "bg-border absolute top-4 bottom-0 left-1 w-px -translate-x-1/2",
                    }
                }
                span {
                    "aria-hidden": "true",
                    class: "bg-foreground/25 mt-1.5 size-2 shrink-0 rounded-full",
                }
                div { class: "flex min-w-0 flex-1 flex-col gap-1",
                    p { class: "flex flex-wrap items-center gap-x-2 gap-y-1",
                        Chip { color: kind_color_of(update.kind), "{kind_word_of(update.kind)}" }
                        span { class: "text-muted-foreground text-xs tabular-nums", "{update.time} UTC" }
                    }
                    p { class: "text-[13px] leading-relaxed", "{update.text}" }
                }
            }
        }
    }
}

/// An incident with the updates that are out, the newest on top.
#[component]
fn IncidentCard(incident: &'static Incident, updates_out: usize) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let service = service_of(incident.service_id);
    let date = date_label_of(incident.day);
    let oldest_kind = incident.updates[0].kind;
    let shown = newest_first_of(incident, updates_out);
    let list = use_presence_list(&shown, key_of_update, PresenceMode::Sync);
    let rows = list.rows();

    rsx! {
        div { class: "flex flex-col gap-3 pb-5",
            div { class: "flex flex-col gap-0.5",
                h3 { class: "text-[13px] font-medium text-pretty", "{incident.title}" }
                p { class: "text-muted-foreground text-xs", "{service.name} · {date}" }
            }
            ol { class: "flex flex-col",
                for row in rows {
                    UpdateItem {
                        key: "{kind_word_of(row.key)}",
                        update: row.item,
                        is_last: row.key == oldest_kind,
                        presence: row.presence,
                        motion: row_motion,
                    }
                }
            }
        }
    }
}

/// The live incident, once it has started, above the past ones.
#[component]
pub fn Incidents(live_updates_out: usize) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let has_live = live_updates_out > 0;
    let live = use_presence(has_live, row_motion);
    // A leaving card keeps the updates it showed, as React keeps the last
    // render of a leaving element.
    let mut kept_out = use_hook(|| CopyValue::new(0_usize));
    if has_live {
        kept_out.set(live_updates_out);
    }
    let shown_out = kept_out.cloned();

    rsx! {
        section { aria_label: "Incidents", class: "flex flex-col gap-3",
            h2 { class: "text-sm font-medium", "Incidents" }
            ul { class: "flex flex-col",
                if live.is_mounted() {
                    li {
                        class: "overflow-hidden",
                        style: live.style(),
                        "data-ndekoui-presence": live.mark(),
                        onmounted: move |event| live.on_mounted(event),
                        IncidentCard { incident: &LIVE_INCIDENT, updates_out: shown_out }
                    }
                }
                for incident in PAST_INCIDENTS.iter() {
                    li { key: "{incident.title}",
                        IncidentCard { incident, updates_out: incident.updates.len() }
                    }
                }
            }
        }
    }
}
