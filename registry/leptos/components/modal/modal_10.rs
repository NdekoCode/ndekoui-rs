use std::borrow::Cow;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CalendarCheckIcon, CalendarIcon, PlusIcon, VideoIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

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
use super::parts::motion::{SwapKind, chip_variants_of, use_slid_list};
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

#[component]
fn AttendeeChip(
    person: Person,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let first_name = first_name_of(&person);
    let remove_label = remove_label_of(&person);
    let remove = move |_| on_remove.run(person.id);
    view! {
        <li class="flex" style=move || presence.style() node_ref=presence.node()>
            <Badge variant=BadgeVariant::Secondary class=ATTENDEE_BADGE>
                <Avatar class="size-5" seed=person.name />
                {first_name}
                <button type="button" aria-label=remove_label on:click=remove class=REMOVE_BUTTON>
                    <XIcon class="size-3" />
                </button>
            </Badge>
        </li>
    }
}

fn candidate_item_of(person: Person, on_add: Callback<&'static str>) -> impl IntoView {
    let add = Callback::new(move |_: ev::MouseEvent| on_add.run(person.id));
    view! {
        <DropdownMenuItem on_click=add>
            <PersonAvatar person=person size=AvatarSize::Sm />
            {person.name}
        </DropdownMenuItem>
    }
}

#[component]
fn AddAttendeeSlot(
    #[prop(into)] candidates: Signal<Vec<Person>>,
    on_add: Callback<&'static str>,
) -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger attr:aria-label="Add an attendee" class=ADD_TRIGGER>
                <PlusIcon class="size-3.5" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-56">
                <DropdownMenuLabel>"Invite to the meeting"</DropdownMenuLabel>
                <For each=move || candidates.get() key=|person| person.id let:person>
                    {candidate_item_of(person, on_add)}
                </For>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn ScheduleContent() -> impl IntoView {
    let title = RwSignal::new(FIRST_TITLE.to_string());
    let attendee_ids = RwSignal::new(FIRST_ATTENDEES.to_vec());
    let slot_id = RwSignal::new(SLOTS[0].id);
    let duration = RwSignal::new(FIRST_DURATION);
    let action = use_timed_action();
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || chip_variants_of(should_reduce_motion.get()));
    let title_id = use_id();
    let title_for = title_id.clone();
    let attendees_id = use_id();
    let attendees_by = attendees_id.clone();
    let slots_id = use_id();
    let slots_by = slots_id.clone();
    let link_id = use_id();
    let link_for = link_id.clone();
    let attendees = Memo::new(move |_| attendee_ids.with(|ids| attendees_of(ids)));
    let candidates = Memo::new(move |_| attendee_ids.with(|ids| candidates_of(ids)));
    let slide = use_layout_slide();
    let drawn = use_slid_list(attendees, slide, CHIP_SLIDE, should_reduce_motion);
    let chips = use_presence_list(drawn, |person: &Person| person.id, PresenceMode::PopLayout);
    let has_candidates = move || candidates.with(|people| !people.is_empty());
    let summary = Signal::derive(move || {
        let slot = slot_by_id(slot_id.get());
        let attendee_count = attendees.with(Vec::len);
        summary_of(slot, duration.get(), attendee_count)
    });
    let is_schedule_disabled = Signal::derive(move || {
        let state = action.state().get();
        let is_idle = state == ActionState::Idle;
        let attendee_count = attendees.with(Vec::len);
        let is_ready = title.with(|text| is_ready_of(text, attendee_count));
        is_idle && !is_ready
    });
    let title_value = Signal::derive(move || title.get());
    let slot_value = Signal::derive(move || slot_id.get().to_string());
    let duration_value = Signal::derive(move || duration.get());
    let change_title = Callback::new(move |text: String| title.set(text));
    let add_attendee = Callback::new(move |person_id: &'static str| {
        attendee_ids.update(|ids| ids.push(person_id));
    });
    let remove_attendee = Callback::new(move |person_id: &'static str| {
        attendee_ids.update(|ids| ids.retain(|id| *id != person_id));
    });
    let change_slot = move |value: String| {
        let picked = slot_matching(&value);
        if let Some(picked) = picked {
            slot_id.set(picked.id);
        }
    };
    let change_duration = Callback::new(move |value: &'static str| duration.set(value));
    let schedule = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let attendee_count = attendees.with_untracked(Vec::len);
        let is_ready = title.with_untracked(|text| is_ready_of(text, attendee_count));
        if !is_ready {
            return;
        }
        action.run(|| {});
    };
    view! {
        <form on:submit=schedule class="flex flex-col gap-5">
            <ModalHeader>
                <ModalTitle>"Schedule a meeting"</ModalTitle>
                <ModalDescription>
                    "Everyone gets an invitation with the link and the agenda"
                </ModalDescription>
            </ModalHeader>
            <div class="flex flex-col gap-1.5">
                <label for=title_for class="text-[13px] font-medium">
                    "Title"
                </label>
                <Input id=title_id value=title_value on_value_change=change_title />
            </div>
            <div class="flex flex-col gap-2">
                <span id=attendees_id class="text-[13px] font-medium">
                    "Attendees"
                </span>
                <ul aria-labelledby=attendees_by class=ATTENDEE_LIST node_ref=slide.node()>
                    <For each=move || chips.rows() key=|row| row.key let:row>
                        <AttendeeChip
                            person=row.item
                            presence=row.presence
                            motion=variants
                            on_remove=remove_attendee
                        />
                    </For>
                    <Show when=has_candidates>
                        <li class="flex">
                            <AddAttendeeSlot candidates=candidates on_add=add_attendee />
                        </li>
                    </Show>
                </ul>
            </div>
            <div class="flex flex-col gap-2">
                <div class="flex items-baseline justify-between gap-3">
                    <span id=slots_id class="text-[13px] font-medium">
                        "Next free slots for everyone"
                    </span>
                    <span class="text-muted-foreground text-xs">"Your time, CET"</span>
                </div>
                <RadioGroup
                    attr:aria-labelledby=slots_by
                    value=slot_value
                    on_value_change=change_slot
                    class="flex flex-wrap gap-1.5"
                >
                    <For each=move || SLOTS key=|slot| slot.id let:slot>
                        <label class=SLOT_CHIP>
                            <RadioGroupItem value=slot.id class="sr-only" />
                            {slot_line_of(slot)}
                        </label>
                    </For>
                </RadioGroup>
            </div>
            <div class="flex flex-col gap-2">
                <span class="text-[13px] font-medium">"Duration"</span>
                <ChoiceSegments
                    label="Duration"
                    value=duration_value
                    options=DURATIONS
                    on_value_change=change_duration
                />
            </div>
            <div class="flex flex-col gap-1.5">
                <label for=link_for class="text-[13px] font-medium">
                    "Meeting link"
                </label>
                <div class="flex items-center gap-2">
                    <div class="relative min-w-0 flex-1">
                        <VideoIcon class=LINK_ICON />
                        <Input
                            id=link_id
                            attr:readonly=true
                            value=MEETING_LINK.to_string()
                            class="text-muted-foreground pl-8"
                        />
                    </div>
                    <CopyButton
                        text=link_text()
                        size=ButtonSize::Icon
                        aria_label="Copy the meeting link"
                        announcement="Meeting link copied"
                    />
                </div>
            </div>
            <p class="flex items-start gap-2 text-[13px]">
                <CalendarIcon class="text-muted-foreground mt-0.5 size-4 shrink-0" />
                <Swap swap_key=summary kind=SwapKind::Label>
                    {move || summary.get()}
                </Swap>
            </p>
            <ModalFooter>
                <ModalCloseButton r#type="button" variant=ButtonVariant::Ghost>
                    "Cancel"
                </ModalCloseButton>
                <ActionButton
                    r#type="submit"
                    state=action.state()
                    labels=SCHEDULE_LABELS
                    idle_icon=|| view! { <CalendarCheckIcon /> }
                    disabled=is_schedule_disabled
                />
            </ModalFooter>
        </form>
    }
}

/// A meeting to schedule: attendees as chips, the free slots, a duration and
/// the meeting link, summed up in one line.
#[component]
pub fn Modal10() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open schedule a meeting" size=ModalSize::Md>
            <ScheduleContent />
        </ModalPreview>
    }
}
