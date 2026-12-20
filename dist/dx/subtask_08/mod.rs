use std::cmp::Reverse;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlusIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    TravelGroup, use_entering_presence_list, use_layout_slide, use_position_travel,
    use_presence_list, use_row_presence, use_travel_group,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_timeouts::use_timeouts;
use crate::components::button::{Button, ButtonSize};
use crate::components::checkbox::Checkbox;
use crate::components::input::Input;
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};

use self::parts::motion_parts::{EASE_OUT_STRONG, RollingCount};
use self::parts::people::{CURRENT_USER_ID, actor_name_of, person_of};
use self::parts::subtask_parts::{PersonAvatar, StrikeTitle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OpenGroup {
    Prep,
    Launch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GroupId {
    Prep,
    Launch,
    Done,
}

#[derive(Clone, Debug, PartialEq)]
struct LiveItem {
    id: String,
    title: String,
    group: OpenGroup,
    added_by: &'static str,
    is_done: bool,
    done_by: Option<&'static str>,
    done_order: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Typing {
    person_id: &'static str,
    group: OpenGroup,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct GroupInfo {
    id: GroupId,
    name: &'static str,
    empty: &'static str,
}

const GROUPS: [GroupInfo; 3] = [
    GroupInfo {
        id: GroupId::Prep,
        name: "Prep",
        empty: "Nothing to prepare yet",
    },
    GroupInfo {
        id: GroupId::Launch,
        name: "Launch",
        empty: "Nothing planned for launch yet",
    },
    GroupInfo {
        id: GroupId::Done,
        name: "Done",
        empty: "Ticked items land here",
    },
];

const PREP_VALUE: &str = "prep";

const LAUNCH_VALUE: &str = "launch";

const MAX_ITEMS: usize = 9;

const FRESH_FOR_MS: u64 = 1800;

const LOOP_AFTER_MS: f64 = 2600.0;

const TRAVEL: Transition = Transition::spring(0.35, 0.0);

const INSTANT: Transition = Transition::Instant;

/// motion's own ease for a transition that gives only its length.
const EASE_IN_OUT: CubicBezier = CubicBezier::new(0.42, 0.0, 0.58, 1.0);

const TYPING_ENTER: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const TYPING_EXIT: Transition = Transition::tween(0.1, EASE_IN_OUT);

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const CHECKLIST: &str =
    "bg-foreground/[0.025] @container flex h-[27rem] w-full max-w-md flex-col rounded-xl p-1";

const ROW_LABEL: &str = "hover:bg-foreground/[0.03] group-data-[fresh=true]/row:bg-primary/10 flex h-9 cursor-pointer items-center gap-3 rounded-lg px-3 transition-colors duration-1000";

fn resting_item(
    id: &str,
    title: &str,
    group: OpenGroup,
    added_by: &'static str,
    done_by: Option<&'static str>,
) -> LiveItem {
    let is_done = done_by.is_some();
    let done_order = u32::from(is_done);
    LiveItem {
        id: id.to_string(),
        title: title.to_string(),
        group,
        added_by,
        is_done,
        done_by,
        done_order,
    }
}

fn resting_items() -> Vec<LiveItem> {
    vec![
        resting_item(
            "prep-notes",
            "Write the release notes",
            OpenGroup::Prep,
            "sana",
            None,
        ),
        resting_item(
            "prep-pricing",
            "Update the pricing page copy",
            OpenGroup::Prep,
            "leo",
            None,
        ),
        resting_item(
            "launch-email",
            "Schedule the announcement email",
            OpenGroup::Launch,
            "mei",
            None,
        ),
        resting_item(
            "prep-freeze",
            "Freeze the feature list",
            OpenGroup::Prep,
            "tomas",
            Some("tomas"),
        ),
    ]
}

fn add_segments() -> Vec<Segment> {
    vec![
        Segment::new(PREP_VALUE, "Prep"),
        Segment::new(LAUNCH_VALUE, "Launch"),
    ]
}

fn open_group_of(value: &str) -> OpenGroup {
    if value == LAUNCH_VALUE {
        return OpenGroup::Launch;
    }
    OpenGroup::Prep
}

fn open_group_value_of(group: OpenGroup) -> &'static str {
    match group {
        OpenGroup::Prep => PREP_VALUE,
        OpenGroup::Launch => LAUNCH_VALUE,
    }
}

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    TRAVEL
}

fn group_of(item: &LiveItem) -> GroupId {
    if item.is_done {
        return GroupId::Done;
    }
    match item.group {
        OpenGroup::Prep => GroupId::Prep,
        OpenGroup::Launch => GroupId::Launch,
    }
}

fn items_in_group(items: &[LiveItem], group: GroupId) -> Vec<LiveItem> {
    let in_group = items.iter().filter(|item| group_of(item) == group);
    let mut found: Vec<LiveItem> = in_group.cloned().collect();
    let is_done_group = group == GroupId::Done;
    if is_done_group {
        found.sort_by_key(|item| Reverse(item.done_order));
    }
    found
}

/// Where each item stands: its id and its group, as motion's
/// `layoutDependency` reads it.
fn signature_of(items: &[LiveItem]) -> String {
    let parts: Vec<String> = items.iter().map(signature_part_of).collect();
    parts.join("|")
}

fn signature_part_of(item: &LiveItem) -> String {
    let group = group_of(item);
    format!("{}:{group:?}", item.id)
}

fn meta_person_id_of(item: &LiveItem) -> &'static str {
    let done_by = item.done_by.filter(|_| item.is_done);
    done_by.unwrap_or(item.added_by)
}

fn meta_label_of(item: &LiveItem) -> String {
    let person_id = meta_person_id_of(item);
    let name = actor_name_of(person_id);
    if item.is_done {
        return format!("Ticked by {name}");
    }
    format!("Added by {name}")
}

fn short_name_of(person_id: &str) -> &'static str {
    let is_current_user = person_id == CURRENT_USER_ID;
    if is_current_user {
        return "You";
    }
    person_of(person_id).first_name
}

fn without_oldest(items: &[LiveItem]) -> Vec<LiveItem> {
    let mut candidates = items.iter();
    let oldest_done = candidates.find(|item| item.is_done);
    let dropped = oldest_done.or(items.first());
    let dropped_id = dropped.map(|item| item.id.clone());
    let kept = items
        .iter()
        .filter(|item| Some(&item.id) != dropped_id.as_ref());
    kept.cloned().collect()
}

fn with_cap(items: Vec<LiveItem>) -> Vec<LiveItem> {
    let fits = items.len() <= MAX_ITEMS;
    if fits {
        return items;
    }
    without_oldest(&items)
}

fn group_name_of(group: OpenGroup) -> &'static str {
    match group {
        OpenGroup::Launch => "Launch",
        OpenGroup::Prep => "Prep",
    }
}

/// The item with `id` ticked by `person_id` as the `order`th tick, or
/// opened again when it was done.
fn with_ticked(items: &[LiveItem], id: &str, person_id: &'static str, order: u32) -> Vec<LiveItem> {
    let mut next = items.to_vec();
    for item in &mut next {
        let is_target = item.id == id;
        if !is_target {
            continue;
        }
        let was_done = item.is_done;
        item.is_done = !was_done;
        if was_done {
            item.done_by = None;
            item.done_order = 0;
            continue;
        }
        item.done_by = Some(person_id);
        item.done_order = order;
    }
    next
}

fn done_count_of(items: &[LiveItem]) -> usize {
    let done = items.iter().filter(|item| item.is_done);
    done.count()
}

fn item_by_id(items: &[LiveItem], id: &str) -> Option<LiveItem> {
    let mut candidates = items.iter();
    let found = candidates.find(|item| item.id == id);
    found.cloned()
}

fn is_fresh_id(fresh_id: Option<&str>, id: &str) -> bool {
    fresh_id == Some(id)
}

/// A fresh item fades in; the others are drawn at once.
fn arrival_of(is_fresh: bool, transition: Transition) -> PresenceMotion {
    let mut initial = SHOWN;
    if is_fresh {
        initial = Target {
            opacity: Some(0.0),
            ..Target::NONE
        };
    }
    PresenceMotion {
        initial,
        animate: SHOWN,
        exit: SHOWN,
        transition,
        delay: 0.0,
        exit_transition: INSTANT,
        exit_delay: 0.0,
    }
}

fn enter_scale_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 1.0;
    }
    0.96
}

fn typing_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let scale = enter_scale_of(should_reduce_motion);
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            y: Some(4.0),
            scale: Some(scale),
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            y: Some(0.0),
            scale: Some(1.0),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            ..Target::NONE
        },
        transition: TYPING_ENTER,
        delay: 0.0,
        exit_transition: TYPING_EXIT,
        exit_delay: 0.0,
    }
}

fn key_of_typing(typing: &Typing) -> &'static str {
    typing.person_id
}

#[component]
fn RowBody(
    item: LiveItem,
    is_fresh: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
    slide: LayoutSlide,
    travel: TravelGroup,
    on_toggle: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = travel_of(should_reduce_motion());
    let travel_group = travel.part(&item.id);
    let moved = use_position_travel(travel_group, transition);
    let presence = use_row_presence(presence, motion);
    let meta_person = person_of(meta_person_id_of(&item));
    let short_name = short_name_of(meta_person_id_of(&item));
    let meta_label = meta_label_of(&item);
    let fresh_text = is_fresh.to_string();
    let id = item.id.clone();
    rsx! {
        li {
            "data-fresh": fresh_text,
            class: "group/row",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            "data-ndekoui-travel": moved.mark(),
            "data-ndekoui-slide-item": slide.mark(),
            onmounted: move |event: MountedEvent| {
                presence.on_mounted(event.clone());
                moved.on_mounted(event.clone());
                slide.on_mounted(event);
            },
            label { class: ROW_LABEL,
                Checkbox {
                    checked: item.is_done,
                    on_checked_change: move |_: bool| on_toggle.call(id.clone()),
                }
                StrikeTitle { title: item.title.clone(), is_done: item.is_done }
                span {
                    aria_label: meta_label,
                    class: "text-muted-foreground ms-auto flex shrink-0 items-center gap-1.5 text-xs",
                    PersonAvatar { person: meta_person }
                    span { class: "hidden max-w-16 truncate @xs:inline", "{short_name}" }
                }
            }
        }
    }
}

/// One item of a group: it travels in from another group, and a fresh one
/// fades in.
#[component]
fn LiveRow(
    item: LiveItem,
    is_fresh: bool,
    slide: LayoutSlide,
    travel: TravelGroup,
    on_toggle: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let was_fresh = use_hook(|| is_fresh);
    let transition = travel_of(should_reduce_motion());
    let motion = arrival_of(was_fresh, transition);
    let keys = [item.id.clone()];
    let list = use_entering_presence_list(&keys, String::clone, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        for row in rows {
            RowBody {
                key: "{row.key}",
                item: item.clone(),
                is_fresh,
                presence: row.presence,
                motion,
                slide,
                travel,
                on_toggle,
            }
        }
    }
}

#[component]
fn Group(
    info: GroupInfo,
    items: Vec<LiveItem>,
    fresh_id: Option<String>,
    slide: LayoutSlide,
    travel: TravelGroup,
    on_toggle: EventHandler<String>,
) -> Element {
    let in_group = items_in_group(&items, info.id);
    let count = in_group.len();
    let has_items = count > 0;
    rsx! {
        section { aria_label: info.name, class: "flex flex-col",
            div {
                class: "flex h-7 items-center justify-between px-3",
                "data-ndekoui-slide-item": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                h3 { class: "text-muted-foreground text-xs font-medium", {info.name} }
                span { class: "text-muted-foreground text-xs",
                    RollingCount { value: count }
                }
            }
            ul {
                for item in in_group {
                    LiveRow {
                        key: "{item.id}",
                        is_fresh: is_fresh_id(fresh_id.as_deref(), &item.id),
                        item,
                        slide,
                        travel,
                        on_toggle,
                    }
                }
            }
            if !has_items {
                p { class: "text-muted-foreground px-3 py-2 text-[13px]", {info.empty} }
            }
        }
    }
}

#[component]
fn TypingRow(typing: Typing, presence: PresenceRow) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = typing_motion_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let person = person_of(typing.person_id);
    let short_name = short_name_of(typing.person_id);
    let group_name = group_name_of(typing.group);
    rsx! {
        span {
            class: "text-muted-foreground flex items-center gap-1.5 text-xs",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            PersonAvatar { person }
            "{short_name}"
            " is adding to"
            " "
            "{group_name}"
        }
    }
}

#[component]
fn TypingStrip(typing: Option<Typing>) -> Element {
    let typings: Vec<Typing> = typing.into_iter().collect();
    let list = use_presence_list(&typings, key_of_typing, PresenceMode::PopLayout);
    let rows = list.rows();
    rsx! {
        div { class: "flex h-6 items-center px-3",
            for row in rows {
                TypingRow {
                    key: "{row.key}",
                    typing: row.item,
                    presence: row.presence,
                }
            }
        }
    }
}

/// A shared checklist that others fill while you watch: their items
/// arrive, ticked items travel to Done, and the groups make room.
#[component]
pub fn Subtask08() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut items = use_signal(resting_items);
    let mut typing = use_signal(|| None::<Typing>);
    let mut fresh_id = use_signal(|| None::<String>);
    let mut draft = use_signal(String::new);
    let mut add_group = use_signal(|| OpenGroup::Prep);
    let mut announcement = use_signal(String::new);
    let mut added_count = use_hook(|| CopyValue::new(0_u32));
    let mut tick_count = use_hook(|| CopyValue::new(1_u32));
    let timeouts = use_timeouts();
    let slide = use_layout_slide();
    let travel = use_travel_group();
    let reduce = should_reduce_motion();
    let transition = travel_of(reduce);
    let signature = signature_of(&items.read());
    // Before the render changes the page, the rows measure where they stand.
    slide.follow(&signature, &transition, reduce);
    let mut add_item = move |title: String, group: OpenGroup, person_id: &'static str| {
        let number = *added_count.peek() + 1;
        added_count.set(number);
        let id = format!("live-{number}");
        let item = LiveItem {
            id: id.clone(),
            title,
            group,
            added_by: person_id,
            is_done: false,
            done_by: None,
            done_order: 0,
        };
        let mut next = items.peek().clone();
        next.push(item);
        items.set(with_cap(next));
        typing.set(None);
        fresh_id.set(Some(id));
        timeouts.schedule(move || fresh_id.set(None), FRESH_FOR_MS);
    };
    let mut set_ticked = move |id: &str, person_id: &'static str| {
        let order = *tick_count.peek() + 1;
        tick_count.set(order);
        let next = with_ticked(&items.peek(), id, person_id, order);
        items.set(next);
    };
    let toggle_from_person = move |id: String| {
        let item = item_by_id(&items.peek(), &id);
        set_ticked(&id, CURRENT_USER_ID);
        let Some(item) = item else {
            return;
        };
        if item.is_done {
            announcement.set(format!("{} is open again", item.title));
            return;
        }
        announcement.set(format!("{} moved to Done", item.title));
    };
    let submit_draft = move |event: FormEvent| {
        event.prevent_default();
        let title = draft.peek().trim().to_string();
        let is_empty = title.is_empty();
        if is_empty {
            return;
        }
        let group = *add_group.peek();
        add_item(title.clone(), group, CURRENT_USER_ID);
        draft.set(String::new());
        let group_name = group_name_of(group);
        announcement.set(format!("{title} added to {group_name}"));
    };
    let autoplay = use_autoplay(
        vec![
            AutoplayStep::new(2200.0, move || {
                let shown = Typing {
                    person_id: "leo",
                    group: OpenGroup::Launch,
                };
                typing.set(Some(shown));
            }),
            AutoplayStep::new(1100.0, move || {
                add_item(
                    "Confirm the status page text".to_string(),
                    OpenGroup::Launch,
                    "leo",
                );
            }),
            AutoplayStep::new(1800.0, move || set_ticked("prep-notes", "sana")),
            AutoplayStep::new(1600.0, move || {
                let shown = Typing {
                    person_id: "mei",
                    group: OpenGroup::Prep,
                };
                typing.set(Some(shown));
            }),
            AutoplayStep::new(1000.0, move || {
                add_item("Book the launch call".to_string(), OpenGroup::Prep, "mei");
            }),
            AutoplayStep::new(1800.0, move || set_ticked("launch-email", "tomas")),
            AutoplayStep::new(1800.0, move || set_ticked("prep-pricing", "sana")),
            AutoplayStep::new(1600.0, || {}),
        ],
        AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(move || {
                timeouts.clear_all();
                items.set(resting_items());
                typing.set(None);
                fresh_id.set(None);
            }),
    );
    let kept = use_kept_height();
    let all_items = items();
    let done_count = done_count_of(&all_items);
    let total = all_items.len();
    let fresh = fresh_id();
    let chosen_group = add_group();
    let group_value = open_group_value_of(chosen_group);
    let placeholder = format!("Add to {}", group_name_of(chosen_group));
    let is_draft_empty = draft.read().trim().is_empty();
    rsx! {
        div {
            class: CHECKLIST,
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            div { class: "flex items-baseline justify-between gap-2 px-3 pt-2 pb-1",
                h3 { class: "text-sm font-medium", "Launch checklist" }
                span { class: "text-muted-foreground text-xs",
                    RollingCount { value: done_count }
                    " of "
                    "{total}"
                    " done"
                }
            }
            div { class: "min-h-0 flex-1 overflow-y-auto",
                for info in GROUPS {
                    Group {
                        key: "{info.name}",
                        info,
                        items: all_items.clone(),
                        fresh_id: fresh.clone(),
                        slide,
                        travel,
                        on_toggle: toggle_from_person,
                    }
                }
            }
            TypingStrip { typing: typing() }
            form {
                onsubmit: submit_draft,
                class: "flex flex-wrap items-center gap-2 px-2 pt-1 pb-2",
                Input {
                    aria_label: "New item",
                    placeholder,
                    value: draft(),
                    on_value_change: move |value: String| draft.set(value),
                    class: "min-w-40 flex-1",
                }
                Segments {
                    label: "Group",
                    value: group_value,
                    segments: add_segments(),
                    on_value_change: move |value: String| add_group.set(open_group_of(&value)),
                }
                Button {
                    r#type: "submit",
                    size: ButtonSize::Icon,
                    aria_label: "Add item",
                    disabled: is_draft_empty,
                    class: "shrink-0",
                    PlusIcon {}
                }
            }
            LiveRegion { message: announcement() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
