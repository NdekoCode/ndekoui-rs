use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowUpIcon;
use ndekoui_gpui::motion::{
    Length, PresenceMode, PresenceMotion, PresenceRow, Target, use_presence_list, use_row_presence,
    use_swap,
};
use ndekoui_gpui::prelude::*;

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

#[derive(Clone, Debug, Default, PartialEq)]
struct Inbox {
    pending: Vec<LiveEvent>,
    delivered: usize,
}

fn pill_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .flex()
        .h_7()
        .origin(1.0, 0.5)
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .px_3()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.bg(theme().primary.opacity(0.15)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| look.bg(theme().primary.opacity(0.2)))
}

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

#[derive(Clone, Copy, PartialEq)]
struct Pill {
    pending_count: usize,
}

fn is_pending_pill(pill: &Pill) -> bool {
    pill.pending_count > 0
}

struct LiveRow {
    key: Key,
    event: LiveEvent,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LiveRow);

impl LiveRow {
    #[track_caller]
    pub fn new(event: LiveEvent, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            event,
            presence,
            motion,
        }
    }
}

impl RenderOnce for LiveRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            event,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().gap_3().py_2())
                    .child(PersonAvatar::new(person_of(event.actor_id)))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().items_start().justify_between().gap_3(),
                                    )
                                    .child(
                                        html::inline()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .min_w_0()
                                                    .text_size(px(13.0))
                                                    .line_height(rems(1.25)),
                                            )
                                            .child(ActorName::new().actor_id(event.actor_id))
                                            .child(" ")
                                            .child(verb_of(event.change))
                                            .child(" on ")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().foreground)
                                                            .tabular(),
                                                    )
                                                    .child(event.task_key),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex_shrink_0()
                                                    .pt_0p5()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(relative_time_of(event.at)),
                                    ),
                            )
                            .child(ChangeDetail::new(event.change).look(Look::new().mt_1())),
                    ),
            )
            .carried(presence)
    }
}

struct PillRow {
    key: Key,
    is_pending: bool,
    pill: Pill,
    presence: PresenceRow,
    on_reveal: EventHandler<()>,
}

component!(PillRow);

impl PillRow {
    #[track_caller]
    pub fn new(pill: Pill, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            is_pending: false,
            pill,
            presence,
            on_reveal: Callback::new(|_| {}),
        }
    }

    pub fn is_pending(mut self, is_pending: bool) -> Self {
        self.is_pending = is_pending;
        self
    }

    pub fn on_reveal(mut self, on_reveal: impl Fn(()) + 'static) -> Self {
        self.on_reveal = Callback::new(on_reveal);
        self
    }
}

impl RenderOnce for PillRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_pending,
            pill,
            presence,
            on_reveal,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = pill_motion_of(is_pending, should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        if !is_pending {
            return div()
                .look(cn([
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                    presence.look(),
                ]))
                .child("Up to date")
                .carried(presence)
                .into_any_element();
        }
        let count = pill.pending_count;
        html::button()
            .look(cn([presence.look(), pill_look()]))
            .on_click(move |_| on_reveal.call(()))
            .child(ArrowUpIcon::new().look(Look::new().size_3p5()))
            .child(RollingCount::new().value(count))
            .child(update_word_of(count))
            .carried(presence)
            .into_any_element()
    }
}

pub struct Activity05 {
    key: Key,
}

component!(Activity05);
ndekoui_gpui::default_new!(Activity05);

#[allow(dead_code)]
impl Activity05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Activity05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = slide_presence_of(should_reduce_motion());
        let feed = use_signal(window, cx, || FIRST_EVENTS.to_vec());
        let inbox = use_signal(window, cx, Inbox::default);
        let is_exhausted = use_memo(window, cx, {
            let inbox = inbox.clone();
            move || is_exhausted_of(&inbox.read())
        });
        use_cleanup_effect(window, cx, {
            let inbox = inbox.clone();
            move || {
                if is_exhausted() {
                    return;
                }
                let receive = {
                    let inbox = inbox.clone();
                    move || {
                        let next = received_next(&inbox.peek());
                        inbox.set(next);
                    }
                };
                let timer = start_interval(receive, ARRIVAL_EVERY_MS);
                on_cleanup(move || timer.clear());
            }
        });
        let reveal = {
            let feed = feed.clone();
            let inbox = inbox.clone();
            move |_: ()| {
                let pending = inbox.peek().pending.clone();
                let merged = merged_feed(&pending, &feed.peek());
                feed.set(merged);
                inbox.with_mut(|current| current.pending.clear());
            }
        };
        let pending_count = inbox.read().pending.len();
        let pill = Pill { pending_count };
        let pill_swap = use_swap(window, cx, &pill, is_pending_pill);
        let pill_rows = pill_swap.rows();
        let shown = feed();
        let list = use_presence_list(
            window,
            cx,
            &shown,
            |event: &LiveEvent| event.id,
            PresenceMode::Sync,
        );
        let live_rows = list.rows();
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Workspace activity")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_7()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Workspace activity"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex())
                            .children(pill_rows.into_iter().map(|row| {
                                PillRow::new(row.item, row.presence)
                                    .key(row.key.to_string())
                                    .is_pending(row.key)
                                    .on_reveal(reveal)
                            })),
                    ),
            )
            .child(
                div().look(Look::new().mt_2()).role(Role::List).children(
                    live_rows
                        .into_iter()
                        .map(|row| LiveRow::new(row.item, row.presence, row_motion).key(row.key)),
                ),
            )
    }
}
