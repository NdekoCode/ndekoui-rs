use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::hold;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};

use super::data::{COMMITMENTS, Commitment, NEW_COMMITMENT};
use super::use_resting_state::use_resting_state;

#[derive(Clone, Debug, PartialEq)]
struct NotesState {
    has_new: bool,
    done_ids: Vec<&'static str>,
}

const PROMISE_TEXT: &str = "min-w-0 flex-1 truncate text-[13px] transition-colors duration-200";

const DONE_TEXT: &str = "text-muted-foreground line-through";

const CARD: &str = "bg-card hairline-ring ring-border flex w-full max-w-sm flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04),0_12px_32px_-16px_rgb(0_0_0/0.12)]";

const NEW_AFTER_MS: f64 = 1500.0;

const QUOTE_AFTER_MS: f64 = 1700.0;

const CONTRACT_AFTER_MS: f64 = 1500.0;

const HOLD_MS: f64 = 3400.0;

const LOOP_AFTER_MS: f64 = 1200.0;

fn first() -> NotesState {
    NotesState {
        has_new: false,
        done_ids: Vec::new(),
    }
}

fn with_new() -> NotesState {
    NotesState {
        has_new: true,
        ..first()
    }
}

fn resting() -> NotesState {
    NotesState {
        has_new: true,
        done_ids: vec!["quote", "contract"],
    }
}

fn list_of(state: &NotesState) -> Vec<Commitment> {
    let mut list = Vec::new();
    if state.has_new {
        list.push(NEW_COMMITMENT);
    }
    list.extend(COMMITMENTS);
    list
}

fn is_done_in(state: &NotesState, id: &str) -> bool {
    state.done_ids.contains(&id)
}

fn toggled(state: &NotesState, id: &'static str) -> NotesState {
    let mut done_ids = state.done_ids.clone();
    if is_done_in(state, id) {
        done_ids.retain(|done_id| *done_id != id);
        return NotesState {
            done_ids,
            ..state.clone()
        };
    }
    done_ids.push(id);
    NotesState {
        done_ids,
        ..state.clone()
    }
}

fn open_count_of(state: &NotesState) -> usize {
    let list = list_of(state);
    let open = list.iter().filter(|item| !is_done_in(state, item.id));
    open.count()
}

fn text_class_of(is_done: bool) -> String {
    if is_done {
        return cn(&[PROMISE_TEXT, DONE_TEXT]);
    }
    PROMISE_TEXT.to_string()
}

#[component]
fn PromiseRow(item: Commitment, is_done: bool, on_toggle: EventHandler<()>) -> Element {
    let label = format!("Mark \"{}\" as done", item.text);
    let is_checked = is_done.to_string();
    let text_class = text_class_of(is_done);

    rsx! {
        div { class: "flex items-center gap-3 px-2.5 py-2.5",
            button {
                r#type: "button",
                role: "checkbox",
                aria_checked: is_checked,
                aria_label: label,
                onclick: move |_| on_toggle.call(()),
                class: "focus-visible:ring-ring relative flex size-5 shrink-0 items-center justify-center rounded-full outline-none focus-visible:ring-2 focus-visible:ring-offset-2",
                span {
                    aria_hidden: "true",
                    class: "hairline-ring ring-foreground/25 absolute size-[18px] rounded-full",
                }
                if is_done {
                    DrawnCheck { tone: DrawnCheckTone::Success, class: "absolute" }
                }
            }
            span { class: text_class, "{item.text}" }
            Badge {
                variant: BadgeVariant::Secondary,
                class: "text-muted-foreground",
                "{item.due}"
            }
        }
    }
}

/// One promise of the list, entering, at rest or leaving.
#[component]
fn PromiseItem(
    item: Commitment,
    presence: PresenceRow,
    motion: PresenceMotion,
    state: Signal<NotesState>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let id = item.id;
    let is_done = is_done_in(&state.read(), id);
    let mut target = state;
    let toggle = move |_: ()| target.with_mut(|current| *current = toggled(current, id));

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            PromiseRow { item, is_done, on_toggle: toggle }
        }
    }
}

/// The promises of the week: a new one lands on the list, and the done ones
/// tick off.
#[component]
pub fn NotesDemo() -> Element {
    let mut state = use_signal(first);
    let should_reduce_motion = use_prefers_reduced_motion();
    let steps = vec![
        AutoplayStep::new(NEW_AFTER_MS, move || state.set(with_new())),
        AutoplayStep::new(QUOTE_AFTER_MS, move || {
            state.with_mut(|current| *current = toggled(current, "quote"));
        }),
        AutoplayStep::new(CONTRACT_AFTER_MS, move || {
            state.with_mut(|current| *current = toggled(current, "contract"));
        }),
        AutoplayStep::new(HOLD_MS, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || state.set(first()));
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    use_resting_state(should_reduce_motion, resting(), state);
    let motion = row_presence_of(should_reduce_motion());
    let list = list_of(&state.read());
    let open_count = open_count_of(&state.read());
    let open_value = open_count as f64;
    let presence_list = use_presence_list(&list, |item: &Commitment| item.id, PresenceMode::Sync);
    let rows = presence_list.rows();

    rsx! {
        div {
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: CARD,
            div { class: "flex items-center justify-between gap-3 px-1 pt-1",
                p { class: "text-muted-foreground text-xs font-medium", "Promises this week" }
                p {
                    aria_live: "polite",
                    class: "text-muted-foreground flex items-center gap-1 text-xs",
                    MotionNumber {
                        value: open_value,
                        class: "text-foreground font-medium",
                    }
                    "open"
                }
            }
            ul { class: "bg-foreground/[0.04] flex flex-col rounded-lg",
                for row in rows {
                    PromiseItem {
                        key: "{row.key}",
                        item: row.item,
                        presence: row.presence,
                        motion,
                        state,
                    }
                }
            }
        }
    }
}
