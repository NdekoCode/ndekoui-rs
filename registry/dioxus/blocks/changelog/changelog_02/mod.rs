pub mod data;
pub mod entry_row;
pub mod filters;
pub mod groups;
pub mod hash;
pub mod month_nav;
pub mod session;
pub mod use_month_spy;

use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::motion::{PresenceMode, use_presence_list};
use ndekoui_dioxus::use_prefers_reduced_motion;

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
    COPIED_MS, LOOP_AFTER_MS, LogAction, initial, month_key_of, reducer, resting, script,
};
use self::use_month_spy::use_month_spy;

/// An entry stops under the sticky month heading instead of behind it.
const HEADING_HEIGHT_PX: f64 = 56.0;

const FRAME: &str = "focus-visible:ring-ring/25 relative min-h-0 flex-1 overflow-y-auto overscroll-contain px-4 outline-none focus-visible:ring-[3px] focus-visible:ring-inset @2xl:px-8";

const HEADING: &str =
    "bg-background sticky top-0 z-10 flex items-baseline gap-2 py-3 text-sm font-semibold";

/// Scrolls the block's frame to the place it receives, once the page shows it: the block's
/// autoplay mark, the `data-anchor` of the place, the space left above it and the behaviour.
const SCROLL_FRAME_TO: &str = r#"
const [mark, jumpKey, offset, behavior] = await dioxus.recv();
requestAnimationFrame(() => {
  const frame = document.querySelector(`[data-ndekoui-autoplay="${mark}"] > [role="region"]`);
  const target = frame?.querySelector(`[data-anchor="${jumpKey}"]`);
  if (!frame || !target) {
    return;
  }
  const top = target.offsetTop - offset;
  frame.scrollTo({ top, behavior });
});
"#;

/// Brings the block's frame, found by the autoplay mark it receives, back to its top.
const SCROLL_FRAME_TOP: &str = r#"
const mark = await dioxus.recv();
const frame = document.querySelector(`[data-ndekoui-autoplay="${mark}"] > [role="region"]`);
frame?.scrollTo({ top: 0 });
"#;

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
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

/// Scrolls the frame to the place `jump_key` names: a month to its top, an entry under the
/// sticky heading.
fn scroll_frame_to(mark: String, jump_key: String, should_reduce_motion: bool) {
    let offset = offset_of(&jump_key);
    let behavior = scroll_behavior_of(should_reduce_motion);
    let script = document::eval(SCROLL_FRAME_TO);
    let _ = script.send((mark, jump_key, offset, behavior));
}

/// A month of the log: its heading stays on top while its entries scroll under it, and its
/// entries fold in and out as the filter changes.
#[component]
fn MonthSection(
    group: MonthGroup,
    open_ids: Vec<&'static str>,
    copied_id: Option<&'static str>,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<&'static str>,
    on_copy: EventHandler<&'static str>,
) -> Element {
    let list = use_presence_list(&group.entries, |entry: &Entry| entry.id, PresenceMode::Sync);
    let rows = list.rows();
    let heading_id = format!("{}-heading", group.id);
    let month_key = month_key_of(group.id);
    let count = count_of(group.entries.len(), "update", None);
    rsx! {
        section {
            "data-month": group.id,
            "data-anchor": "{month_key}",
            aria_labelledby: "{heading_id}",
            h3 { id: "{heading_id}", class: HEADING,
                "{group.label}"
                span { class: "text-muted-foreground text-xs font-normal tabular-nums",
                    "{count}"
                }
            }
            ol {
                for row in rows {
                    EntryRow {
                        key: "{row.key}",
                        entry: row.item,
                        presence: row.presence,
                        is_open: open_ids.contains(&row.key),
                        is_copied: copied_id == Some(row.key),
                        pressed,
                        on_toggle,
                        on_copy,
                    }
                }
            }
        }
    }
}

/// A changelog grouped by month in its own scrolling frame: filters by kind of change, a strip
/// of months that follows the reading and jumps on press, entries that open their details and
/// copy a link to themselves, and an address hash that opens the entry it names.
#[component]
pub fn Changelog02() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let should_reduce_motion = use_prefers_reduced_motion();
    let linked_from_address = use_linked_entry();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let mark = session.mark();
    let groups = groups_of(state.filter);
    let months_key = months_key_of(&groups);
    let spied_id = use_month_spy(mark.clone(), months_key);
    let first_id = first_id_of(&groups);
    let active_id = spied_id.or(first_id);
    let shown_count = entry_count_of(&groups);
    let copied_id = state.copied_id;
    let line = line_of(copied_id, shown_count);
    let message = spoken_unless(is_autoplaying, &line).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let is_empty = groups.is_empty();
    let copied_memo = use_memo(move || session.state().copied_id);

    // Effects run once the page has the render, and never on the server.
    let follow_link = use_reactive((&linked_from_address,), move |(linked,)| {
        let Some(id) = linked else {
            return;
        };
        session.take_over();
        session.act(LogAction::Linked { id });
    });
    use_effect(follow_link);
    let is_still = should_reduce_motion();
    let jump = use_reactive(
        (&state.jump_key, &state.jump_request, &is_still, &mark),
        move |(jump_key, jump_request, is_still, mark)| {
            if jump_request == 0 {
                return;
            }
            let Some(jump_key) = jump_key else {
                return;
            };
            let Some(mark) = mark else {
                return;
            };
            scroll_frame_to(mark, jump_key, is_still);
        },
    );
    use_effect(jump);
    use_cleanup_effect(move || {
        let copied = copied_memo();
        if copied.is_none() {
            return;
        }
        let timer = start_timeout(move || session.act(LogAction::CopyCleared), COPIED_MS);
        on_cleanup(move || timer.clear());
    });

    let copy_link = move |entry_id: &'static str| {
        spawn(async move {
            let Some(link) = link_of(entry_id).await else {
                return;
            };
            let has_written = write_text(link).await;
            if !has_written {
                return;
            }
            session.act(LogAction::Copied { id: entry_id });
        });
    };
    // A wheel or a trackpad scrolling the frame is a person reading: the demonstration stops
    // for good.
    let yield_to_wheel = move |_: WheelEvent| {
        if is_autoplaying {
            session.take_over();
        }
    };
    let replay_mark = mark.clone();
    let replay = move |_| {
        if let Some(mark) = replay_mark.clone() {
            let script = document::eval(SCROLL_FRAME_TOP);
            let _ = script.send(mark);
        }
        session.restart();
    };
    let show_all = move |_| {
        let filter = TypeFilter::All;
        session.act(LogAction::FilterPicked { filter });
    };

    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            onmounted: move |event| session.on_mounted(event),
            class: "bg-background text-foreground @container flex h-dvh min-h-[34rem] w-full flex-col",
            header { class: "shrink-0 px-4 pt-6 pb-3 @2xl:px-8 @2xl:pt-8",
                div { class: "mx-auto flex w-full max-w-3xl flex-col gap-4",
                    div { class: "flex items-start justify-between gap-3",
                        div { class: "flex flex-col gap-1",
                            h2 { class: "text-2xl font-semibold text-balance", "{SECTION.title}" }
                            p { class: "text-muted-foreground text-[13px]", "{SECTION.description}" }
                        }
                        div { class: "flex shrink-0 items-center gap-2",
                            ReplayButton {
                                is_shown: can_replay,
                                on_replay: replay,
                                label: "Replay",
                            }
                            Badge { variant: BadgeVariant::Secondary, "{SECTION.badge}" }
                        }
                    }
                    div { class: "flex flex-wrap items-center justify-between gap-3",
                        TypeFilters {
                            filter: state.filter,
                            pressed,
                            on_pick: move |filter: TypeFilter| session.act(LogAction::FilterPicked { filter }),
                        }
                        MonthNav {
                            groups: groups.clone(),
                            active_id,
                            pressed,
                            on_jump: move |month_id: &'static str| {
                                let key = month_key_of(month_id);
                                session.act(LogAction::Jumped { key });
                            },
                            mark,
                        }
                    }
                }
            }
            div {
                onwheel: yield_to_wheel,
                tabindex: "0",
                role: "region",
                aria_label: "Release notes",
                class: FRAME,
                div { class: "mx-auto max-w-3xl pb-16",
                    for group in groups.iter() {
                        MonthSection {
                            key: "{group.id}",
                            group: group.clone(),
                            open_ids: state.open_ids.clone(),
                            copied_id,
                            pressed,
                            on_toggle: move |id: &'static str| session.act(LogAction::Toggled { id }),
                            on_copy: copy_link,
                        }
                    }
                    if is_empty {
                        div { class: "flex flex-col items-start gap-3 py-8",
                            p { class: "text-muted-foreground text-sm",
                                "No updates of this kind yet, out of {ENTRIES.len()} in all."
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                onclick: show_all,
                                "Show every update"
                            }
                        }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
