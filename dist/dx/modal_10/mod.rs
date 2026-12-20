use std::borrow::Cow;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CalendarCheckIcon, CalendarIcon, PlusIcon, VideoIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::avatar::Avatar;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{ButtonSize, ButtonVariant};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuTrigger,
};
use crate::components::input::Input;
use crate::components::radio_group::{RadioGroup, RadioGroupItem};

use self::parts::action_button::{ActionButton, ActionLabels, ActionState, use_timed_action};
use self::parts::choice_segments::{ChoiceSegments, SegmentOption};
use self::parts::copy_button::CopyButton;
use self::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use self::parts::motion::{SwapKind, chip_variants_of};
use self::parts::people::{CURRENT_USER, PEOPLE, Person, first_name_of};
use self::parts::person_avatar::{AvatarSize, PersonAvatar};
use self::parts::swap::Swap;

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

/// motion's transition for a `layout` change when the element names none.
const CHIP_SLIDE: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

const SLOT_CHIP: &str = concat!(
    "flex h-7 cursor-pointer items-center gap-1.5 rounded-full bg-card px-3 text-xs font-medium tabular-nums text-muted-foreground",
    " shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 transition-[color,background-color,box-shadow] duration-150",
    " hover:text-foreground dark:bg-foreground/[0.04]",
    " has-data-checked:bg-primary/10 has-data-checked:text-primary-ink has-data-checked:ring-primary/35",
    " has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25",
);

const ATTENDEE_BADGE: &str = "h-7 gap-1.5 rounded-full pr-0.5 pl-0.5 text-[13px]";

const REMOVE_BUTTON: &str = "hover:bg-foreground/10 focus-visible:ring-ring/25 flex size-6 cursor-pointer items-center justify-center rounded-full opacity-70 transition-[opacity,background-color] duration-150 outline-none hover:opacity-100 focus-visible:opacity-100 focus-visible:ring-[3px]";

const ADD_TRIGGER: &str = "hairline-border border-foreground/25 text-muted-foreground hover:bg-foreground/[0.03] hover:text-foreground focus-visible:ring-ring/25 data-popup-open:bg-foreground/5 flex size-7 cursor-pointer items-center justify-center rounded-full border-dashed outline-none focus-visible:ring-[3px]";

const ATTENDEE_LIST: &str = "relative flex flex-wrap items-center gap-1.5";

const LINK_ICON: &str =
    "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2";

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

/// The people of the team picked to attend, in the team's order.
fn attendees_of(ids: &[&'static str]) -> Vec<Person> {
    let others = PEOPLE.iter().filter(is_other);
    let picked = others.filter(|person| ids.contains(&person.id));
    picked.copied().collect()
}

/// The people of the team who could still be invited.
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

/// The chips the list shows, as one text, so a change of it slides them.
fn layout_of(attendees: &[Person]) -> String {
    let ids: Vec<&str> = attendees.iter().map(|person| person.id).collect();
    ids.join(",")
}

#[component]
fn AttendeeChip(
    person: Person,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let first_name = first_name_of(&person);
    let remove_label = remove_label_of(&person);
    rsx! {
        li {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Badge { variant: BadgeVariant::Secondary, class: ATTENDEE_BADGE,
                Avatar { class: "size-5", seed: person.name }
                "{first_name}"
                button {
                    r#type: "button",
                    aria_label: remove_label,
                    onclick: move |_| on_remove.call(person.id),
                    class: REMOVE_BUTTON,
                    XIcon { class: "size-3" }
                }
            }
        }
    }
}

#[component]
fn AddAttendeeSlot(candidates: Vec<Person>, on_add: EventHandler<&'static str>) -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { aria_label: "Add an attendee", class: ADD_TRIGGER,
                PlusIcon { class: "size-3.5" }
            }
            DropdownMenuContent { class: "w-56",
                DropdownMenuLabel { "Invite to the meeting" }
                for person in candidates {
                    DropdownMenuItem {
                        key: "{person.id}",
                        onclick: move |_| on_add.call(person.id),
                        PersonAvatar { person, size: AvatarSize::Sm }
                        "{person.name}"
                    }
                }
            }
        }
    }
}

#[component]
fn ScheduleContent() -> Element {
    let mut title = use_signal(|| FIRST_TITLE.to_string());
    let mut attendee_ids = use_signal(|| FIRST_ATTENDEES.to_vec());
    let mut slot_id = use_signal(|| SLOTS[0].id);
    let mut duration = use_signal(|| FIRST_DURATION);
    let action = use_timed_action();
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let variants = chip_variants_of(reduces_motion);
    let title_id = use_id();
    let attendees_id = use_id();
    let slots_id = use_id();
    let link_id = use_id();
    let ids = attendee_ids();
    let attendees = attendees_of(&ids);
    let candidates = candidates_of(&ids);
    let has_candidates = !candidates.is_empty();
    let slide = use_layout_slide();
    let layout = layout_of(&attendees);
    // Before the list pops its leaving chips, so the slide reads where the
    // others stood.
    slide.follow(&layout, &CHIP_SLIDE, reduces_motion);
    let chips = use_presence_list(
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
    let change_slot = move |value: String| {
        let picked = slot_matching(&value);
        if let Some(picked) = picked {
            slot_id.set(picked.id);
        }
    };
    let schedule = move |event: FormEvent| {
        event.prevent_default();
        if !is_ready {
            return;
        }
        action.run(|| {});
    };
    rsx! {
        form { onsubmit: schedule, class: "flex flex-col gap-5",
            ModalHeader {
                ModalTitle { "Schedule a meeting" }
                ModalDescription { "Everyone gets an invitation with the link and the agenda" }
            }
            div { class: "flex flex-col gap-1.5",
                label { r#for: "{title_id}", class: "text-[13px] font-medium", "Title" }
                Input {
                    id: "{title_id}",
                    value: "{typed_title}",
                    on_value_change: move |text: String| title.set(text),
                }
            }
            div { class: "flex flex-col gap-2",
                span { id: "{attendees_id}", class: "text-[13px] font-medium", "Attendees" }
                ul {
                    aria_labelledby: "{attendees_id}",
                    class: ATTENDEE_LIST,
                    "data-ndekoui-slide": slide.mark(),
                    onmounted: move |event| slide.on_mounted(event),
                    for row in chip_rows {
                        AttendeeChip {
                            key: "{row.key}",
                            person: row.item,
                            presence: row.presence,
                            motion: variants,
                            on_remove: move |person_id: &'static str| {
                                attendee_ids.write().retain(|id| *id != person_id);
                            },
                        }
                    }
                    if has_candidates {
                        li { class: "flex",
                            AddAttendeeSlot {
                                candidates: candidates.clone(),
                                on_add: move |person_id: &'static str| attendee_ids.write().push(person_id),
                            }
                        }
                    }
                }
            }
            div { class: "flex flex-col gap-2",
                div { class: "flex items-baseline justify-between gap-3",
                    span { id: "{slots_id}", class: "text-[13px] font-medium",
                        "Next free slots for everyone"
                    }
                    span { class: "text-muted-foreground text-xs", "Your time, CET" }
                }
                RadioGroup {
                    aria_labelledby: "{slots_id}",
                    value: slot_id().to_string(),
                    on_value_change: change_slot,
                    class: "flex flex-wrap gap-1.5",
                    for candidate in SLOTS {
                        label { key: "{candidate.id}", class: SLOT_CHIP,
                            RadioGroupItem { value: candidate.id, class: "sr-only" }
                            "{slot_line_of(candidate)}"
                        }
                    }
                }
            }
            div { class: "flex flex-col gap-2",
                span { class: "text-[13px] font-medium", "Duration" }
                ChoiceSegments {
                    label: "Duration",
                    value: duration(),
                    options: DURATIONS,
                    on_value_change: move |value: &'static str| duration.set(value),
                }
            }
            div { class: "flex flex-col gap-1.5",
                label { r#for: "{link_id}", class: "text-[13px] font-medium", "Meeting link" }
                div { class: "flex items-center gap-2",
                    div { class: "relative min-w-0 flex-1",
                        VideoIcon { class: LINK_ICON }
                        Input {
                            id: "{link_id}",
                            readonly: true,
                            value: MEETING_LINK,
                            class: "text-muted-foreground pl-8",
                        }
                    }
                    CopyButton {
                        text: link_text(),
                        size: ButtonSize::Icon,
                        aria_label: "Copy the meeting link",
                        announcement: "Meeting link copied",
                    }
                }
            }
            p { class: "flex items-start gap-2 text-[13px]",
                CalendarIcon { class: "text-muted-foreground mt-0.5 size-4 shrink-0" }
                Swap { swap_key: summary.clone(), kind: SwapKind::Label, "{summary}" }
            }
            ModalFooter {
                ModalCloseButton { r#type: "button", variant: ButtonVariant::Ghost, "Cancel" }
                ActionButton {
                    r#type: "submit",
                    state: action.state(),
                    idle_icon: rsx! {
                        CalendarCheckIcon {}
                    },
                    labels: SCHEDULE_LABELS,
                    disabled: is_schedule_disabled,
                }
            }
        }
    }
}

fn schedule_meeting(_: ()) -> Element {
    rsx! {
        ScheduleContent {}
    }
}

/// A meeting to schedule: attendees as chips, the free slots, a duration and
/// the meeting link, summed up in one line.
#[component]
pub fn Modal10() -> Element {
    rsx! {
        ModalPreview {
            trigger_label: "Open schedule a meeting",
            size: ModalSize::Md,
            content: schedule_meeting,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
