use std::borrow::Cow;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{CalendarCheckIcon, CalendarIcon, PlusIcon, VideoIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

use super::parts::action_button::{ActionButton, ActionLabels, ActionState, use_timed_action};
use super::parts::choice_segments::{ChoiceSegments, SegmentOption};
use super::parts::copy_button::CopyButton;
use super::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use super::parts::motion::{SwapKind, chip_variants_of};
use super::parts::people::{CURRENT_USER, PEOPLE, Person, first_name_of};
use super::parts::person_avatar::{AvatarSize, PersonAvatar};
use super::parts::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Slot {
    id: &'static str,
    day: &'static str,
    short: &'static str,
    start_minutes: u32,
}

const SLOTS: [Slot; 4] = [
    Slot {
        id: "tue-1000",
        day: "Tuesday 10 November",
        short: "Tue 10",
        start_minutes: 600,
    },
    Slot {
        id: "tue-1430",
        day: "Tuesday 10 November",
        short: "Tue 10",
        start_minutes: 870,
    },
    Slot {
        id: "wed-0930",
        day: "Wednesday 11 November",
        short: "Wed 11",
        start_minutes: 570,
    },
    Slot {
        id: "thu-1600",
        day: "Thursday 12 November",
        short: "Thu 12",
        start_minutes: 960,
    },
];

const DURATIONS: [SegmentOption; 3] = [
    SegmentOption {
        value: "30",
        label: "30 min",
        icon: None,
    },
    SegmentOption {
        value: "45",
        label: "45 min",
        icon: None,
    },
    SegmentOption {
        value: "60",
        label: "60 min",
        icon: None,
    },
];

const FIRST_TITLE: &str = "Review the onboarding checklist";

const FIRST_ATTENDEES: [&str; 3] = ["lucas", "priya", "hana"];

const FIRST_DURATION: &str = "30";

const MEETING_LINK: &str = "meet.lattice.example/prd-review-4821";

const MINUTES_PER_HOUR: u32 = 60;

const SCHEDULE_LABELS: ActionLabels = ActionLabels {
    idle: Cow::Borrowed("Schedule"),
    working: Cow::Borrowed("Scheduling"),
    done: Cow::Borrowed("Scheduled"),
};

const CHIP_SLIDE: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

fn slot_chip_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .bg(theme().card)
        .px_3()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .text_color(theme().muted_foreground)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .has_data("checked", |look| {
            look.bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
                .ring_color(theme().primary.opacity(0.35))
        })
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn attendee_badge_look() -> Look {
    Look::new()
        .h_7()
        .gap_1p5()
        .rounded_full()
        .pr_0p5()
        .pl_0p5()
        .text_size(px(13.0))
}

fn remove_button_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .opacity(0.7)
        .transition(Moves::OPACITY | Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.1)).opacity(1.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).opacity(1.0))
}

fn add_trigger_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.25))
        .text_color(theme().muted_foreground)
        .flex()
        .size_7()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_dashed()
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.03))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn attendee_list_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1p5()
}

fn link_icon_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_1_2()
        .left_2p5()
        .size_4()
        .translate_y(relative(-0.5))
}

fn clock_of(total_minutes: u32) -> String {
    let hours = total_minutes / MINUTES_PER_HOUR;
    let minutes = total_minutes % MINUTES_PER_HOUR;
    format!("{hours:02}:{minutes:02}")
}

fn people_line_of(count: usize) -> String {
    if count == 0 {
        return "just you".to_string();
    }
    if count == 1 {
        return "with 1 person".to_string();
    }
    format!("with {count} people")
}

fn summary_of(slot: Slot, duration: &str, attendee_count: usize) -> String {
    let duration_minutes = duration.parse::<u32>().unwrap_or(0);
    let end_minutes = slot.start_minutes + duration_minutes;
    let start = clock_of(slot.start_minutes);
    let end = clock_of(end_minutes);
    let people = people_line_of(attendee_count);
    format!("{}, {start} to {end}, {people}", slot.day)
}

fn slot_matching(slot_id: &str) -> Option<Slot> {
    let mut candidates = SLOTS.iter();
    let found = candidates.find(|slot| slot.id == slot_id);
    found.copied()
}

fn slot_by_id(slot_id: &str) -> Slot {
    let found = slot_matching(slot_id);
    found.unwrap_or(SLOTS[0])
}

fn slot_line_of(slot: Slot) -> String {
    let clock = clock_of(slot.start_minutes);
    format!("{} · {clock}", slot.short)
}

fn is_other(person: &&Person) -> bool {
    person.id != CURRENT_USER.id
}

fn attendees_of(ids: &[&'static str]) -> Vec<Person> {
    let others = PEOPLE.iter().filter(is_other);
    let picked = others.filter(|person| ids.contains(&person.id));
    picked.copied().collect()
}

fn candidates_of(ids: &[&'static str]) -> Vec<Person> {
    let others = PEOPLE.iter().filter(is_other);
    let left = others.filter(|person| !ids.contains(&person.id));
    left.copied().collect()
}

fn is_ready_of(title: &str, attendee_count: usize) -> bool {
    let trimmed = title.trim();
    let has_title = !trimmed.is_empty();
    let has_attendees = attendee_count > 0;
    has_title && has_attendees
}

fn remove_label_of(person: &Person) -> String {
    format!("Remove {}", person.name)
}

fn link_text() -> String {
    format!("https://{MEETING_LINK}")
}

fn layout_of(attendees: &[Person]) -> String {
    let ids: Vec<&str> = attendees.iter().map(|person| person.id).collect();
    ids.join(",")
}

struct AttendeeChip {
    key: Key,
    person: Person,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<&'static str>,
}

component!(AttendeeChip);

impl AttendeeChip {
    #[track_caller]
    pub fn new(person: Person, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            person,
            presence,
            motion,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(&'static str) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for AttendeeChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            person,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let first_name = first_name_of(&person);
        let remove_label = remove_label_of(&person);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(
                Badge::new()
                    .look(attendee_badge_look())
                    .variant(BadgeVariant::Secondary)
                    .child(Avatar::new().look(Look::new().size_5()).seed(person.name))
                    .child(first_name)
                    .child(
                        html::button()
                            .look(remove_button_look())
                            .aria_label(remove_label)
                            .on_click(move |_| on_remove.call(person.id))
                            .child(XIcon::new().look(Look::new().size_3())),
                    ),
            )
            .carried(presence)
    }
}

struct AddAttendeeSlot {
    key: Key,
    candidates: Vec<Person>,
    on_add: EventHandler<&'static str>,
}

component!(AddAttendeeSlot);

impl AddAttendeeSlot {
    #[track_caller]
    pub fn new(candidates: Vec<Person>) -> Self {
        Self {
            key: Key::here(),
            candidates,
            on_add: Callback::new(|_| {}),
        }
    }

    pub fn on_add(mut self, on_add: impl Fn(&'static str) + 'static) -> Self {
        self.on_add = Callback::new(on_add);
        self
    }
}

impl RenderOnce for AddAttendeeSlot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            candidates, on_add, ..
        } = self;

        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(add_trigger_look())
                    .aria_label("Add an attendee")
                    .child(PlusIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_56())
                    .child(DropdownMenuLabel::new().child("Invite to the meeting"))
                    .children(candidates.into_iter().map(|person| {
                        DropdownMenuItem::new()
                            .key(person.id)
                            .on_click({
                                let on_add = on_add.clone();
                                let person = person.clone();
                                move |_| on_add.call(person.id)
                            })
                            .child(PersonAvatar::new(person).size(AvatarSize::Sm))
                            .child(person.name)
                    })),
            )
    }
}

struct ScheduleContent {
    key: Key,
}

component!(ScheduleContent);

impl ScheduleContent {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ScheduleContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let title = use_signal(window, cx, || FIRST_TITLE.to_string());
        let attendee_ids = use_signal(window, cx, || FIRST_ATTENDEES.to_vec());
        let slot_id = use_signal(window, cx, || SLOTS[0].id);
        let duration = use_signal(window, cx, || FIRST_DURATION);
        let action = use_timed_action(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let variants = chip_variants_of(reduces_motion);
        let title_id = use_id(window, cx);
        let link_id = use_id(window, cx);
        let ids = attendee_ids();
        let attendees = attendees_of(&ids);
        let candidates = candidates_of(&ids);
        let has_candidates = !candidates.is_empty();
        let slide = use_layout_slide(window, cx);
        let layout = layout_of(&attendees);
        slide.follow(&layout, &CHIP_SLIDE, reduces_motion);
        let chips = use_presence_list(
            window,
            cx,
            &attendees,
            |person: &Person| person.id,
            PresenceMode::PopLayout,
        );
        let chip_rows = chips.rows();
        let slot = slot_by_id(slot_id());
        let summary = summary_of(slot, duration(), attendees.len());
        let typed_title = title();
        let is_ready = is_ready_of(&typed_title, attendees.len());
        let is_idle = action.state() == ActionState::Idle;
        let is_schedule_disabled = is_idle && !is_ready;
        let change_slot = {
            let slot_id = slot_id.clone();
            move |value: String| {
                let picked = slot_matching(&value);
                if let Some(picked) = picked {
                    slot_id.set(picked.id);
                }
            }
        };
        let schedule = {
            let action = action.clone();
            move |_: FormEvent| {
                prevent_default();
                if !is_ready {
                    return;
                }
                action.run(|| {});
            }
        };
        control::form(
            schedule,
            div()
                .look(Look::new().flex().flex_col().gap_5())
                .child(
                    ModalHeader::new()
                        .child(ModalTitle::new().child("Schedule a meeting"))
                        .child(
                            ModalDescription::new()
                                .child("Everyone gets an invitation with the link and the agenda"),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            html::label()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .r#for(title_id.clone())
                                .child("Title"),
                        )
                        .child(
                            Input::new()
                                .id(title_id)
                                .value(typed_title)
                                .on_value_change(move |text: String| title.set(text)),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_2())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Attendees"),
                        )
                        .child(
                            div()
                                .look(attendee_list_look())
                                .role(Role::List)
                                .children(chip_rows.into_iter().map(|row| {
                                    AttendeeChip::new(row.item, row.presence, variants)
                                        .key(row.key)
                                        .on_remove({
                                            let attendee_ids = attendee_ids.clone();
                                            move |person_id: &'static str| {
                                                attendee_ids.write().retain(|id| *id != person_id);
                                            }
                                        })
                                }))
                                .when(has_candidates, |parent| {
                                    parent.child(div().look(Look::new().flex()).child(
                                        AddAttendeeSlot::new(candidates.clone()).on_add(
                                            move |person_id: &'static str| {
                                                attendee_ids.write().push(person_id)
                                            },
                                        ),
                                    ))
                                }),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_2())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_baseline()
                                        .justify_between()
                                        .gap_3(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Next free slots for everyone"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child("Your time, CET"),
                                ),
                        )
                        .child(
                            RadioGroup::new()
                                .look(Look::new().flex().flex_wrap().gap_1p5())
                                .value(slot_id().to_string())
                                .on_value_change(change_slot)
                                .children(SLOTS.into_iter().map(|candidate| {
                                    html::label()
                                        .key(candidate.id)
                                        .look(slot_chip_look())
                                        .child(
                                            RadioGroupItem::new()
                                                .look(Look::new().sr_only())
                                                .value(candidate.id),
                                        )
                                        .child(slot_line_of(candidate))
                                })),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_2())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Duration"),
                        )
                        .child(
                            ChoiceSegments::new(DURATIONS)
                                .label("Duration")
                                .value(duration())
                                .on_value_change(move |value: &'static str| duration.set(value)),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            html::label()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .r#for(link_id.clone())
                                .child("Meeting link"),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_2())
                                .child(
                                    div()
                                        .look(Look::new().relative().min_w_0().flex_1())
                                        .child(VideoIcon::new().look(link_icon_look()))
                                        .child(
                                            Input::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .pl_8(),
                                                )
                                                .id(link_id)
                                                .readonly(true)
                                                .value(MEETING_LINK),
                                        ),
                                )
                                .child(
                                    CopyButton::new()
                                        .text(link_text())
                                        .size(ButtonSize::Icon)
                                        .aria_label("Copy the meeting link")
                                        .announcement("Meeting link copied"),
                                ),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().items_start().gap_2().text_size(px(13.0)))
                        .child(
                            CalendarIcon::new().look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_0p5()
                                    .size_4()
                                    .flex_shrink_0(),
                            ),
                        )
                        .child(
                            Swap::new()
                                .swap_key(summary.clone())
                                .kind(SwapKind::Label)
                                .content(move || summary.clone()),
                        ),
                )
                .child(
                    ModalFooter::new()
                        .child(
                            ModalCloseButton::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .child("Cancel"),
                        )
                        .child(
                            ActionButton::new(action.state(), SCHEDULE_LABELS)
                                .r#type("submit")
                                .idle_icon(|| CalendarCheckIcon::new().into_any_element())
                                .disabled(is_schedule_disabled),
                        ),
                ),
        )
    }
}

fn schedule_meeting(_: ()) -> AnyElement {
    ScheduleContent::new().into_any_element()
}

pub struct Modal10 {
    key: Key,
}

component!(Modal10);
ndekoui_gpui::default_new!(Modal10);

#[allow(dead_code)]
impl Modal10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal10 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(schedule_meeting)
            .trigger_label("Open schedule a meeting")
            .size(ModalSize::Md)
    }
}
