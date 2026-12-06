use std::cmp::Reverse;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::PlusIcon;
use ndekoui_leptos::motion::{
    BothNodes, CubicBezier, LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Target,
    Transition, TravelGroup, use_entering_presence_list, use_layout_slide, use_position_travel,
    use_presence_list, use_row_presence, use_travel_group,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::motion_parts::{EASE_OUT_STRONG, RollingCount};
use super::parts::people::{CURRENT_USER_ID, actor_name_of, person_of};
use super::parts::subtask_parts::{PersonAvatar, StrikeTitle};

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

/// The person typing, as the rows of a list of at most one.
fn typings_of(typing: Option<Typing>) -> Vec<Typing> {
    typing.into_iter().collect()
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

/// Follows the item with the row's id, and keeps the last one once it
/// leaves, as a row keeps its first item.
fn use_live_item(items: RwSignal<Vec<LiveItem>>, first: LiveItem) -> Memo<LiveItem> {
    let id = first.id.clone();
    Memo::new(move |previous: Option<&LiveItem>| {
        let found = items.with(|all| item_by_id(all, &id));
        let kept = previous.cloned().unwrap_or_else(|| first.clone());
        found.unwrap_or(kept)
    })
}

/// What the checklist shares with its rows.
#[derive(Clone, Copy)]
struct Checklist {
    items: RwSignal<Vec<LiveItem>>,
    fresh_id: RwSignal<Option<String>>,
    slide: LayoutSlide,
    travel: TravelGroup,
    on_toggle: Callback<String>,
}

#[component]
fn RowBody(
    item: Memo<LiveItem>,
    presence: PresenceRow,
    checklist: Checklist,
    motion: PresenceMotion,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || travel_of(should_reduce_motion.get()));
    let item_id = item.with_untracked(|current| current.id.clone());
    let travel_group = checklist.travel.part(&item_id);
    let moved = use_position_travel(travel_group, transition);
    let presence = use_row_presence(presence, motion);
    let nodes = BothNodes(
        moved.node(),
        BothNodes(checklist.slide.item(), presence.node()),
    );
    let is_fresh = move || {
        checklist
            .fresh_id
            .with(|fresh| is_fresh_id(fresh.as_deref(), &item_id))
    };
    let fresh_text = move || is_fresh().to_string();
    let title = Signal::derive(move || item.with(|current| current.title.clone()));
    let is_done = Signal::derive(move || item.with(|current| current.is_done));
    let checked = Signal::derive(move || is_done.get());
    let meta_label = move || item.with(meta_label_of);
    let meta_person = move || item.with(|current| person_of(meta_person_id_of(current)));
    let short_name = move || item.with(|current| short_name_of(meta_person_id_of(current)));
    let toggle = Callback::new(move |_: bool| {
        let id = item.with_untracked(|current| current.id.clone());
        checklist.on_toggle.run(id);
    });
    let avatar = move || {
        let person = meta_person();
        view! { <PersonAvatar person=person /> }
    };
    view! {
        <li
            node_ref=nodes
            data-fresh=fresh_text
            class="group/row"
            style=move || presence.style()
        >
            <label class=ROW_LABEL>
                <Checkbox checked=checked on_checked_change=toggle />
                <StrikeTitle title=title is_done=is_done />
                <span
                    aria-label=meta_label
                    class="text-muted-foreground ms-auto flex shrink-0 items-center gap-1.5 text-xs"
                >
                    {avatar}
                    <span class="hidden max-w-16 truncate @xs:inline">{short_name}</span>
                </span>
            </label>
        </li>
    }
}

/// One item of a group: it travels in from another group, and a fresh one
/// fades in.
#[component]
fn LiveRow(first: LiveItem, checklist: Checklist) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let item = use_live_item(checklist.items, first.clone());
    let is_fresh = checklist
        .fresh_id
        .with_untracked(|fresh| is_fresh_id(fresh.as_deref(), &first.id));
    let transition = travel_of(should_reduce_motion.get_untracked());
    let motion = arrival_of(is_fresh, transition);
    let keys = vec![first.id];
    let rows = use_entering_presence_list(keys, String::clone, PresenceMode::Sync);
    view! {
        <For each=move || rows.rows() key=|row| row.key.clone() let:row>
            <RowBody item=item presence=row.presence checklist=checklist motion=motion />
        </For>
    }
}

#[component]
fn Group(info: GroupInfo, checklist: Checklist) -> impl IntoView {
    let in_group = Memo::new(move |_| checklist.items.with(|all| items_in_group(all, info.id)));
    let count = Signal::derive(move || in_group.with(Vec::len));
    let has_items = move || count.get() > 0;
    view! {
        <section aria-label=info.name class="flex flex-col">
            <div node_ref=checklist.slide.item() class="flex h-7 items-center justify-between px-3">
                <h3 class="text-muted-foreground text-xs font-medium">{info.name}</h3>
                <span class="text-muted-foreground text-xs">
                    <RollingCount value=count />
                </span>
            </div>
            <ul>
                <For each=move || in_group.get() key=|item| item.id.clone() let:item>
                    <LiveRow first=item checklist=checklist />
                </For>
            </ul>
            <Show when=move || !has_items()>
                <p class="text-muted-foreground px-3 py-2 text-[13px]">{info.empty}</p>
            </Show>
        </section>
    }
}

#[component]
fn TypingRow(typing: Typing, presence: PresenceRow) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || typing_motion_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let person = person_of(typing.person_id);
    let short_name = short_name_of(typing.person_id);
    let group_name = group_name_of(typing.group);
    view! {
        <span
            class="text-muted-foreground flex items-center gap-1.5 text-xs"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <PersonAvatar person=person />
            {short_name}
            " is adding to"
            " "
            {group_name}
        </span>
    }
}

#[component]
fn TypingStrip(typing: RwSignal<Option<Typing>>) -> impl IntoView {
    let typings = Signal::derive(move || typings_of(typing.get()));
    let rows = use_presence_list(
        typings,
        |shown: &Typing| shown.person_id,
        PresenceMode::PopLayout,
    );
    view! {
        <div class="flex h-6 items-center px-3">
            <For each=move || rows.rows() key=|row| row.key let:row>
                <TypingRow typing=row.item presence=row.presence />
            </For>
        </div>
    }
}

/// A shared checklist that others fill while you watch: their items
/// arrive, ticked items travel to Done, and the groups make room.
#[component]
pub fn Subtask08() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let items = RwSignal::new(resting_items());
    let typing = RwSignal::new(None::<Typing>);
    let fresh_id = RwSignal::new(None::<String>);
    let draft = RwSignal::new(String::new());
    let add_group = RwSignal::new(OpenGroup::Prep);
    let announcement = RwSignal::new(String::new());
    let added_count = StoredValue::new(0_u32);
    let tick_count = StoredValue::new(1_u32);
    let timeouts = use_timeouts();
    let slide = use_layout_slide();
    let travel = use_travel_group();
    // The rows measure where they stand before the list changes.
    let change_items = move |change: &dyn Fn(&[LiveItem]) -> Vec<LiveItem>| {
        let reduce = should_reduce_motion.get_untracked();
        let transition = travel_of(reduce);
        slide.slide_on_change(transition, reduce);
        items.update(|current| *current = change(current));
    };
    let add_item = move |title: String, group: OpenGroup, person_id: &'static str| {
        added_count.update_value(|count| *count += 1);
        let number = added_count.get_value();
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
        change_items(&|current| {
            let mut next = current.to_vec();
            next.push(item.clone());
            with_cap(next)
        });
        typing.set(None);
        fresh_id.set(Some(id));
        timeouts.schedule(move || fresh_id.set(None), FRESH_FOR_MS);
    };
    let set_ticked = move |id: &str, person_id: &'static str| {
        tick_count.update_value(|count| *count += 1);
        let order = tick_count.get_value();
        change_items(&|current| with_ticked(current, id, person_id, order));
    };
    let toggle_from_person = Callback::new(move |id: String| {
        let item = items.with_untracked(|all| item_by_id(all, &id));
        set_ticked(&id, CURRENT_USER_ID);
        let Some(item) = item else {
            return;
        };
        if item.is_done {
            announcement.set(format!("{} is open again", item.title));
            return;
        }
        announcement.set(format!("{} moved to Done", item.title));
    });
    let submit_draft = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let title = draft.with_untracked(|text| text.trim().to_string());
        let is_empty = title.is_empty();
        if is_empty {
            return;
        }
        let group = add_group.get_untracked();
        add_item(title.clone(), group, CURRENT_USER_ID);
        draft.set(String::new());
        let group_name = group_name_of(group);
        announcement.set(format!("{title} added to {group_name}"));
    };
    let start_over = move || {
        timeouts.clear_all();
        change_items(&|_| resting_items());
        typing.set(None);
        fresh_id.set(None);
    };
    let steps = vec![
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
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(start_over);
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let checklist = Checklist {
        items,
        fresh_id,
        slide,
        travel,
        on_toggle: toggle_from_person,
    };
    let done_count = Signal::derive(move || items.with(|all| done_count_of(all)));
    let total = move || items.with(Vec::len);
    let group_value = Signal::derive(move || open_group_value_of(add_group.get()).to_string());
    let change_group = Callback::new(move |value: String| add_group.set(open_group_of(&value)));
    let placeholder = move || format!("Add to {}", group_name_of(add_group.get()));
    let draft_value = Signal::derive(move || draft.get());
    let change_draft = Callback::new(move |value: String| draft.set(value));
    let is_draft_empty = Signal::derive(move || draft.with(|text| text.trim().is_empty()));
    let message = Signal::derive(move || announcement.get());
    let checklist_view = view! {
        <div class="min-h-0 flex-1 overflow-y-auto">
            <For each=move || GROUPS key=|info| info.name let:info>
                <Group info=info checklist=checklist />
            </For>
        </div>
    }
    .into_any();
    let form = view! {
        <form on:submit=submit_draft class="flex flex-wrap items-center gap-2 px-2 pt-1 pb-2">
            <Input
                attr:aria-label="New item"
                attr:placeholder=placeholder
                value=draft_value
                on_value_change=change_draft
                class="min-w-40 flex-1"
            />
            <Segments
                label="Group"
                value=group_value
                segments=add_segments()
                on_value_change=change_group
            />
            <Button
                r#type="submit"
                size=ButtonSize::Icon
                attr:aria-label="Add item"
                disabled=is_draft_empty
                class="shrink-0"
            >
                <PlusIcon />
            </Button>
        </form>
    }
    .into_any();
    view! {
        <div node_ref=autoplay.node_ref class=CHECKLIST>
            <div class="flex items-baseline justify-between gap-2 px-3 pt-2 pb-1">
                <h3 class="text-sm font-medium">"Launch checklist"</h3>
                <span class="text-muted-foreground text-xs">
                    <RollingCount value=done_count />
                    " of "
                    {total}
                    " done"
                </span>
            </div>
            {checklist_view}
            <TypingStrip typing=typing />
            {form}
            <LiveRegion message=message />
        </div>
    }
}
