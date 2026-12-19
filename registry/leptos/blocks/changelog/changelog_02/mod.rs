pub mod data;
pub mod entry_row;
pub mod filters;
pub mod groups;
pub mod hash;
pub mod month_nav;
pub mod session;
pub mod use_month_spy;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::motion::{PresenceItem, PresenceMode, use_presence_list};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{ENTRIES, Entry, SECTION, TypeFilter};
use self::entry_row::EntryRow;
use self::filters::TypeFilters;
use self::groups::{MonthGroup, entry_count_of, groups_of};
use self::hash::{link_of, use_linked_entry};
use self::month_nav::MonthNav;
use self::session::{
    COPIED_MS, LOOP_AFTER_MS, LogAction, LogState, initial, month_key_of, reducer, resting, script,
};
use self::use_month_spy::use_month_spy;

/// An entry stops under the sticky month heading instead of behind it.
const HEADING_HEIGHT_PX: f64 = 56.0;

const FRAME: &str = "focus-visible:ring-ring/25 relative min-h-0 flex-1 overflow-y-auto overscroll-contain px-4 outline-none focus-visible:ring-[3px] focus-visible:ring-inset @2xl:px-8";

const HEADING: &str =
    "bg-background sticky top-0 z-10 flex items-baseline gap-2 py-3 text-sm font-semibold";

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
}

fn offset_of(jump_key: &str) -> f64 {
    if jump_key.starts_with("entry-") {
        return HEADING_HEIGHT_PX;
    }
    0.0
}

fn months_key_of(groups: &[MonthGroup]) -> String {
    let ids: Vec<&str> = groups.iter().map(|group| group.id).collect();
    ids.join(",")
}

fn first_id_of(groups: &[MonthGroup]) -> Option<String> {
    let first = groups.first();
    first.map(|group| group.id.to_string())
}

fn line_of(copied_id: Option<&'static str>, shown_count: usize) -> String {
    if copied_id.is_some() {
        return "Link copied".to_string();
    }
    let count = count_of(shown_count, "update", None);
    format!("{count} shown")
}

fn entries_in(groups: &[MonthGroup], month_id: &str) -> Vec<Entry> {
    let group = groups.iter().find(|group| group.id == month_id);
    let entries = group.map(|group| group.entries.clone());
    entries.unwrap_or_default()
}

/// Scrolls the frame to the place `jump_key` names: a month to its top, an entry under the
/// sticky heading.
fn scroll_frame_to(frame_ref: NodeRef<Div>, jump_key: &str, should_reduce_motion: bool) {
    let Some(frame) = frame_ref.get_untracked() else {
        return;
    };
    let selector = format!("[data-anchor=\"{jump_key}\"]");
    let found = frame.query_selector(&selector).ok().flatten();
    let target = found.and_then(|found| found.dyn_into::<HtmlElement>().ok());
    let Some(target) = target else {
        return;
    };
    let target_top = f64::from(target.offset_top());
    let top = target_top - offset_of(jump_key);
    let behavior = scroll_behavior_of(should_reduce_motion);
    let options = ScrollToOptions::new();
    options.set_top(top);
    options.set_behavior(behavior);
    frame.scroll_to_with_scroll_to_options(&options);
}

fn entry_row_of(
    row: PresenceItem<&'static str, Entry>,
    state: Signal<LogState>,
    pressed: Signal<Option<&'static str>>,
    on_toggle: Callback<&'static str>,
    on_copy: Callback<&'static str>,
) -> impl IntoView {
    let entry_id = row.key;
    let is_open = Signal::derive(move || state.with(|state| state.open_ids.contains(&entry_id)));
    let is_copied = Signal::derive(move || state.with(|state| state.copied_id == Some(entry_id)));
    view! {
        <EntryRow
            entry=row.item
            presence=row.presence
            is_open=is_open
            is_copied=is_copied
            pressed=pressed
            on_toggle=on_toggle
            on_copy=on_copy
        />
    }
}

/// A month of the log: its heading stays on top while its entries scroll under it, and its
/// entries fold in and out as the filter changes.
#[component]
fn MonthSection(
    group: MonthGroup,
    groups: Memo<Vec<MonthGroup>>,
    state: Signal<LogState>,
    pressed: Signal<Option<&'static str>>,
    on_toggle: Callback<&'static str>,
    on_copy: Callback<&'static str>,
) -> impl IntoView {
    let month_id = group.id;
    let entries = Memo::new(move |_| groups.with(|groups| entries_in(groups, month_id)));
    let count = move || {
        let length = entries.with(Vec::len);
        count_of(length, "update", None)
    };
    let rows = use_presence_list(entries, |entry: &Entry| entry.id, PresenceMode::Sync);
    let heading_id = format!("{month_id}-heading");
    let labelled_by = heading_id.clone();
    view! {
        <section
            data-month=month_id
            data-anchor=month_key_of(month_id)
            aria-labelledby=labelled_by
        >
            <h3 id=heading_id class=HEADING>
                {group.label}
                <span class="text-muted-foreground text-xs font-normal tabular-nums">{count}</span>
            </h3>
            <ol>
                <For
                    each=move || rows.rows()
                    key=|row| row.key
                    children=move |row| entry_row_of(row, state, pressed, on_toggle, on_copy)
                />
            </ol>
        </section>
    }
}

/// A changelog grouped by month in its own scrolling frame: filters by kind of change, a strip
/// of months that follows the reading and jumps on press, entries that open their details and
/// copy a link to themselves, and an address hash that opens the entry it names.
#[component]
pub fn Changelog02() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let take_over = session.take_over;
    let restart = session.restart;
    let frame_ref = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let linked_from_address = use_linked_entry();
    let filter = Memo::new(move |_| state.with(|state| state.filter));
    let groups = Memo::new(move |_| groups_of(filter.get()));
    let months_key = Memo::new(move |_| groups.with(|groups| months_key_of(groups)));
    let spied_id = use_month_spy(frame_ref, months_key);
    let active_id = Signal::derive(move || {
        let spied = spied_id.get();
        let first_id = groups.with(|groups| first_id_of(groups));
        spied.or(first_id)
    });
    let shown_count = Memo::new(move |_| groups.with(|groups| entry_count_of(groups)));
    let copied_id = Memo::new(move |_| state.with(|state| state.copied_id));
    let jump = Memo::new(move |_| {
        state.with(|state| {
            let jump_key = state.jump_key.clone();
            (jump_key, state.jump_request)
        })
    });
    let message = Signal::derive(move || {
        let line = line_of(copied_id.get(), shown_count.get());
        spoken_unless(is_autoplaying.get(), &line).to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        has_finished && !is_autoplaying.get()
    });

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(id) = linked_from_address.get() else {
            return;
        };
        take_over.run(());
        act.run(LogAction::Linked { id });
    });
    // The frame scrolls once the page has drawn the place it jumps to.
    Effect::new(move |_| {
        let (jump_key, jump_request) = jump.get();
        let is_still = should_reduce_motion.get();
        if jump_request == 0 {
            return;
        }
        let Some(jump_key) = jump_key else {
            return;
        };
        let scroll = move || scroll_frame_to(frame_ref, &jump_key, is_still);
        let handle = request_animation_frame_with_handle(scroll).ok();
        on_cleanup(move || {
            if let Some(handle) = handle {
                handle.cancel();
            }
        });
    });
    Effect::new(move |_| {
        let copied = copied_id.get();
        if copied.is_none() {
            return;
        }
        let timer = start_timeout(move || act.run(LogAction::CopyCleared), COPIED_MS);
        on_cleanup(move || timer.clear());
    });

    let copy_link = Callback::new(move |entry_id: &'static str| {
        let link = link_of(entry_id);
        spawn_local(async move {
            let has_written = write_text(&link).await;
            if !has_written {
                return;
            }
            act.run(LogAction::Copied { id: entry_id });
        });
    });
    // A wheel or a trackpad scrolling the frame is a person reading: the demonstration stops
    // for good.
    let yield_to_wheel = move |_: ev::WheelEvent| {
        if is_autoplaying.get_untracked() {
            take_over.run(());
        }
    };
    let replay = Callback::new(move |()| {
        if let Some(frame) = frame_ref.get_untracked() {
            frame.set_scroll_top(0);
        }
        restart.run(());
    });
    let pick_filter =
        Callback::new(move |filter: TypeFilter| act.run(LogAction::FilterPicked { filter }));
    let jump_to_month = Callback::new(move |month_id: &'static str| {
        let key = month_key_of(month_id);
        act.run(LogAction::Jumped { key });
    });
    let toggle_entry = Callback::new(move |id: &'static str| act.run(LogAction::Toggled { id }));
    let show_all = move |_: ev::MouseEvent| {
        let filter = TypeFilter::All;
        act.run(LogAction::FilterPicked { filter });
    };
    let is_empty = move || groups.with(Vec::is_empty);
    let month_section_of = move |group: MonthGroup| {
        view! {
            <MonthSection
                group=group
                groups=groups
                state=state
                pressed=pressed
                on_toggle=toggle_entry
                on_copy=copy_link
            />
        }
    };

    view! {
        <div
            node_ref=session.node_ref
            class="bg-background text-foreground @container flex h-dvh min-h-[34rem] w-full flex-col"
        >
            <header class="shrink-0 px-4 pt-6 pb-3 @2xl:px-8 @2xl:pt-8">
                <div class="mx-auto flex w-full max-w-3xl flex-col gap-4">
                    <div class="flex items-start justify-between gap-3">
                        <div class="flex flex-col gap-1">
                            <h2 class="text-2xl font-semibold text-balance">{SECTION.title}</h2>
                            <p class="text-muted-foreground text-[13px]">{SECTION.description}</p>
                        </div>
                        <div class="flex shrink-0 items-center gap-2">
                            <ReplayButton is_shown=can_replay on_replay=replay label="Replay" />
                            <Badge variant=BadgeVariant::Secondary>{SECTION.badge}</Badge>
                        </div>
                    </div>
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <TypeFilters filter=filter pressed=pressed on_pick=pick_filter />
                        <MonthNav
                            groups=groups
                            active_id=active_id
                            pressed=pressed
                            on_jump=jump_to_month
                        />
                    </div>
                </div>
            </header>
            <div
                node_ref=frame_ref
                on:wheel=yield_to_wheel
                tabindex="0"
                role="region"
                aria-label="Release notes"
                class=FRAME
            >
                <div class="mx-auto max-w-3xl pb-16">
                    <For each=move || groups.get() key=|group| group.id children=month_section_of />
                    <Show when=is_empty>
                        <div class="flex flex-col items-start gap-3 py-8">
                            <p class="text-muted-foreground text-sm">
                                "No updates of this kind yet, out of " {ENTRIES.len()} " in all."
                            </p>
                            <Button variant=ButtonVariant::Outline on_click=show_all>
                                "Show every update"
                            </Button>
                        </div>
                    </Show>
                </div>
            </div>
            <LiveRegion message=message />
        </div>
    }
}
