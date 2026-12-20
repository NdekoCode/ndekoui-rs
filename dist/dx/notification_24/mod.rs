use dioxus::prelude::*;
use ndekoui_dioxus::icons::{AlarmClockIcon, BellIcon, BellOffIcon, InboxIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel,
};
use crate::components::tooltip::{Tooltip, TooltipContent, TooltipMenuTrigger, TooltipTrigger};

use self::parts::collapse::row_collapse_of;
use self::parts::people::{PEOPLE, Person};
use self::parts::sender_avatar::{NotificationKind, SenderAvatar};
use self::parts::sliding_count::SlidingCount;
use self::parts::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum DayGroup {
    Today,
    Yesterday,
    Week,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ActivityEntry {
    id: &'static str,
    day: DayGroup,
    kind: NotificationKind,
    sender: Person,
    text: &'static str,
    project: &'static str,
    time: &'static str,
    is_muted: bool,
    snoozed_until: Option<&'static str>,
}

const DAY_ORDER: [DayGroup; 3] = [DayGroup::Today, DayGroup::Yesterday, DayGroup::Week];

const SNOOZE_OPTIONS: [&str; 3] = ["In 1 hour", "Tomorrow morning", "Next Monday"];

const ENTRIES: [ActivityEntry; 5] = [
    ActivityEntry {
        id: "a1",
        day: DayGroup::Today,
        kind: NotificationKind::Comment,
        sender: PEOPLE.leo,
        text: "replied in Offline drafts for field notes",
        project: "Field App",
        time: "10:42",
        is_muted: false,
        snoozed_until: None,
    },
    ActivityEntry {
        id: "a2",
        day: DayGroup::Today,
        kind: NotificationKind::Mention,
        sender: PEOPLE.sana,
        text: "mentioned you in Booking calendar skips a week",
        project: "Field App",
        time: "09:15",
        is_muted: false,
        snoozed_until: None,
    },
    ActivityEntry {
        id: "a3",
        day: DayGroup::Yesterday,
        kind: NotificationKind::Assigned,
        sender: PEOPLE.mei,
        text: "assigned you Copy for the weekly digest",
        project: "Growth",
        time: "16:30",
        is_muted: false,
        snoozed_until: None,
    },
    ActivityEntry {
        id: "a4",
        day: DayGroup::Yesterday,
        kind: NotificationKind::Status,
        sender: PEOPLE.tomas,
        text: "closed Rate limit the share links",
        project: "Platform",
        time: "11:05",
        is_muted: true,
        snoozed_until: None,
    },
    ActivityEntry {
        id: "a5",
        day: DayGroup::Week,
        kind: NotificationKind::Comment,
        sender: PEOPLE.amara,
        text: "commented on Onboarding checklist copy",
        project: "Growth",
        time: "Mon",
        is_muted: false,
        snoozed_until: None,
    },
];

const PILL_EASE: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const PILL_TRANSITION: Transition = Transition::tween(0.15, PILL_EASE);

const ROW_ACTION: &str = "inline-flex size-7 cursor-pointer items-center justify-center rounded-md text-muted-foreground outline-none transition-colors duration-150 hover:bg-foreground/5 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 data-popup-open:bg-foreground/5 data-popup-open:text-foreground";

const PANEL: &str = "bg-card hairline-ring ring-border w-full max-w-[26rem] rounded-xl pb-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn day_label_of(day: DayGroup) -> &'static str {
    match day {
        DayGroup::Today => "Today",
        DayGroup::Yesterday => "Yesterday",
        DayGroup::Week => "Earlier this week",
    }
}

fn pill_scale_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 1.0;
    }
    0.95
}

fn pill_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let scale = pill_scale_of(should_reduce_motion);
    let hidden = Target {
        opacity: Some(0.0),
        scale: Some(scale),
        ..Target::NONE
    };
    PresenceMotion {
        initial: hidden,
        animate: Target {
            opacity: Some(1.0),
            scale: Some(1.0),
            ..Target::NONE
        },
        exit: hidden,
        transition: PILL_TRANSITION,
        delay: 0.0,
        exit_transition: PILL_TRANSITION,
        exit_delay: 0.0,
    }
}

fn count_label_of(count: usize) -> String {
    count.to_string()
}

fn snoozed_label_of(count: usize) -> String {
    if count == 1 {
        return "1 snoozed".to_string();
    }
    format!("{count} snoozed")
}

fn snoozed_sentence_of(count: usize) -> String {
    if count == 1 {
        return "1 notification is snoozed".to_string();
    }
    format!("{count} notifications are snoozed")
}

fn bring_back_label_of(count: usize) -> String {
    if count == 1 {
        return "Bring back 1 snoozed notification".to_string();
    }
    format!("Bring back {count} snoozed notifications")
}

fn mute_label_of(entry: &ActivityEntry) -> &'static str {
    if entry.is_muted {
        return "Unmute thread";
    }
    "Mute thread"
}

fn is_awake(entry: &ActivityEntry) -> bool {
    entry.snoozed_until.is_none()
}

fn awake_entries_of(entries: &[ActivityEntry]) -> Vec<ActivityEntry> {
    let awake = entries.iter().filter(|entry| is_awake(entry));
    awake.copied().collect()
}

fn entries_of_day(entries: &[ActivityEntry], day: DayGroup) -> Vec<ActivityEntry> {
    let of_day = entries.iter().filter(|entry| entry.day == day);
    of_day.copied().collect()
}

fn has_entry_on(entries: &[ActivityEntry], day: DayGroup) -> bool {
    entries.iter().any(|entry| entry.day == day)
}

/// The days that still have an awake entry, in their order.
fn days_of(awake: &[ActivityEntry]) -> Vec<DayGroup> {
    let with_entries = DAY_ORDER
        .into_iter()
        .filter(|day| has_entry_on(awake, *day));
    with_entries.collect()
}

fn with_mute_toggled(entries: &[ActivityEntry], entry_id: &str) -> Vec<ActivityEntry> {
    let mut next = entries.to_vec();
    for entry in &mut next {
        let is_target = entry.id == entry_id;
        if is_target {
            entry.is_muted = !entry.is_muted;
        }
    }
    next
}

fn with_snooze(
    entries: &[ActivityEntry],
    entry_id: &str,
    until: &'static str,
) -> Vec<ActivityEntry> {
    let mut next = entries.to_vec();
    for entry in &mut next {
        let is_target = entry.id == entry_id;
        if is_target {
            entry.snoozed_until = Some(until);
        }
    }
    next
}

fn all_awake(entries: &[ActivityEntry]) -> Vec<ActivityEntry> {
    let mut next = entries.to_vec();
    for entry in &mut next {
        entry.snoozed_until = None;
    }
    next
}

fn entry_key_of(entry: &ActivityEntry) -> &'static str {
    entry.id
}

fn day_key_of(day: &DayGroup) -> DayGroup {
    *day
}

fn muted_class_of(is_muted: bool, class: &'static str, muted: &'static str) -> String {
    if is_muted {
        return cn(&[class, muted]);
    }
    cn(&[class])
}

/// One notification: its snooze menu and its mute button, folding away
/// once it is snoozed.
#[component]
fn ActivityRow(
    entry: ActivityEntry,
    presence: PresenceRow,
    on_snooze: EventHandler<(&'static str, &'static str)>,
    on_toggle_mute: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_collapse_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let entry_id = entry.id;
    let is_muted = entry.is_muted;
    let avatar_class = muted_class_of(is_muted, "transition-opacity duration-200", "opacity-60");
    let text_class = muted_class_of(
        is_muted,
        "truncate text-[13px] leading-5 transition-colors duration-200",
        "text-muted-foreground",
    );
    let mute_label = mute_label_of(&entry);
    let pressed = is_muted.to_string();
    let swap_key = is_muted.to_string();
    let snooze_label = format!("Snooze {}'s notification", entry.sender.name);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex items-center gap-3 px-4 py-2",
                SenderAvatar {
                    person: entry.sender,
                    kind: entry.kind,
                    class: avatar_class,
                }
                div { class: "min-w-0 flex-1",
                    p { class: text_class,
                        span { class: "font-medium", "{entry.sender.name}" }
                        " "
                        span { class: "text-muted-foreground", "{entry.text}" }
                    }
                    p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                        span { class: "tabular-nums", "{entry.time}" }
                        span { "aria-hidden": "true", "·" }
                        span { class: "truncate", "{entry.project}" }
                        if is_muted {
                            span { class: "inline-flex items-center gap-1",
                                span { "aria-hidden": "true", "·" }
                                "Muted"
                            }
                        }
                    }
                }
                div { class: "flex shrink-0 items-center gap-0.5",
                    DropdownMenu {
                        Tooltip {
                            TooltipMenuTrigger { aria_label: snooze_label, class: ROW_ACTION,
                                AlarmClockIcon { class: "size-3.5" }
                            }
                            TooltipContent { "Snooze" }
                        }
                        DropdownMenuContent { align: Align::End, class: "w-48",
                            DropdownMenuLabel { "Snooze until" }
                            for option in SNOOZE_OPTIONS {
                                DropdownMenuItem {
                                    key: "{option}",
                                    onclick: move |_| on_snooze.call((entry_id, option)),
                                    AlarmClockIcon {}
                                    "{option}"
                                }
                            }
                        }
                    }
                    Tooltip {
                        TooltipTrigger {
                            plain: true,
                            aria_label: mute_label,
                            aria_pressed: pressed,
                            onclick: move |_| on_toggle_mute.call(entry_id),
                            class: ROW_ACTION,
                            Swap { swap_key,
                                if is_muted {
                                    BellOffIcon { class: "size-3.5" }
                                }
                                if !is_muted {
                                    BellIcon { class: "size-3.5" }
                                }
                            }
                        }
                        TooltipContent { "{mute_label}" }
                    }
                }
            }
        }
    }
}

/// One day of notifications, folding away with its last one.
#[component]
fn DaySection(
    day: DayGroup,
    entries: Vec<ActivityEntry>,
    presence: PresenceRow,
    on_snooze: EventHandler<(&'static str, &'static str)>,
    on_toggle_mute: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_collapse_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let heading_id = use_id();
    // The day's entries, or the last ones once the day leaves.
    let mut kept = use_hook(|| CopyValue::new(Vec::<ActivityEntry>::new()));
    let has_entries = !entries.is_empty();
    if has_entries {
        kept.set(entries);
    }
    let shown = kept.cloned();
    let count = shown.len();
    let list = use_presence_list(&shown, entry_key_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        section {
            aria_labelledby: heading_id.clone(),
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            h4 {
                id: heading_id,
                class: "text-muted-foreground flex items-center gap-1.5 px-4 pt-3 pb-1 text-xs",
                {day_label_of(day)}
                SlidingCount {
                    value: count,
                    format: count_label_of,
                    class: "text-muted-foreground/75",
                }
            }
            ul {
                for row in rows {
                    ActivityRow {
                        key: "{row.key}",
                        entry: row.item,
                        presence: row.presence,
                        on_snooze,
                        on_toggle_mute,
                    }
                }
            }
        }
    }
}

#[component]
fn CaughtUp(snoozed_count: usize) -> Element {
    let sentence = snoozed_sentence_of(snoozed_count);
    rsx! {
        div { class: "flex flex-col items-center px-6 py-8 text-center",
            span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                InboxIcon {}
            }
            p { class: "mt-3 text-sm font-medium", "Nothing left to read" }
            p { class: "text-muted-foreground mt-1 text-[13px] text-balance",
                "{sentence}"
                ", bring them back from the header"
            }
        }
    }
}

/// An activity feed whose notifications snooze from a menu on their
/// button, and come back from the header.
#[component]
pub fn Notification24() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let title_id = use_id();
    let mut entries = use_signal(|| ENTRIES.to_vec());
    let all = entries();
    let awake = awake_entries_of(&all);
    let snoozed_count = all.len() - awake.len();
    let has_snoozed = snoozed_count > 0;
    let is_caught_up = awake.is_empty();
    let days = days_of(&awake);
    let reduce = should_reduce_motion();
    let pill = use_presence(has_snoozed, pill_motion_of(reduce));
    let caught_up = use_presence(is_caught_up, row_collapse_of(reduce));
    let day_list = use_presence_list(&days, day_key_of, PresenceMode::Sync);
    let day_rows = day_list.rows();
    let snooze = move |(entry_id, until): (&'static str, &'static str)| {
        let next = with_snooze(&entries.peek(), entry_id, until);
        entries.set(next);
    };
    let toggle_mute = move |entry_id: &'static str| {
        let next = with_mute_toggled(&entries.peek(), entry_id);
        entries.set(next);
    };
    let wake_all = move |_| {
        let next = all_awake(&entries.peek());
        entries.set(next);
    };
    let bring_back_label = bring_back_label_of(snoozed_count);
    rsx! {
        section { aria_labelledby: title_id.clone(), class: PANEL,
            header { class: "flex h-11 items-center justify-between gap-2 ps-4 pe-2",
                h3 { id: title_id, class: "text-[13px] font-semibold", "Activity" }
                if pill.is_mounted() {
                    div {
                        class: "origin-right",
                        style: pill.style(),
                        "data-ndekoui-presence": pill.mark(),
                        onmounted: move |event| pill.on_mounted(event),
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            aria_label: bring_back_label,
                            onclick: wake_all,
                            class: "text-muted-foreground",
                            AlarmClockIcon {}
                            SlidingCount {
                                value: snoozed_count,
                                format: snoozed_label_of,
                            }
                            span { "aria-hidden": "true", "·" }
                            span { class: "text-foreground", "Bring back" }
                        }
                    }
                }
            }
            for row in day_rows {
                DaySection {
                    key: "{row.key:?}",
                    day: row.item,
                    entries: entries_of_day(&awake, row.item),
                    presence: row.presence,
                    on_snooze: snooze,
                    on_toggle_mute: toggle_mute,
                }
            }
            if caught_up.is_mounted() {
                div {
                    class: "overflow-hidden",
                    style: caught_up.style(),
                    "data-ndekoui-presence": caught_up.mark(),
                    onmounted: move |event| caught_up.on_mounted(event),
                    CaughtUp { snoozed_count }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
