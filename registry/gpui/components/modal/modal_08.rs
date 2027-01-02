use std::borrow::Cow;

use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CircleCheckIcon, SearchIcon, UserRoundPlusIcon, XIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Transition, use_layout_slide,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::input::Input;

use super::parts::action_button::{ActionButton, ActionLabels, ActionState, use_timed_action};
use super::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use super::parts::motion::{SwapKind, chip_variants_of, row_variants_of};
use super::parts::people::{PEOPLE, Person, Presence, TEAM_NAME, WORKSPACE_NAME, first_name_of};
use super::parts::person_avatar::{AvatarSize, PersonAvatar};
use super::parts::swap::Swap;

const TEAM_SIZE: usize = 5;

const STACK_LIMIT: usize = 4;

const STACK_SLIDE: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

const OUTSIDE_THE_TEAM: [Person; 3] = [
    Person {
        id: "nia",
        name: "Nia Adeyemi",
        email: "nia@lattice.example",
        title: "Sales engineer",
        presence: Presence::Online,
    },
    Person {
        id: "ravi",
        name: "Ravi Menon",
        email: "ravi@lattice.example",
        title: "Security engineer",
        presence: Presence::Tracking,
    },
    Person {
        id: "elif",
        name: "Elif Demir",
        email: "elif@lattice.example",
        title: "Finance lead",
        presence: Presence::Away,
    },
];

const FIRST_PICKS: [&str; 2] = ["zola", "theo"];

fn chip_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().popover)
        .flex()
        .rounded_full()
}

fn overflow_chip_look() -> Look {
    Look::new()
        .keycap_3d()
        .ring(px(2.0), theme().popover)
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(10.0))
        .font_weight(FontWeight::MEDIUM)
}

fn row_label_look() -> Look {
    Look::new()
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .has_data("checked", |look| look.bg(theme().primary.opacity(0.05)))
}

fn search_glyph_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_1_2()
        .left_2p5()
        .size_4()
        .translate_y(relative(-0.5))
}

fn note_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .min_w_0()
        .items_center()
        .gap_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .sm(|look| look.mr_auto())
}

fn directory_people() -> Vec<Person> {
    let in_workspace = PEOPLE[TEAM_SIZE..].iter();
    let everyone = in_workspace.chain(OUTSIDE_THE_TEAM.iter());
    everyone.copied().collect()
}

fn normalized_of(query: &str) -> String {
    let trimmed = query.trim();
    trimmed.to_lowercase()
}

fn matches_query(person: &Person, query: &str) -> bool {
    let searchable = format!("{} {}", person.name, person.title);
    let lowered = searchable.to_lowercase();
    lowered.contains(query)
}

fn match_count_of(people: &[Person], query: &str) -> usize {
    let matches = people.iter().filter(|person| matches_query(person, query));
    matches.count()
}

fn picked_of(people: &[Person], picked_ids: &[&str]) -> Vec<Person> {
    let picked = people
        .iter()
        .filter(|person| picked_ids.contains(&person.id));
    picked.copied().collect()
}

fn shown_of(picked: &[Person]) -> Vec<Person> {
    let shown_count = picked.len().min(STACK_LIMIT);
    picked[..shown_count].to_vec()
}

fn hidden_count_of(picked: &[Person]) -> usize {
    picked.len().saturating_sub(STACK_LIMIT)
}

fn add_label_of(count: usize) -> Cow<'static, str> {
    if count == 0 {
        return Cow::Borrowed("Add members");
    }
    if count == 1 {
        return Cow::Borrowed("Add 1 member");
    }
    Cow::Owned(format!("Add {count} members"))
}

fn labels_of(count: usize) -> ActionLabels {
    ActionLabels {
        idle: add_label_of(count),
        working: Cow::Borrowed("Adding"),
        done: Cow::Borrowed("Added"),
    }
}

fn names_sentence_of(people: &[Person]) -> String {
    let first_names = people.iter().map(first_name_of);
    let names: Vec<&str> = first_names.collect();
    let Some((last, others)) = names.split_last() else {
        return String::new();
    };
    if others.is_empty() {
        return last.to_string();
    }
    let others_text = others.join(", ");
    format!("{others_text} and {last}")
}

fn availability_of(count: usize) -> String {
    if count == 0 {
        return format!("Everyone in {WORKSPACE_NAME} is in {TEAM_NAME}");
    }
    if count == 1 {
        return format!("1 person in {WORKSPACE_NAME} is not in {TEAM_NAME}");
    }
    format!("{count} people in {WORKSPACE_NAME} are not in {TEAM_NAME}")
}

fn note_of(joined: &[Person], available_count: usize) -> String {
    if joined.is_empty() {
        return availability_of(available_count);
    }
    let names = names_sentence_of(joined);
    format!("{names} joined {TEAM_NAME}")
}

fn toggle_id(ids: &mut Vec<&'static str>, person_id: &'static str) {
    let is_picked = ids.contains(&person_id);
    if is_picked {
        ids.retain(|id| *id != person_id);
        return;
    }
    ids.push(person_id);
}

fn count_value_of(count: usize) -> f64 {
    count as f64
}

fn layout_of(shown: &[Person]) -> String {
    let shown_ids = shown.iter().map(|person| person.id);
    let ids: Vec<&str> = shown_ids.collect();
    ids.join(" ")
}

struct StackChip {
    key: Key,
    person: Person,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(StackChip);

impl StackChip {
    #[track_caller]
    pub fn new(person: Person, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            person,
            presence,
            motion,
        }
    }
}

impl RenderOnce for StackChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            person,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([chip_look(), presence.look()]))
            .child(PersonAvatar::new(person).size(AvatarSize::Sm))
            .carried(presence)
    }
}

struct PickedStack {
    key: Key,
    picked: Vec<Person>,
    on_clear: EventHandler<()>,
}

component!(PickedStack);

impl PickedStack {
    #[track_caller]
    pub fn new(picked: Vec<Person>) -> Self {
        Self {
            key: Key::here(),
            picked,
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for PickedStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            picked, on_clear, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let variants = chip_variants_of(reduces_motion);
        let shown = shown_of(&picked);
        let slide = use_layout_slide(window, cx);
        let layout = layout_of(&shown);
        slide.follow(&layout, &STACK_SLIDE, reduces_motion);
        let chips = use_presence_list(
            window,
            cx,
            &shown,
            |person: &Person| person.id,
            PresenceMode::PopLayout,
        );
        let chip_rows = chips.rows();
        let hidden_count = hidden_count_of(&picked);
        let has_hidden = hidden_count > 0;
        let has_picked = !picked.is_empty();
        let line_key = has_picked.to_string();
        let hidden_value = count_value_of(hidden_count);
        let picked_value = count_value_of(picked.len());
        div()
            .look(Look::new().flex().h_8().items_center().gap_2p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .items_center()
                            .children_look(|look| look.not_first(|look| look.ml_neg_1p5())),
                    )
                    .children(
                        chip_rows.into_iter().map(|row| {
                            StackChip::new(row.item, row.presence, variants).key(row.key)
                        }),
                    )
                    .when(has_hidden, |parent| {
                        parent.child(
                            div()
                                .look(overflow_chip_look())
                                .child("+")
                                .child(MotionNumber::new().value(hidden_value)),
                        )
                    }),
            )
            .child(
                Swap::new()
                    .look(Look::new().text_xs().line_height(rems(1.0)))
                    .swap_key(line_key)
                    .kind(SwapKind::Label)
                    .content({
                        let has_picked = has_picked.clone();
                        move || {
                            Roots::new()
                                .when(has_picked, |parent| {
                                    parent.child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .flex()
                                                    .items_center()
                                                    .gap_1()
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(MotionNumber::new().value(picked_value))
                                            .child("picked"),
                                    )
                                })
                                .when(!has_picked, |parent| {
                                    parent.child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Pick the people to add"),
                                    )
                                })
                        }
                    }),
            )
            .when(has_picked, |parent| {
                parent.child(
                    Button::new()
                        .look(Look::new().text_color(theme().muted_foreground).ml_auto())
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| on_clear.call(()))
                        .child("Clear"),
                )
            })
    }
}

struct DirectoryRow {
    key: Key,
    person: Person,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_picked: bool,
    is_hidden: bool,
    is_disabled: bool,
    on_toggle: EventHandler<&'static str>,
}

component!(DirectoryRow);

impl DirectoryRow {
    #[track_caller]
    pub fn new(person: Person, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            person,
            presence,
            motion,
            is_picked: false,
            is_hidden: false,
            is_disabled: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn is_hidden(mut self, is_hidden: bool) -> Self {
        self.is_hidden = is_hidden;
        self
    }

    pub fn is_disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for DirectoryRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            person,
            presence,
            motion,
            is_picked,
            is_hidden,
            is_disabled,
            on_toggle,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let person_id = person.id;
        div()
            .look(cn([
                if is_hidden {
                    Look::new().hidden()
                } else {
                    Look::new()
                },
                presence.look(),
            ]))
            .child(
                html::label()
                    .look(row_label_look())
                    .child(
                        Checkbox::new()
                            .checked(is_picked)
                            .disabled(is_disabled)
                            .on_checked_change(move |_| on_toggle.call(person_id)),
                    )
                    .child(PersonAvatar::new(person).presence(person.presence))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(person.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(person.title),
                            ),
                    ),
            )
            .carried(presence)
    }
}

struct NoMatch {
    key: Key,
    query: String,
    on_clear: EventHandler<()>,
}

component!(NoMatch);

impl NoMatch {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            query: String::new(),
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for NoMatch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            query, on_clear, ..
        } = self;

        let title = format!("No one in {WORKSPACE_NAME} matches “{query}”");
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .py_8()
                    .text_center(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("Search by first name, last name or job title"),
                    ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| on_clear.call(()))
                    .child(XIcon::new())
                    .child("Clear search"),
            )
    }
}

struct EveryoneIn {
    key: Key,
}

component!(EveryoneIn);

impl EveryoneIn {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EveryoneIn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let title = format!("Everyone in {WORKSPACE_NAME} is in {TEAM_NAME}");
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .py_8()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0)),
                    )
                    .child("Invite people by e-mail to grow the team"),
            )
    }
}

struct AddMembersContent {
    key: Key,
}

roots!(AddMembersContent);

impl AddMembersContent {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for AddMembersContent {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let directory = use_signal(window, cx, directory_people);
        let picked_ids = use_signal(window, cx, || FIRST_PICKS.to_vec());
        let joined = use_signal(window, cx, Vec::<Person>::new);
        let query = use_signal(window, cx, String::new);
        let adding = use_timed_action(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_variants = row_variants_of(should_reduce_motion());
        let state = adding.state();
        let is_busy = adding.is_busy();
        let normalized_query = normalized_of(&query.read());
        let has_query = !normalized_query.is_empty();
        let people = directory();
        let match_count = match_count_of(&people, &normalized_query);
        let has_no_match = has_query && match_count == 0;
        let is_directory_empty = people.is_empty();
        let current_ids = picked_ids();
        let picked = picked_of(&people, &current_ids);
        let has_picked = !picked.is_empty();
        let is_idle = state == ActionState::Idle;
        let is_add_disabled = is_idle && !has_picked;
        let joined_people = joined();
        let has_joined = !joined_people.is_empty();
        let note = note_of(&joined_people, people.len());
        let labels = labels_of(picked.len());
        let typed_query = query();
        let trimmed_query = typed_query.trim().to_string();
        let rows = use_presence_list(
            window,
            cx,
            &people,
            |person: &Person| person.id,
            PresenceMode::Sync,
        );
        let directory_rows = rows.rows();
        let change_query = {
            let query = query.clone();
            move |next_query: String| query.set(next_query)
        };
        let clear_query = {
            let query = query.clone();
            move |()| query.set(String::new())
        };
        let clear_picks = {
            let picked_ids = picked_ids.clone();
            move |()| picked_ids.set(Vec::new())
        };
        let toggle_person = {
            let picked_ids = picked_ids.clone();
            move |person_id: &'static str| {
                let mut ids = picked_ids.write();
                toggle_id(&mut ids, person_id);
            }
        };
        let picked_people = picked.clone();
        let add_picked = move |_| {
            let ids = picked_ids.peek().clone();
            let added = picked_people.clone();
            adding.run({
                let directory = directory.clone();
                let joined = joined.clone();
                let picked_ids = picked_ids.clone();
                move || {
                    directory.write().retain(|person| !ids.contains(&person.id));
                    joined.set(added);
                    picked_ids.set(Vec::new());
                }
            });
        };
        let title = format!("Add members to {TEAM_NAME}");
        let description =
            format!("People already in {WORKSPACE_NAME} join the team at once, without an e-mail");
        let search_label = format!("Search people in {WORKSPACE_NAME}");
        let list_label = format!("People in {WORKSPACE_NAME} outside {TEAM_NAME}");
        Roots::new()
            .child(
                ModalHeader::new()
                    .child(ModalTitle::new().child(title))
                    .child(ModalDescription::new().child(description)),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(SearchIcon::new().look(search_glyph_look()))
                    .child(
                        Input::new()
                            .look(Look::new().pl_8())
                            .r#type("search")
                            .value(query.to_string())
                            .placeholder("Search by name or job title")
                            .aria_label(search_label)
                            .on_value_change(change_query),
                    ),
            )
            .child(PickedStack::new(picked).on_clear(clear_picks))
            .when(has_no_match, |parent| {
                parent.child(NoMatch::new().query(trimmed_query).on_clear(clear_query))
            })
            .when(is_directory_empty, |parent| parent.child(EveryoneIn::new()))
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_neg_2()
                            .mt_neg_2()
                            .flex()
                            .max_h_64()
                            .flex_col()
                            .overflow_y_scroll(),
                    )
                    .role(Role::List)
                    .aria_label(list_label)
                    .children(directory_rows.into_iter().map(|row| {
                        DirectoryRow::new(row.item, row.presence, row_variants)
                            .key(row.key)
                            .is_picked(current_ids.contains(&row.key))
                            .is_hidden(!matches_query(&row.item, &normalized_query))
                            .is_disabled(is_busy)
                            .on_toggle(toggle_person)
                    })),
            )
            .child(
                ModalFooter::new()
                    .child(
                        div()
                            .look(note_look())
                            .when(has_joined, |parent| {
                                parent.child(
                                    CircleCheckIcon::new().look(
                                        Look::new()
                                            .text_color(theme().success_foreground)
                                            .size_3p5()
                                            .flex_shrink_0(),
                                    ),
                                )
                            })
                            .child(
                                Swap::new()
                                    .look(Look::new().min_w_0())
                                    .swap_key(note.clone())
                                    .kind(SwapKind::Label)
                                    .content(move || {
                                        div().look(Look::new().truncate()).child(note.clone())
                                    }),
                            ),
                    )
                    .child(
                        ModalCloseButton::new()
                            .variant(ButtonVariant::Ghost)
                            .child("Done"),
                    )
                    .child(
                        ActionButton::new(state, labels)
                            .idle_icon(|| UserRoundPlusIcon::new().into_any_element())
                            .disabled(is_add_disabled)
                            .on_click(add_picked),
                    ),
            )
    }
}

fn add_members(_: ()) -> AnyElement {
    AddMembersContent::new().into_any_element()
}

pub struct Modal08 {
    key: Key,
}

component!(Modal08);
ndekoui_gpui::default_new!(Modal08);

#[allow(dead_code)]
impl Modal08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal08 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(add_members)
            .trigger_label("Open add members")
            .size(ModalSize::Md)
    }
}
