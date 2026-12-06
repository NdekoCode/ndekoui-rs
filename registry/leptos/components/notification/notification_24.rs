use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{AlarmClockIcon, BellIcon, BellOffIcon, InboxIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel,
};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipMenuTrigger, TooltipTrigger};

use super::parts::collapse::row_collapse_of;
use super::parts::people::{PEOPLE, Person};
use super::parts::sender_avatar::{NotificationKind, SenderAvatar};
use super::parts::sliding_count::SlidingCount;
use super::parts::swap::Swap;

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
fn days_of(entries: &[ActivityEntry]) -> Vec<DayGroup> {
    let awake = awake_entries_of(entries);
    let with_entries = DAY_ORDER
        .into_iter()
        .filter(|day| has_entry_on(&awake, *day));
    with_entries.collect()
}

fn is_caught_up_of(entries: &[ActivityEntry]) -> bool {
    let awake = awake_entries_of(entries);
    awake.is_empty()
}

fn snoozed_count_of(entries: &[ActivityEntry]) -> usize {
    let snoozed = entries.iter().filter(|entry| !is_awake(entry));
    snoozed.count()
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

fn entry_by_id(entries: &[ActivityEntry], entry_id: &str) -> Option<ActivityEntry> {
    let mut candidates = entries.iter();
    let found = candidates.find(|entry| entry.id == entry_id);
    found.copied()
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

/// The snooze choices of one entry's menu.
fn snooze_items_of(
    entry_id: &'static str,
    on_snooze: Callback<(&'static str, &'static str)>,
) -> impl IntoView {
    let snooze_item = move |option: &'static str| {
        let snooze = Callback::new(move |_: ev::MouseEvent| on_snooze.run((entry_id, option)));
        view! {
            <DropdownMenuItem on_click=snooze>
                <AlarmClockIcon />
                {option}
            </DropdownMenuItem>
        }
    };
    SNOOZE_OPTIONS.into_iter().map(snooze_item).collect_view()
}

/// One notification: its snooze menu and its mute button, folding away
/// once it is snoozed.
#[component]
fn ActivityRow(
    first: ActivityEntry,
    presence: PresenceRow,
    entries: RwSignal<Vec<ActivityEntry>>,
    on_snooze: Callback<(&'static str, &'static str)>,
    on_toggle_mute: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_collapse_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let entry_id = first.id;
    // The entry as it is now, or as it last was once it leaves.
    let entry = Memo::new(move |previous: Option<&ActivityEntry>| {
        let found = entries.with(|all| entry_by_id(all, entry_id));
        let kept = previous.copied().unwrap_or(first);
        found.unwrap_or(kept)
    });
    let is_muted = Signal::derive(move || entry.with(|current| current.is_muted));
    let avatar_class = Signal::derive(move || {
        muted_class_of(
            is_muted.get(),
            "transition-opacity duration-200",
            "opacity-60",
        )
    });
    let text_class = move || {
        muted_class_of(
            is_muted.get(),
            "truncate text-[13px] leading-5 transition-colors duration-200",
            "text-muted-foreground",
        )
    };
    let mute_label = Signal::derive(move || entry.with(mute_label_of));
    let pressed = move || is_muted.get().to_string();
    let swap_key = Signal::derive(move || is_muted.get().to_string());
    let snooze_label = format!("Snooze {}'s notification", first.sender.name);
    let toggle_mute = Callback::new(move |_: ev::MouseEvent| on_toggle_mute.run(entry_id));
    let snooze_menu = view! {
        <DropdownMenu>
            <Tooltip>
                <TooltipMenuTrigger attr:aria-label=snooze_label class=ROW_ACTION>
                    <AlarmClockIcon class="size-3.5" />
                </TooltipMenuTrigger>
                <TooltipContent>"Snooze"</TooltipContent>
            </Tooltip>
            <DropdownMenuContent align=Align::End class="w-48">
                <DropdownMenuLabel>"Snooze until"</DropdownMenuLabel>
                {snooze_items_of(entry_id, on_snooze)}
            </DropdownMenuContent>
        </DropdownMenu>
    }
    .into_any();
    let mute_button = view! {
        <Tooltip>
            <TooltipTrigger
                plain=true
                attr:aria-label=mute_label
                attr:aria-pressed=pressed
                on_click=toggle_mute
                class=ROW_ACTION
            >
                <Swap swap_key=swap_key>
                    <Show when=move || is_muted.get()>
                        <BellOffIcon class="size-3.5" />
                    </Show>
                    <Show when=move || !is_muted.get()>
                        <BellIcon class="size-3.5" />
                    </Show>
                </Swap>
            </TooltipTrigger>
            <TooltipContent>{mute_label}</TooltipContent>
        </Tooltip>
    }
    .into_any();
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex items-center gap-3 px-4 py-2">
                <SenderAvatar person=first.sender kind=first.kind class=avatar_class />
                <div class="min-w-0 flex-1">
                    <p class=text_class>
                        <span class="font-medium">{first.sender.name}</span>
                        " "
                        <span class="text-muted-foreground">{first.text}</span>
                    </p>
                    <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                        <span class="tabular-nums">{first.time}</span>
                        <span aria-hidden="true">"·"</span>
                        <span class="truncate">{first.project}</span>
                        <Show when=move || is_muted.get()>
                            <span class="inline-flex items-center gap-1">
                                <span aria-hidden="true">"·"</span>
                                "Muted"
                            </span>
                        </Show>
                    </p>
                </div>
                <div class="flex shrink-0 items-center gap-0.5">
                    {snooze_menu}
                    {mute_button}
                </div>
            </div>
        </li>
    }
}

/// One day of notifications, folding away with its last one.
#[component]
fn DaySection(
    day: DayGroup,
    presence: PresenceRow,
    entries: RwSignal<Vec<ActivityEntry>>,
    on_snooze: Callback<(&'static str, &'static str)>,
    on_toggle_mute: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_collapse_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    // The day's awake entries, or the last ones once the day leaves.
    let day_entries = Memo::new(move |previous: Option<&Vec<ActivityEntry>>| {
        let awake = entries.with(|all| awake_entries_of(all));
        let current = entries_of_day(&awake, day);
        let has_left = current.is_empty();
        if has_left {
            return previous.cloned().unwrap_or_default();
        }
        current
    });
    let count = Signal::derive(move || day_entries.with(Vec::len));
    let rows = use_presence_list(day_entries, entry_key_of, PresenceMode::Sync);
    view! {
        <section
            aria-labelledby=labelled_by
            class="overflow-hidden"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <h4
                id=heading_id
                class="text-muted-foreground flex items-center gap-1.5 px-4 pt-3 pb-1 text-xs"
            >
                {day_label_of(day)}
                <SlidingCount value=count format=count_label_of class="text-muted-foreground/75" />
            </h4>
            <ul>
                <For each=move || rows.rows() key=|row| row.key let:row>
                    <ActivityRow
                        first=row.item
                        presence=row.presence
                        entries=entries
                        on_snooze=on_snooze
                        on_toggle_mute=on_toggle_mute
                    />
                </For>
            </ul>
        </section>
    }
}

#[component]
fn CaughtUp(snoozed_count: Signal<usize>) -> impl IntoView {
    let sentence = move || snoozed_sentence_of(snoozed_count.get());
    view! {
        <div class="flex flex-col items-center px-6 py-8 text-center">
            <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                <InboxIcon />
            </span>
            <p class="mt-3 text-sm font-medium">"Nothing left to read"</p>
            <p class="text-muted-foreground mt-1 text-[13px] text-balance">
                {sentence}
                ", bring them back from the header"
            </p>
        </div>
    }
}

/// An activity feed whose notifications snooze from a menu on their
/// button, and come back from the header.
#[component]
pub fn Notification24() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let entries = RwSignal::new(ENTRIES.to_vec());
    let snoozed_count = Signal::derive(move || entries.with(|all| snoozed_count_of(all)));
    let has_snoozed = Signal::derive(move || snoozed_count.get() > 0);
    let is_caught_up = Signal::derive(move || entries.with(|all| is_caught_up_of(all)));
    let days = Signal::derive(move || entries.with(|all| days_of(all)));
    let pill_motion = Signal::derive(move || pill_motion_of(should_reduce_motion.get()));
    let collapse = Signal::derive(move || row_collapse_of(should_reduce_motion.get()));
    let pill = use_presence(has_snoozed, pill_motion);
    let caught_up = use_presence(is_caught_up, collapse);
    let day_rows = use_presence_list(days, day_key_of, PresenceMode::Sync);
    let snooze = Callback::new(move |(entry_id, until): (&'static str, &'static str)| {
        entries.update(|current| *current = with_snooze(current, entry_id, until));
    });
    let toggle_mute = Callback::new(move |entry_id: &'static str| {
        entries.update(|current| *current = with_mute_toggled(current, entry_id));
    });
    let wake_all = move |_| entries.update(|current| *current = all_awake(current));
    let bring_back_label = move || bring_back_label_of(snoozed_count.get());
    let header = view! {
        <header class="flex h-11 items-center justify-between gap-2 ps-4 pe-2">
            <h3 id=title_id class="text-[13px] font-semibold">
                "Activity"
            </h3>
            <Show when=move || pill.is_mounted()>
                <div class="origin-right" style=move || pill.style() node_ref=pill.node()>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        attr:aria-label=bring_back_label
                        on_click=wake_all
                        class="text-muted-foreground"
                    >
                        <AlarmClockIcon />
                        <SlidingCount value=snoozed_count format=snoozed_label_of />
                        <span aria-hidden="true">"·"</span>
                        <span class="text-foreground">"Bring back"</span>
                    </Button>
                </div>
            </Show>
        </header>
    }
    .into_any();
    view! {
        <section aria-labelledby=labelled_by class=PANEL>
            {header}
            <For each=move || day_rows.rows() key=|row| row.key let:row>
                <DaySection
                    day=row.item
                    presence=row.presence
                    entries=entries
                    on_snooze=snooze
                    on_toggle_mute=toggle_mute
                />
            </For>
            <Show when=move || caught_up.is_mounted()>
                <div class="overflow-hidden" style=move || caught_up.style() node_ref=caught_up.node()>
                    <CaughtUp snoozed_count=snoozed_count />
                </div>
            </Show>
        </section>
    }
}
