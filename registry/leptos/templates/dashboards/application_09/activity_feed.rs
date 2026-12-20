use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleXIcon, LoaderIcon};
use ndekoui_leptos::motion::{
    PresenceItem, PresenceList, PresenceMode, PresenceMotion, PresenceRow, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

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

/// The entry a row draws now: the latest while its key is in the list, the
/// last one while it leaves.
fn entry_with_key(
    rows: &[PresenceItem<EntryKey, ActivityEntry>],
    key: EntryKey,
) -> Option<ActivityEntry> {
    let mut found = rows.iter().filter(|row| row.key == key);
    let row = found.next()?;
    Some(row.item)
}

fn text_of(view: &EntryView) -> String {
    view.text.clone()
}

fn mark_glyph_of(mark: EntryMark, starts_at_rest: bool) -> AnyView {
    if mark == EntryMark::Running {
        let spinner = view! { <LoaderIcon class="text-muted-foreground size-4 animate-spin" /> };
        return spinner.into_any();
    }
    if mark == EntryMark::Denied {
        let cross = view! { <CircleXIcon class="text-muted-foreground size-4" /> };
        return cross.into_any();
    }
    let check = view! {
        <DrawnCheck
            tone=DrawnCheckTone::Success
            entrance=DrawnCheckEntrance::Draw
            starts_at_rest=starts_at_rest
        />
    };
    check.into_any()
}

fn who_of(agent_id: Option<AgentId>) -> AnyView {
    let Some(agent_id) = agent_id else {
        return view! { <Avatar seed=CURRENT_PERSON.name class="size-7" /> }.into_any();
    };
    let agent = agent_of(agent_id);
    let color = series_color_of(agent.series);
    view! { <MeshTile seed=agent.name color=color size=MeshTileSize::Lg /> }.into_any()
}

/// The two lines of an entry, fading out in place as new ones fade in.
#[component]
fn EntryLines(lines: EntryView, presence: PresenceRow) -> impl IntoView {
    let presence = use_row_presence(presence, Signal::stored(fade_presence()));
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <p class="text-[13px] leading-5 text-pretty">{lines.text}</p>
            <p class="text-muted-foreground text-xs text-pretty">{lines.detail}</p>
        </div>
    }
}

/// A line of the feed: who did it, what, and a mark that swaps as a run
/// ends. A run done when the line first shows has its check drawn at once.
#[component]
fn ActivityRow(#[prop(into)] entry: Signal<ActivityEntry>) -> impl IntoView {
    let entry_view = Memo::new(move |_| entry.with(view_of_entry));
    let who = entry_view.with_untracked(|view| who_of(view.agent_id));
    let lines = Signal::derive(move || vec![entry_view.get()]);
    let line_list = use_presence_list(lines, text_of, PresenceMode::PopLayout);
    let mark = Memo::new(move |_| entry_view.with(|view| view.mark));
    let mark_key = Signal::derive(move || mark.get().value().to_string());
    // Effects run after mount, and never on the server.
    let has_rendered = StoredValue::new(false);
    Effect::new(move |_| has_rendered.set_value(true));
    let mark_glyph = move || {
        let starts_at_rest = !has_rendered.get_value();
        mark_glyph_of(mark.get(), starts_at_rest)
    };
    view! {
        <div class="flex items-start gap-3 px-4 py-2.5">
            {who}
            <div class="relative min-w-0 flex-1">
                <For each=move || line_list.rows() key=|row| row.key.clone() let:row>
                    <EntryLines lines=row.item presence=row.presence />
                </For>
            </div>
            <span class="mt-0.5 flex size-[18px] shrink-0 items-center justify-center">
                <Swap swap_key=mark_key>{mark_glyph}</Swap>
            </span>
        </div>
    }
}

/// A row of the list, sliding open as it arrives and closed as it leaves.
#[component]
fn ActivityItem(
    entry_key: EntryKey,
    first: ActivityEntry,
    list: PresenceList<EntryKey, ActivityEntry>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let entry = Memo::new(move |last: Option<&ActivityEntry>| {
        let rows = list.rows();
        let found = entry_with_key(&rows, entry_key);
        let kept = last.copied();
        let fallback = kept.unwrap_or(first);
        found.unwrap_or(fallback)
    });
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <ActivityRow entry=entry />
        </li>
    }
}

/// What the agents and the person did lately, newest first.
#[component]
pub fn ActivityFeed(#[prop(into)] activity: Signal<Vec<ActivityEntry>>) -> impl IntoView {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let shown = Signal::derive(move || activity.with(|entries| shown_of(entries)));
    let list = use_presence_list(shown, key_of_entry, PresenceMode::Sync);
    view! {
        <section
            aria-labelledby=labelled_by
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col rounded-xl pt-4 pb-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <h2 id=title_id class="px-4 pb-2 text-sm font-medium">
                "Recent activity"
            </h2>
            <ul class="flex flex-col">
                <For each=move || list.rows() key=|row| row.key let:row>
                    <ActivityItem
                        entry_key=row.key
                        first=row.item
                        list=list
                        presence=row.presence
                        motion=row_motion
                    />
                </For>
            </ul>
        </section>
    }
}
