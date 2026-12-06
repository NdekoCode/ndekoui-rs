use leptos::prelude::*;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::icons::ArrowUpIcon;
use ndekoui_leptos::motion::{
    Length, PresenceMode, PresenceMotion, PresenceRow, Target, use_presence_list, use_row_presence,
    use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use super::parts::activity_model::{ActivityChange, ActivityField, ChangeValue, changed, set_to};
use super::parts::event_parts::{ActorName, ChangeDetail, verb_of};
use super::parts::glyphs::{PersonAvatar, PriorityId, StatusId};
use super::parts::motion_parts::{ENTER, EXIT, RollingCount};
use super::parts::people::person_of;
use super::parts::time::{NOW, relative_time_of};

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

/// The pill keeps the count it showed while it leaves.
fn held_count_of(previous: Option<&usize>, is_current: bool, count: usize) -> usize {
    if is_current {
        return count;
    }
    let Some(previous) = previous else {
        return count;
    };
    *previous
}

#[component]
fn LiveRow(
    event: LiveEvent,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex gap-3 py-2">
                <PersonAvatar person=person_of(event.actor_id) />
                <div class="min-w-0 flex-1">
                    <div class="flex items-start justify-between gap-3">
                        <p class="text-muted-foreground min-w-0 text-[13px] leading-5">
                            <ActorName actor_id=event.actor_id />
                            " "
                            {verb_of(event.change)}
                            " on "
                            <span class="text-foreground tabular-nums">{event.task_key}</span>
                        </p>
                        <time
                            datetime=event.at
                            class="text-muted-foreground shrink-0 pt-0.5 text-xs tabular-nums"
                        >
                            {relative_time_of(event.at)}
                        </time>
                    </div>
                    <ChangeDetail change=event.change class="mt-1" />
                </div>
            </div>
        </li>
    }
}

/// The pill that reveals the waiting updates, or `Up to date`, each
/// entering and leaving its place.
#[component]
fn PillRow(
    is_pending: bool,
    #[prop(into)] pending_count: Signal<usize>,
    #[prop(into)] has_pending: Signal<bool>,
    presence: PresenceRow,
    on_reveal: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || pill_motion_of(is_pending, should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    if !is_pending {
        return view! {
            <span
                class="text-muted-foreground text-xs"
                style=move || presence.style()
                node_ref=presence.node()
            >
                "Up to date"
            </span>
        }
        .into_any();
    }
    let count = Memo::new(move |previous: Option<&usize>| {
        held_count_of(previous, has_pending.get(), pending_count.get())
    });
    let count_value = Signal::from(count);
    let word = move || update_word_of(count.get());
    let reveal = move |_| on_reveal.run(());
    view! {
        <button
            type="button"
            on:click=reveal
            style=move || presence.style()
            node_ref=presence.node()
            class=PILL
        >
            <ArrowUpIcon class="size-3.5" />
            <RollingCount value=count_value />
            {word}
        </button>
    }
    .into_any()
}

/// A workspace feed that receives updates live: a pill counts the ones
/// waiting, and a click slides them in at the top.
#[component]
pub fn Activity05() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || slide_presence_of(should_reduce_motion.get()));
    let feed = RwSignal::new(FIRST_EVENTS.to_vec());
    let inbox = RwSignal::new(Inbox::default());
    let is_exhausted = Memo::new(move |_| inbox.with(is_exhausted_of));
    let pending_count = Signal::derive(move || inbox.with(|inbox| inbox.pending.len()));
    let has_pending = Signal::derive(move || pending_count.get() > 0);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if is_exhausted.get() {
            return;
        }
        let receive = move || inbox.update(|current| *current = received_next(current));
        let timer = start_interval(receive, ARRIVAL_EVERY_MS);
        on_cleanup(move || timer.clear());
    });
    let reveal = Callback::new(move |_: ()| {
        let pending = inbox.with_untracked(|inbox| inbox.pending.clone());
        feed.update(|current| *current = merged_feed(&pending, current));
        inbox.update(|current| current.pending.clear());
    });
    let pill = use_swap(has_pending, |shown: &bool| *shown);
    let rows = use_presence_list(feed, |event: &LiveEvent| event.id, PresenceMode::Sync);
    view! {
        <section aria-label="Workspace activity" class="w-full max-w-md">
            <header class="flex min-h-7 items-center justify-between gap-3">
                <h3 class="text-sm font-medium">"Workspace activity"</h3>
                <div aria-live="polite" class="flex">
                    <For each=move || pill.rows() key=|row| row.key let:row>
                        <PillRow
                            is_pending=row.key
                            pending_count=pending_count
                            has_pending=has_pending
                            presence=row.presence
                            on_reveal=reveal
                        />
                    </For>
                </div>
            </header>
            <ul class="mt-2">
                <For each=move || rows.rows() key=|row| row.key let:row>
                    <LiveRow event=row.item presence=row.presence motion=row_motion />
                </For>
            </ul>
        </section>
    }
}
