pub mod data;
pub mod member_row;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::UsersIcon;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};

use self::data::{GROUPS, Group, SECTION};
use self::member_row::MemberRow;

const FIRST_SHOWN_ID: &str = "ben";

const SECOND_SHOWN_ID: &str = "rosa";

const READ_MS: f64 = 3600.0;

/// The open rows: `None` until someone opens one, so all closed while the
/// demonstration plays and one open under reduced motion.
type OpenIds = Option<Vec<&'static str>>;

fn open_ids_of(state: &OpenIds, should_reduce_motion: bool) -> Vec<&'static str> {
    if let Some(ids) = state {
        return ids.clone();
    }
    if should_reduce_motion {
        return vec![FIRST_SHOWN_ID];
    }
    Vec::new()
}

fn with_toggled(ids: &[&'static str], id: &'static str, is_open: bool) -> Vec<&'static str> {
    let others = ids.iter().filter(|candidate| **candidate != id);
    let mut others: Vec<&'static str> = others.copied().collect();
    if is_open {
        others.push(id);
    }
    others
}

fn people_word_of(count: usize) -> String {
    if count == 1 {
        return "1 person".to_string();
    }
    format!("{count} people")
}

/// One team: its name, how many people it holds and their rows.
#[component]
fn TeamGroup(
    group: &'static Group,
    open_ids: Vec<&'static str>,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<&'static str>,
) -> Element {
    let heading_id = use_id();
    let count = people_word_of(group.members.len());
    rsx! {
        section { aria_labelledby: "{heading_id}", class: "flex flex-col gap-2",
            h3 {
                id: "{heading_id}",
                class: "flex items-baseline gap-2 px-3 text-[13px] font-medium",
                "{group.name}"
                span { class: "text-muted-foreground text-xs font-normal tabular-nums",
                    "{count}"
                }
            }
            ul { class: "flex flex-col gap-1",
                for member in group.members.iter() {
                    MemberRow {
                        key: "{member.id}",
                        member,
                        is_open: open_ids.contains(&member.id),
                        is_pressed: pressed == Some(member.id),
                        on_toggle,
                    }
                }
            }
        }
    }
}

/// The team as named groups of rows, each opening in place onto a bio. A
/// demonstration opens two rows in turn until the first press.
#[component]
pub fn TeamSections02() -> Element {
    let mut state = use_signal(|| None::<Vec<&'static str>>);
    let (pressed, press) = use_press::<&'static str>();
    let should_reduce_motion = use_prefers_reduced_motion();
    let open_ids = use_memo(move || {
        let is_still = should_reduce_motion();
        state.with(|state| open_ids_of(state, is_still))
    });
    let mut set_open = move |id: &'static str, is_open: bool| {
        let next = open_ids.with_peek(|ids| with_toggled(ids, id, is_open));
        state.set(Some(next));
    };
    let mut toggle = move |id: &'static str| {
        let is_open = open_ids.with_peek(|ids| ids.contains(&id));
        set_open(id, !is_open);
    };
    let press_lead = PRESS_LEAD_MS as f64;
    let steps = vec![
        AutoplayStep::new(2200.0, move || press.call(FIRST_SHOWN_ID)),
        AutoplayStep::new(press_lead, move || set_open(FIRST_SHOWN_ID, true)),
        AutoplayStep::new(READ_MS, move || press.call(FIRST_SHOWN_ID)),
        AutoplayStep::new(press_lead, move || set_open(FIRST_SHOWN_ID, false)),
        AutoplayStep::new(1200.0, move || press.call(SECOND_SHOWN_ID)),
        AutoplayStep::new(press_lead, move || set_open(SECOND_SHOWN_ID, true)),
        AutoplayStep::new(READ_MS, move || press.call(SECOND_SHOWN_ID)),
        AutoplayStep::new(press_lead, move || set_open(SECOND_SHOWN_ID, false)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2400.0)
        .on_reset(move || state.set(None));
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let shown_ids = open_ids();
    let pressed_id = pressed();
    rsx! {
        section {
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "@container min-h-[56rem]",
            div { class: "mx-auto grid max-w-6xl gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @4xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] @4xl:gap-16 @5xl:px-8",
                header { class: "flex max-w-xl flex-col gap-3 self-start",
                    p { class: "text-primary-ink flex items-center gap-1.5 text-[13px] font-medium",
                        UsersIcon { class: "size-4" }
                        "{SECTION.label}"
                    }
                    h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                        "{SECTION.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty", "{SECTION.lead}" }
                }
                div { class: "flex flex-col gap-8",
                    for group in GROUPS.iter() {
                        TeamGroup {
                            key: "{group.id}",
                            group,
                            open_ids: shown_ids.clone(),
                            pressed: pressed_id,
                            on_toggle: move |id: &'static str| toggle(id),
                        }
                    }
                }
            }
        }
    }
}
