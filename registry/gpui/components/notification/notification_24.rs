use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{AlarmClockIcon, BellIcon, BellOffIcon, InboxIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel,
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

fn row_action_look() -> Look {
    Look::new()
        .flex()
        .size_7()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_color(theme().muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
}

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .max_w(rems(26.0))
        .rounded(theme().radius_xl)
        .pb_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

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

fn muted_look_of(is_muted: bool, look: Look, muted: Look) -> Look {
    if is_muted {
        return cn([look, muted]);
    }
    look
}

struct ActivityRow {
    key: Key,
    entry: ActivityEntry,
    presence: PresenceRow,
    on_snooze: EventHandler<(&'static str, &'static str)>,
    on_toggle_mute: EventHandler<&'static str>,
}

component!(ActivityRow);

impl ActivityRow {
    #[track_caller]
    pub fn new(entry: ActivityEntry, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            on_snooze: Callback::new(|_| {}),
            on_toggle_mute: Callback::new(|_| {}),
        }
    }

    pub fn on_snooze(mut self, on_snooze: impl Fn((&'static str, &'static str)) + 'static) -> Self {
        self.on_snooze = Callback::new(on_snooze);
        self
    }

    pub fn on_toggle_mute(mut self, on_toggle_mute: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle_mute = Callback::new(on_toggle_mute);
        self
    }
}

impl RenderOnce for ActivityRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            on_snooze,
            on_toggle_mute,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_collapse_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let entry_id = entry.id;
        let is_muted = entry.is_muted;
        let avatar_look = muted_look_of(
            is_muted,
            Look::new().transition(Moves::OPACITY, 200, Curve::Default),
            Look::new().opacity(0.6),
        );
        let text_look = muted_look_of(
            is_muted,
            Look::new()
                .truncate()
                .text_size(px(13.0))
                .line_height(rems(1.25))
                .transition(Moves::COLORS, 200, Curve::Default),
            Look::new().text_color(theme().muted_foreground),
        );
        let mute_label = mute_label_of(&entry);
        let swap_key = is_muted.to_string();
        let snooze_label = format!("Snooze {}'s notification", entry.sender.name);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3().px_4().py_2())
                    .child(SenderAvatar::new(entry.sender, entry.kind).look(avatar_look))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(text_look)
                                    .child(
                                        div()
                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                            .child(entry.sender.name),
                                    )
                                    .child(" ")
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child(entry.text),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(div().look(Look::new().tabular()).child(entry.time))
                                    .child(
                                        div()
                                            .look(Look::new())
                                            .data("aria-hidden", true)
                                            .child("·"),
                                    )
                                    .child(div().look(Look::new().truncate()).child(entry.project))
                                    .when(is_muted, |parent| {
                                        parent.child(
                                            div()
                                                .look(Look::new().flex().items_center().gap_1())
                                                .child(
                                                    div()
                                                        .look(Look::new())
                                                        .data("aria-hidden", true)
                                                        .child("·"),
                                                )
                                                .child("Muted"),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_shrink_0().items_center().gap_0p5())
                            .child(
                                DropdownMenu::new()
                                    .child(
                                        Tooltip::new()
                                            .child(
                                                TooltipMenuTrigger::new()
                                                    .look(row_action_look())
                                                    .aria_label(snooze_label)
                                                    .child(
                                                        AlarmClockIcon::new()
                                                            .look(Look::new().size_3p5()),
                                                    ),
                                            )
                                            .child(TooltipContent::new().child("Snooze")),
                                    )
                                    .child(
                                        DropdownMenuContent::new()
                                            .look(Look::new().w_48())
                                            .align(Align::End)
                                            .child(DropdownMenuLabel::new().child("Snooze until"))
                                            .children(SNOOZE_OPTIONS.into_iter().map(|option| {
                                                DropdownMenuItem::new()
                                                    .key(option)
                                                    .on_click({
                                                        let entry_id = entry_id;
                                                        let on_snooze = on_snooze.clone();
                                                        let option = option;
                                                        move |_| on_snooze.call((entry_id, option))
                                                    })
                                                    .child(AlarmClockIcon::new())
                                                    .child(option)
                                            })),
                                    ),
                            )
                            .child(
                                Tooltip::new()
                                    .child(
                                        TooltipTrigger::new()
                                            .look(row_action_look())
                                            .plain(true)
                                            .aria_label(mute_label)
                                            .aria_pressed(is_muted)
                                            .on_click(move |_| on_toggle_mute.call(entry_id))
                                            .child(Swap::new().swap_key(swap_key).content(
                                                move || {
                                                    Roots::new()
                                                        .when(is_muted, |parent| {
                                                            parent.child(
                                                                BellOffIcon::new()
                                                                    .look(Look::new().size_3p5()),
                                                            )
                                                        })
                                                        .when(!is_muted, |parent| {
                                                            parent.child(
                                                                BellIcon::new()
                                                                    .look(Look::new().size_3p5()),
                                                            )
                                                        })
                                                },
                                            )),
                                    )
                                    .child(TooltipContent::new().child(mute_label)),
                            ),
                    ),
            )
            .carried(presence)
    }
}

struct DaySection {
    key: Key,
    day: DayGroup,
    entries: Vec<ActivityEntry>,
    presence: PresenceRow,
    on_snooze: EventHandler<(&'static str, &'static str)>,
    on_toggle_mute: EventHandler<&'static str>,
}

component!(DaySection);

impl DaySection {
    #[track_caller]
    pub fn new(day: DayGroup, entries: Vec<ActivityEntry>, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            day,
            entries,
            presence,
            on_snooze: Callback::new(|_| {}),
            on_toggle_mute: Callback::new(|_| {}),
        }
    }

    pub fn on_snooze(mut self, on_snooze: impl Fn((&'static str, &'static str)) + 'static) -> Self {
        self.on_snooze = Callback::new(on_snooze);
        self
    }

    pub fn on_toggle_mute(mut self, on_toggle_mute: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle_mute = Callback::new(on_toggle_mute);
        self
    }
}

impl RenderOnce for DaySection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            day,
            entries,
            presence,
            on_snooze,
            on_toggle_mute,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_collapse_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let kept = use_hook(window, cx, || CopyValue::new(Vec::<ActivityEntry>::new()));
        let has_entries = !entries.is_empty();
        if has_entries {
            kept.set(entries);
        }
        let shown = kept.cloned();
        let count = shown.len();
        let list = use_presence_list(window, cx, &shown, entry_key_of, PresenceMode::Sync);
        let rows = list.rows();
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .px_4()
                            .pt_3()
                            .pb_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(day_label_of(day))
                    .child(
                        SlidingCount::new(count_label_of)
                            .look(Look::new().text_color(theme().muted_foreground.opacity(0.75)))
                            .value(count),
                    ),
            )
            .child(
                div()
                    .look(Look::new())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        ActivityRow::new(row.item, row.presence)
                            .key(row.key)
                            .on_snooze({
                                let on_snooze = on_snooze.clone();
                                move |event| on_snooze.call(event)
                            })
                            .on_toggle_mute({
                                let on_toggle_mute = on_toggle_mute.clone();
                                move |event| on_toggle_mute.call(event)
                            })
                    })),
            )
            .carried(presence)
    }
}

struct CaughtUp {
    key: Key,
    snoozed_count: usize,
}

component!(CaughtUp);

impl CaughtUp {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            snoozed_count: 0,
        }
    }

    pub fn snoozed_count(mut self, snoozed_count: usize) -> Self {
        self.snoozed_count = snoozed_count;
        self
    }
}

impl RenderOnce for CaughtUp {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { snoozed_count, .. } = self;

        let sentence = snoozed_sentence_of(snoozed_count);
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .px_6()
                    .py_8()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_9()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(InboxIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_3()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Nothing left to read"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_1()
                            .text_size(px(13.0))
                            .balance(),
                    )
                    .child(format!("{sentence}, bring them back from the header")),
            )
    }
}

pub struct Notification24 {
    key: Key,
}

component!(Notification24);
ndekoui_gpui::default_new!(Notification24);

#[allow(dead_code)]
impl Notification24 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification24 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let entries = use_signal(window, cx, || ENTRIES.to_vec());
        let all = entries();
        let awake = awake_entries_of(&all);
        let snoozed_count = all.len() - awake.len();
        let has_snoozed = snoozed_count > 0;
        let is_caught_up = awake.is_empty();
        let days = days_of(&awake);
        let reduce = should_reduce_motion();
        let pill = use_presence(window, cx, has_snoozed, pill_motion_of(reduce));
        let caught_up = use_presence(window, cx, is_caught_up, row_collapse_of(reduce));
        let day_list = use_presence_list(window, cx, &days, day_key_of, PresenceMode::Sync);
        let day_rows = day_list.rows();
        let snooze = {
            let entries = entries.clone();
            move |(entry_id, until): (&'static str, &'static str)| {
                let next = with_snooze(&entries.peek(), entry_id, until);
                entries.set(next);
            }
        };
        let toggle_mute = {
            let entries = entries.clone();
            move |entry_id: &'static str| {
                let next = with_mute_toggled(&entries.peek(), entry_id);
                entries.set(next);
            }
        };
        let wake_all = move |_| {
            let next = all_awake(&entries.peek());
            entries.set(next);
        };
        let bring_back_label = bring_back_label_of(snoozed_count);
        div()
            .look(panel_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_11()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .pl_4()
                            .pr_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Activity"),
                    )
                    .when(pill.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([Look::new().origin(1.0, 0.5), pill.look()]))
                                .child(
                                    Button::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .aria_label(bring_back_label)
                                        .on_click(wake_all)
                                        .child(AlarmClockIcon::new())
                                        .child(
                                            SlidingCount::new(snoozed_label_of)
                                                .value(snoozed_count),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new())
                                                .data("aria-hidden", true)
                                                .child("·"),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().text_color(theme().foreground))
                                                .child("Bring back"),
                                        ),
                                )
                                .carried(pill),
                        )
                    }),
            )
            .children(day_rows.into_iter().map(|row| {
                DaySection::new(row.item, entries_of_day(&awake, row.item), row.presence)
                    .key(format!("{:?}", row.key))
                    .on_snooze(snooze)
                    .on_toggle_mute(toggle_mute)
            }))
            .when(caught_up.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden(), caught_up.look()]))
                        .child(CaughtUp::new().snoozed_count(snoozed_count))
                        .carried(caught_up),
                )
            })
    }
}
