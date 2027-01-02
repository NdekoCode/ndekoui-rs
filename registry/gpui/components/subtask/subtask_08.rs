use std::cmp::Reverse;

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::motion::{
    CubicBezier, LayoutSlide, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    TravelGroup, use_entering_presence_list, use_layout_slide, use_position_travel,
    use_presence_list, use_row_presence, use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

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

const EASE_IN_OUT: CubicBezier = CubicBezier::new(0.42, 0.0, 0.58, 1.0);

const TYPING_ENTER: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const TYPING_EXIT: Transition = Transition::tween(0.1, EASE_IN_OUT);

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

fn checklist_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .container()
        .flex()
        .h(rems(27.0))
        .w_full()
        .max_w(rems(28.0))
        .flex_col()
        .rounded(theme().radius_xl)
        .p_1()
}

fn row_label_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .transition(Moves::COLORS, 1000, Curve::Default)
        .group_data("row", "fresh=true", |look| {
            look.bg(theme().primary.opacity(0.1))
        })
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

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

#[allow(dead_code)]
struct RowBody {
    key: Key,
    item: LiveItem,
    is_fresh: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
    slide: LayoutSlide,
    travel: TravelGroup,
    on_toggle: EventHandler<String>,
}

component!(RowBody);

#[allow(dead_code)]
impl RowBody {
    #[track_caller]
    pub fn new(
        item: LiveItem,
        presence: PresenceRow,
        motion: PresenceMotion,
        slide: LayoutSlide,
        travel: TravelGroup,
    ) -> Self {
        Self {
            key: Key::here(),
            item,
            is_fresh: false,
            presence,
            motion,
            slide,
            travel,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_fresh(mut self, is_fresh: bool) -> Self {
        self.is_fresh = is_fresh;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for RowBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            is_fresh,
            presence,
            motion,
            travel,
            on_toggle,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let transition = travel_of(should_reduce_motion());
        let travel_group = travel.part(&item.id);
        let moved = use_position_travel(window, cx, travel_group, transition);
        let presence = use_row_presence(window, cx, presence, motion);
        let meta_person = person_of(meta_person_id_of(&item));
        let short_name = short_name_of(meta_person_id_of(&item));
        let meta_label = meta_label_of(&item);
        let fresh_text = is_fresh.to_string();
        let id = item.id.clone();
        div()
            .look(cn([Look::new().group("row"), presence.look()]))
            .data(format!("fresh={fresh_text}"), true)
            .child(
                html::label()
                    .look(row_label_look())
                    .child(
                        Checkbox::new()
                            .checked(item.is_done)
                            .on_checked_change(move |_: bool| on_toggle.call(id.clone())),
                    )
                    .child(
                        StrikeTitle::new()
                            .title(item.title.clone())
                            .is_done(item.is_done),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_auto()
                                    .flex()
                                    .flex_shrink_0()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .aria_label(meta_label)
                            .child(PersonAvatar::new(meta_person))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hidden()
                                            .max_w_16()
                                            .truncate()
                                            .at_container(px(320.0), |look| look.block()),
                                    )
                                    .child(short_name),
                            ),
                    ),
            )
            .carried(presence)
            .carried(moved)
    }
}

struct LiveRow {
    key: Key,
    item: LiveItem,
    is_fresh: bool,
    slide: LayoutSlide,
    travel: TravelGroup,
    on_toggle: EventHandler<String>,
}

roots!(LiveRow);

impl LiveRow {
    #[track_caller]
    pub fn new(item: LiveItem, slide: LayoutSlide, travel: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            item,
            is_fresh: false,
            slide,
            travel,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_fresh(mut self, is_fresh: bool) -> Self {
        self.is_fresh = is_fresh;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderRoots for LiveRow {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            item,
            is_fresh,
            slide,
            travel,
            on_toggle,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let was_fresh = use_hook(window, cx, || is_fresh);
        let transition = travel_of(should_reduce_motion());
        let motion = arrival_of(was_fresh, transition);
        let keys = [item.id.clone()];
        let list = use_entering_presence_list(window, cx, &keys, String::clone, PresenceMode::Sync);
        let rows = list.rows();
        Roots::new().children(rows.into_iter().map(|row| {
            RowBody::new(item.clone(), row.presence, motion, slide, travel)
                .key(row.key.to_string())
                .is_fresh(is_fresh)
                .on_toggle({
                    let on_toggle = on_toggle.clone();
                    move |event| on_toggle.call(event)
                })
        }))
    }
}

struct Group {
    key: Key,
    info: GroupInfo,
    items: Vec<LiveItem>,
    fresh_id: Option<String>,
    slide: LayoutSlide,
    travel: TravelGroup,
    on_toggle: EventHandler<String>,
}

component!(Group);

impl Group {
    #[track_caller]
    pub fn new(
        info: GroupInfo,
        items: Vec<LiveItem>,
        slide: LayoutSlide,
        travel: TravelGroup,
    ) -> Self {
        Self {
            key: Key::here(),
            info,
            items,
            fresh_id: None,
            slide,
            travel,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn fresh_id(mut self, fresh_id: impl Into<String>) -> Self {
        self.fresh_id = Some(fresh_id.into());
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for Group {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            info,
            items,
            fresh_id,
            slide,
            travel,
            on_toggle,
            ..
        } = self;

        let in_group = items_in_group(&items, info.id);
        let count = in_group.len();
        let has_items = count > 0;
        div()
            .look(Look::new().flex().flex_col())
            .role(Role::Region)
            .aria_label(info.name)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .px_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(info.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(RollingCount::new().value(count)),
                    ),
            )
            .child(div().look(Look::new()).role(Role::List).children(
                in_group.into_iter().flat_map(|item| {
                    LiveRow::new(item.clone(), slide, travel)
                        .key(item.id.clone())
                        .is_fresh(is_fresh_id(fresh_id.as_deref(), &item.id))
                        .on_toggle({
                            let on_toggle = on_toggle.clone();
                            move |event| on_toggle.call(event)
                        })
                        .roots(window, cx)
                }),
            ))
            .when(!has_items, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_3()
                                .py_2()
                                .text_size(px(13.0)),
                        )
                        .child(info.empty),
                )
            })
    }
}

struct TypingRow {
    key: Key,
    typing: Typing,
    presence: PresenceRow,
}

component!(TypingRow);

impl TypingRow {
    #[track_caller]
    pub fn new(typing: Typing, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            typing,
            presence,
        }
    }
}

impl RenderOnce for TypingRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            typing, presence, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = typing_motion_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let person = person_of(typing.person_id);
        let short_name = short_name_of(typing.person_id);
        let group_name = group_name_of(typing.group);
        div()
            .look(cn([
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0)),
                presence.look(),
            ]))
            .child(PersonAvatar::new(person))
            .child(format!("{short_name} is adding to {group_name}"))
            .carried(presence)
    }
}

struct TypingStrip {
    key: Key,
    typing: Option<Typing>,
}

component!(TypingStrip);

impl TypingStrip {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            typing: None,
        }
    }

    pub fn typing(mut self, typing: Typing) -> Self {
        self.typing = Some(typing);
        self
    }
}

impl RenderOnce for TypingStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { typing, .. } = self;

        let typings: Vec<Typing> = typing.into_iter().collect();
        let list = use_presence_list(window, cx, &typings, key_of_typing, PresenceMode::PopLayout);
        let rows = list.rows();
        div()
            .look(Look::new().flex().h_6().items_center().px_3())
            .children(
                rows.into_iter()
                    .map(|row| TypingRow::new(row.item, row.presence).key(row.key)),
            )
    }
}

pub struct Subtask08 {
    key: Key,
}

component!(Subtask08);
ndekoui_gpui::default_new!(Subtask08);

#[allow(dead_code)]
impl Subtask08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Subtask08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let items = use_signal(window, cx, resting_items);
        let typing = use_signal(window, cx, || None::<Typing>);
        let fresh_id = use_signal(window, cx, || None::<String>);
        let draft = use_signal(window, cx, String::new);
        let add_group = use_signal(window, cx, || OpenGroup::Prep);
        let announcement = use_signal(window, cx, String::new);
        let added_count = use_hook(window, cx, || CopyValue::new(0_u32));
        let tick_count = use_hook(window, cx, || CopyValue::new(1_u32));
        let timeouts = use_timeouts(window, cx);
        let slide = use_layout_slide(window, cx);
        let travel = use_travel_group(window, cx);
        let reduce = should_reduce_motion();
        let transition = travel_of(reduce);
        let signature = signature_of(&items.read());
        slide.follow(&signature, &transition, reduce);
        let add_item = {
            let fresh_id = fresh_id.clone();
            let items = items.clone();
            let timeouts = timeouts.clone();
            let typing = typing.clone();
            move |title: String, group: OpenGroup, person_id: &'static str| {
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
                timeouts.schedule(
                    {
                        let fresh_id = fresh_id.clone();
                        move || fresh_id.set(None)
                    },
                    FRESH_FOR_MS,
                );
            }
        };
        let set_ticked = {
            let items = items.clone();
            move |id: &str, person_id: &'static str| {
                let order = *tick_count.peek() + 1;
                tick_count.set(order);
                let next = with_ticked(&items.peek(), id, person_id, order);
                items.set(next);
            }
        };
        let toggle_from_person = {
            let announcement = announcement.clone();
            let items = items.clone();
            let set_ticked = set_ticked.clone();
            move |id: String| {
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
            }
        };
        let submit_draft = {
            let add_group = add_group.clone();
            let add_item = add_item.clone();
            let announcement = announcement.clone();
            let draft = draft.clone();
            move |_: FormEvent| {
                prevent_default();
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
            }
        };
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(2200.0, {
                    let typing = typing.clone();
                    move || {
                        let shown = Typing {
                            person_id: "leo",
                            group: OpenGroup::Launch,
                        };
                        typing.set(Some(shown));
                    }
                }),
                AutoplayStep::new(1100.0, {
                    let add_item = add_item.clone();
                    move || {
                        add_item(
                            "Confirm the status page text".to_string(),
                            OpenGroup::Launch,
                            "leo",
                        );
                    }
                }),
                AutoplayStep::new(1800.0, {
                    let set_ticked = set_ticked.clone();
                    move || set_ticked("prep-notes", "sana")
                }),
                AutoplayStep::new(1600.0, {
                    let typing = typing.clone();
                    move || {
                        let shown = Typing {
                            person_id: "mei",
                            group: OpenGroup::Prep,
                        };
                        typing.set(Some(shown));
                    }
                }),
                AutoplayStep::new(1000.0, move || {
                    add_item("Book the launch call".to_string(), OpenGroup::Prep, "mei");
                }),
                AutoplayStep::new(1800.0, {
                    let set_ticked = set_ticked.clone();
                    move || set_ticked("launch-email", "tomas")
                }),
                AutoplayStep::new(1800.0, move || set_ticked("prep-pricing", "sana")),
                AutoplayStep::new(1600.0, || {}),
            ],
            AutoplayOptions::new().loop_after(LOOP_AFTER_MS).on_reset({
                let fresh_id = fresh_id.clone();
                let items = items.clone();
                let typing = typing.clone();
                move || {
                    timeouts.clear_all();
                    items.set(resting_items());
                    typing.set(None);
                    fresh_id.set(None);
                }
            }),
        );
        let kept = use_kept_height(window, cx);
        let all_items = items();
        let done_count = done_count_of(&all_items);
        let total = all_items.len();
        let fresh = fresh_id();
        let chosen_group = add_group();
        let group_value = open_group_value_of(chosen_group);
        let placeholder = format!("Add to {}", group_name_of(chosen_group));
        let is_draft_empty = draft.read().trim().is_empty();
        div()
            .look(cn([checklist_look(), Look::new().min_h(kept.min_height())]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_2()
                            .px_3()
                            .pt_2()
                            .pb_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Launch checklist"),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(RollingCount::new().value(done_count))
                            .child(format!(" of {total} done")),
                    ),
            )
            .child(
                div()
                    .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
                    .children(GROUPS.into_iter().map(|info| {
                        Group::new(info, all_items.clone(), slide, travel)
                            .key(info.name)
                            .when_some(fresh.clone(), |parent, fresh_id| parent.fresh_id(fresh_id))
                            .on_toggle(toggle_from_person)
                    })),
            )
            .child(TypingStrip::new().when_some(typing(), |parent, typing| parent.typing(typing)))
            .child(control::form(
                submit_draft,
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .px_2()
                            .pt_1()
                            .pb_2(),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().min_w_40().flex_1())
                            .aria_label("New item")
                            .placeholder(placeholder)
                            .value(draft())
                            .on_value_change(move |value: String| draft.set(value)),
                    )
                    .child(
                        Segments::new()
                            .label("Group")
                            .value(group_value)
                            .segments(add_segments())
                            .on_value_change(move |value: String| {
                                add_group.set(open_group_of(&value))
                            }),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().flex_shrink_0())
                            .r#type("submit")
                            .size(ButtonSize::Icon)
                            .aria_label("Add item")
                            .disabled(is_draft_empty)
                            .child(PlusIcon::new()),
                    ),
            ))
            .child(LiveRegion::new().message(announcement()))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
