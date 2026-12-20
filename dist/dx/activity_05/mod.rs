use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::icons::ArrowUpIcon;
use ndekoui_dioxus::motion::{
    Length, PresenceMode, PresenceMotion, PresenceRow, Target, use_presence_list, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use self::parts::activity_model::{ActivityChange, ActivityField, ChangeValue, changed, set_to};
use self::parts::event_parts::{ActorName, ChangeDetail, verb_of};
use self::parts::glyphs::{PersonAvatar, PriorityId, StatusId};
use self::parts::motion_parts::{ENTER, EXIT, RollingCount};
use self::parts::people::person_of;
use self::parts::time::{NOW, relative_time_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LiveEvent {
    id: &'static str,
    actor_id: &'static str,
    task_key: &'static str,
    at: &'static str,
    change: ActivityChange,
}

const ARRIVAL_EVERY_MS: u64 = 4000;

const MAX_SHOWN: usize = 6;

const FIRST_EVENTS: [LiveEvent; 4] = [
    LiveEvent {
        id: "l1",
        actor_id: "sana",
        task_key: "MOS-217",
        at: "2026-11-05T10:41:00",
        change: changed(
            ActivityField::Status,
            ChangeValue::Status(StatusId::Todo),
            ChangeValue::Status(StatusId::InProgress),
        ),
    },
    LiveEvent {
        id: "l2",
        actor_id: "tomas",
        task_key: "MOS-209",
        at: "2026-11-05T10:30:00",
        change: set_to(ActivityField::Estimate, ChangeValue::Minutes(90)),
    },
    LiveEvent {
        id: "l3",
        actor_id: "leo",
        task_key: "MOS-214",
        at: "2026-11-05T10:18:00",
        change: changed(
            ActivityField::Status,
            ChangeValue::Status(StatusId::InProgress),
            ChangeValue::Status(StatusId::InReview),
        ),
    },
    LiveEvent {
        id: "l4",
        actor_id: "mei",
        task_key: "MOS-201",
        at: "2026-11-05T10:12:00",
        change: set_to(ActivityField::Due, ChangeValue::Day("2026-11-10")),
    },
];

const INCOMING: [LiveEvent; 4] = [
    LiveEvent {
        id: "n1",
        actor_id: "leo",
        task_key: "MOS-214",
        at: NOW,
        change: changed(
            ActivityField::Estimate,
            ChangeValue::Minutes(360),
            ChangeValue::Minutes(420),
        ),
    },
    LiveEvent {
        id: "n2",
        actor_id: "jonah",
        task_key: "MOS-198",
        at: NOW,
        change: changed(
            ActivityField::Status,
            ChangeValue::Status(StatusId::InReview),
            ChangeValue::Status(StatusId::Done),
        ),
    },
    LiveEvent {
        id: "n3",
        actor_id: "mei",
        task_key: "MOS-201",
        at: NOW,
        change: set_to(ActivityField::Label, ChangeValue::Label("reports")),
    },
    LiveEvent {
        id: "n4",
        actor_id: "tomas",
        task_key: "MOS-209",
        at: NOW,
        change: changed(
            ActivityField::Priority,
            ChangeValue::Priority(PriorityId::Medium),
            ChangeValue::Priority(PriorityId::High),
        ),
    },
];

/// The updates that arrived but are not shown yet, newest first, and how
/// many of the incoming ones have arrived.
#[derive(Clone, Debug, Default, PartialEq)]
struct Inbox {
    pending: Vec<LiveEvent>,
    delivered: usize,
}

const PILL: &str = "bg-primary/10 text-primary-ink hover:bg-primary/15 focus-visible:ring-ring/25 dark:bg-primary/20 inline-flex h-7 origin-right cursor-pointer items-center gap-1.5 rounded-full px-3 text-xs font-medium outline-none focus-visible:ring-[3px]";

const SLIDE_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    y: Some(-8.0),
    ..Target::NONE
};

const SLIDE_PRESENCE: PresenceMotion = PresenceMotion {
    initial: SLIDE_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

/// The fade of a row or a pill under reduced motion, and of `Up to date`.
const FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const PILL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    ..Target::NONE
};

const PILL_MOTION: PresenceMotion = PresenceMotion {
    initial: PILL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: PILL_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

fn slide_presence_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    SLIDE_PRESENCE
}

/// The pill that counts the updates scales in; `Up to date` only fades.
fn pill_motion_of(is_pending: bool, should_reduce_motion: bool) -> PresenceMotion {
    if !is_pending {
        return FADE;
    }
    if should_reduce_motion {
        return FADE;
    }
    PILL_MOTION
}

fn received_next(inbox: &Inbox) -> Inbox {
    let Some(next) = INCOMING.get(inbox.delivered) else {
        return inbox.clone();
    };
    let mut pending = vec![*next];
    pending.extend_from_slice(&inbox.pending);
    let delivered = inbox.delivered + 1;
    Inbox { pending, delivered }
}

fn is_exhausted_of(inbox: &Inbox) -> bool {
    inbox.delivered >= INCOMING.len()
}

fn merged_feed(pending: &[LiveEvent], feed: &[LiveEvent]) -> Vec<LiveEvent> {
    let mut merged = pending.to_vec();
    merged.extend_from_slice(feed);
    merged.truncate(MAX_SHOWN);
    merged
}

fn update_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "new update";
    }
    "new updates"
}

/// What the header shows: the pill keeps the count it had while it leaves.
#[derive(Clone, Copy, PartialEq)]
struct Pill {
    pending_count: usize,
}

fn is_pending_pill(pill: &Pill) -> bool {
    pill.pending_count > 0
}

#[component]
fn LiveRow(event: LiveEvent, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            div { class: "flex gap-3 py-2",
                PersonAvatar { person: person_of(event.actor_id) }
                div { class: "min-w-0 flex-1",
                    div { class: "flex items-start justify-between gap-3",
                        p { class: "text-muted-foreground min-w-0 text-[13px] leading-5",
                            ActorName { actor_id: event.actor_id }
                            " "
                            {verb_of(event.change)}
                            " on "
                            span { class: "text-foreground tabular-nums", "{event.task_key}" }
                        }
                        time {
                            datetime: event.at,
                            class: "text-muted-foreground shrink-0 pt-0.5 text-xs tabular-nums",
                            {relative_time_of(event.at)}
                        }
                    }
                    ChangeDetail { change: event.change, class: "mt-1" }
                }
            }
        }
    }
}

/// The pill that reveals the waiting updates, or `Up to date`, each
/// entering and leaving its place.
#[component]
fn PillRow(
    is_pending: bool,
    pill: Pill,
    presence: PresenceRow,
    on_reveal: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = pill_motion_of(is_pending, should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    if !is_pending {
        return rsx! {
            span {
                class: "text-muted-foreground text-xs",
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |mounted| presence.on_mounted(mounted),
                "Up to date"
            }
        };
    }
    let count = pill.pending_count;
    rsx! {
        button {
            r#type: "button",
            onclick: move |_| on_reveal.call(()),
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            class: PILL,
            ArrowUpIcon { class: "size-3.5" }
            RollingCount { value: count }
            {update_word_of(count)}
        }
    }
}

/// A workspace feed that receives updates live: a pill counts the ones
/// waiting, and a click slides them in at the top.
#[component]
pub fn Activity05() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = slide_presence_of(should_reduce_motion());
    let mut feed = use_signal(|| FIRST_EVENTS.to_vec());
    let mut inbox = use_signal(Inbox::default);
    let is_exhausted = use_memo(move || is_exhausted_of(&inbox.read()));
    use_cleanup_effect(move || {
        if is_exhausted() {
            return;
        }
        let receive = move || {
            let next = received_next(&inbox.peek());
            inbox.set(next);
        };
        let timer = start_interval(receive, ARRIVAL_EVERY_MS);
        on_cleanup(move || timer.clear());
    });
    let reveal = move |_: ()| {
        let pending = inbox.peek().pending.clone();
        let merged = merged_feed(&pending, &feed.peek());
        feed.set(merged);
        inbox.with_mut(|current| current.pending.clear());
    };
    let pending_count = inbox.read().pending.len();
    let pill = Pill { pending_count };
    let pill_swap = use_swap(&pill, is_pending_pill);
    let pill_rows = pill_swap.rows();
    let shown = feed();
    let list = use_presence_list(&shown, |event: &LiveEvent| event.id, PresenceMode::Sync);
    let live_rows = list.rows();
    rsx! {
        section { aria_label: "Workspace activity", class: "w-full max-w-md",
            header { class: "flex min-h-7 items-center justify-between gap-3",
                h3 { class: "text-sm font-medium", "Workspace activity" }
                div { aria_live: "polite", class: "flex",
                    for row in pill_rows {
                        PillRow {
                            key: "{row.key}",
                            is_pending: row.key,
                            pill: row.item,
                            presence: row.presence,
                            on_reveal: reveal,
                        }
                    }
                }
            }
            ul { class: "mt-2",
                for row in live_rows {
                    LiveRow {
                        key: "{row.key}",
                        event: row.item,
                        presence: row.presence,
                        motion: row_motion,
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
