use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{AtSignIcon, ChevronDownIcon, ChevronUpIcon, SearchIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Transition, TravelGroup, use_presence_list,
    use_row_presence, use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::selected_mark::SelectedMark;

use super::parts::modal_frame::{
    ModalDescription, ModalHeader, ModalPreview, ModalSize, ModalTitle,
};
use super::parts::motion::{SwapKind, TravelMark, chip_variants_of};
use super::parts::people::{PEOPLE, Person, Presence};
use super::parts::person_avatar::{AvatarSize, PendingAvatar, PersonAvatar};
use super::parts::swap::Swap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ResultKind {
    Member,
    Pending,
    Guest,
}

impl ResultKind {
    fn value(self) -> &'static str {
        match self {
            Self::Member => "member",
            Self::Pending => "pending",
            Self::Guest => "guest",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Member => "Members",
            Self::Pending => "Pending invitations",
            Self::Guest => "Guests",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SearchResult {
    id: &'static str,
    kind: ResultKind,
    name: &'static str,
    email: &'static str,
    person: Option<Person>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TextPart {
    text: String,
    is_match: bool,
}

const GROUP_ORDER: [ResultKind; 3] = [ResultKind::Member, ResultKind::Pending, ResultKind::Guest];

const GUESTS: [Person; 2] = [
    Person {
        id: "malia",
        name: "Malia Fonoti",
        email: "malia@fernwick.example",
        title: "Client, Fernwick Studio",
        presence: Presence::Offline,
    },
    Person {
        id: "andres",
        name: "Andrés Molina",
        email: "andres@fernwick.example",
        title: "Client, Fernwick Studio",
        presence: Presence::Online,
    },
];

const PENDING_EMAILS: [&str; 3] = [
    "noor.haddad@lattice.example",
    "kofi.mensah@lattice.example",
    "mariam.saleh@northfield.example",
];

const HIGHLIGHT_TRAVEL: Transition = Transition::spring(0.18, 0.0);

const FIRST_QUERY: &str = "ma";

const FIRST_PICK: &str = "priya";

fn row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_10()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
}

fn tint_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .absolute()
        .inset_0()
        .z(-10)
        .rounded(theme().radius_md)
}

fn field_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .cursor_text()
        .items_center()
        .gap_1p5()
        .px_2()
}

fn field_focus_look() -> Look {
    Look::new().focus_within(|look| {
        look.border_color(theme().foreground.opacity(0.3))
            .ring(px(3.0), theme().ring.opacity(0.25))
    })
}

fn field_input_look() -> Look {
    Look::new()
        .h_7()
        .min_w_0()
        .flex_1()
        .bg(transparent_black())
        .text_base()
        .line_height(rems(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

fn listbox_look() -> Look {
    Look::new()
        .mx_neg_2()
        .flex()
        .max_h_72()
        .flex_col()
        .gap_3()
        .overflow_y_scroll()
        .px_2()
}

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    HIGHLIGHT_TRAVEL
}

fn member_of(person: &Person, kind: ResultKind) -> SearchResult {
    SearchResult {
        id: person.id,
        kind,
        name: person.name,
        email: person.email,
        person: Some(*person),
    }
}

fn pending_of(email: &&'static str) -> SearchResult {
    let address = *email;
    SearchResult {
        id: address,
        kind: ResultKind::Pending,
        name: address,
        email: address,
        person: None,
    }
}

fn everyone() -> Vec<SearchResult> {
    let members = PEOPLE
        .iter()
        .map(|person| member_of(person, ResultKind::Member));
    let pending = PENDING_EMAILS.iter().map(pending_of);
    let guests = GUESTS
        .iter()
        .map(|person| member_of(person, ResultKind::Guest));
    let all = members.chain(pending).chain(guests);
    all.collect()
}

fn normalized_of(query: &str) -> String {
    let trimmed = query.trim();
    trimmed.to_lowercase()
}

fn matches_query(result: &SearchResult, query: &str) -> bool {
    let name = result.name.to_lowercase();
    let email = result.email.to_lowercase();
    let is_name_match = name.contains(query);
    let is_email_match = email.contains(query);
    is_name_match || is_email_match
}

fn results_of(query: &str) -> Vec<SearchResult> {
    let all = everyone();
    let matching = all
        .into_iter()
        .filter(|result| matches_query(result, query));
    matching.collect()
}

fn plain_part(text: &str) -> TextPart {
    TextPart {
        text: text.to_string(),
        is_match: false,
    }
}

fn parts_of(text: &str, query: &str) -> Vec<TextPart> {
    let lowered = text.to_lowercase();
    let found = lowered.find(query);
    let has_query = !query.is_empty();
    let Some(start) = found.filter(|_| has_query) else {
        return vec![plain_part(text)];
    };
    let end = start + query.len();
    let pieces = (text.get(..start), text.get(start..end), text.get(end..));
    let (Some(before), Some(matched), Some(after)) = pieces else {
        return vec![plain_part(text)];
    };
    let matched_part = TextPart {
        text: matched.to_string(),
        is_match: true,
    };
    vec![plain_part(before), matched_part, plain_part(after)]
}

fn in_group(results: &[SearchResult], kind: ResultKind) -> Vec<SearchResult> {
    let in_group = results.iter().filter(|result| result.kind == kind);
    in_group.copied().collect()
}

fn has_kind(results: &[SearchResult], kind: ResultKind) -> bool {
    let mut kinds = results.iter().map(|result| result.kind);
    kinds.any(|result_kind| result_kind == kind)
}

fn groups_of(results: &[SearchResult]) -> Vec<ResultKind> {
    let kinds = GROUP_ORDER.into_iter();
    let shown = kinds.filter(|kind| has_kind(results, *kind));
    shown.collect()
}

fn next_index_of(current: i64, step: i64, count: usize) -> usize {
    let count = count as i64;
    let moved = current + step;
    let wrapped = (moved + count) % count;
    wrapped as usize
}

fn result_by_id(results: &[SearchResult], id: Option<&str>) -> Option<SearchResult> {
    let id = id?;
    let mut candidates = results.iter();
    let found = candidates.find(|result| result.id == id);
    found.copied()
}

fn shown_active_of(results: &[SearchResult], active_id: Option<&str>) -> Option<SearchResult> {
    let active = result_by_id(results, active_id);
    let first = results.first().copied();
    active.or(first)
}

fn picked_line_of(picked_id: Option<&str>) -> String {
    let all = everyone();
    let picked = result_by_id(&all, picked_id);
    let Some(picked) = picked else {
        return "Pick someone to mention in the comment".to_string();
    };
    format!("{} is mentioned in the comment", picked.name)
}

fn option_id_of(base_id: &str, result_id: &str) -> String {
    format!("{base_id}-{result_id}")
}

fn index_of(results: &[SearchResult], id: Option<&str>) -> i64 {
    let mut candidates = results.iter();
    let position = candidates.position(|result| Some(result.id) == id);
    position.map_or(-1, |index| index as i64)
}

fn scroll_nearest(id: &str) {
    page::reveal_id(id);
}

struct Highlighted {
    key: Key,
    text: &'static str,
    query: String,
}

roots!(Highlighted);

impl Highlighted {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: "",
            query: String::new(),
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }
}

impl RenderRoots for Highlighted {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { text, query, .. } = self;

        let parts = parts_of(text, &query);
        Roots::new().children(parts.into_iter().map(|part| {
            if part.is_match {
                return div()
                    .look(
                        Look::new()
                            .bg(theme().primary.opacity(0.15))
                            .text_color(theme().foreground)
                            .rounded(px(3.0)),
                    )
                    .child(part.text.clone())
                    .into_any_element();
            }
            SharedString::from(part.text).into_any_element()
        }))
    }
}

struct ResultAvatar {
    key: Key,
    result: SearchResult,
}

component!(ResultAvatar);

impl ResultAvatar {
    #[track_caller]
    pub fn new(result: SearchResult) -> Self {
        Self {
            key: Key::here(),
            result,
        }
    }
}

impl RenderOnce for ResultAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { result, .. } = self;

        let Some(person) = result.person else {
            return PendingAvatar::new().size(AvatarSize::Sm).into_any_element();
        };
        PersonAvatar::new(person)
            .size(AvatarSize::Sm)
            .presence(person.presence)
            .into_any_element()
    }
}

struct ResultRow {
    key: Key,
    result: SearchResult,
    option_id: String,
    query: String,
    is_active: bool,
    is_picked: bool,
    travel: TravelGroup,
    on_hover: EventHandler<&'static str>,
    on_pick: EventHandler<&'static str>,
}

component!(ResultRow);

impl ResultRow {
    #[track_caller]
    pub fn new(result: SearchResult, travel: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            result,
            option_id: String::new(),
            query: String::new(),
            is_active: false,
            is_picked: false,
            travel,
            on_hover: Callback::new(|_| {}),
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn option_id(mut self, option_id: impl Into<String>) -> Self {
        self.option_id = option_id.into();
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn on_hover(mut self, on_hover: impl Fn(&'static str) + 'static) -> Self {
        self.on_hover = Callback::new(on_hover);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for ResultRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            result,
            option_id,
            query,
            is_active,
            is_picked,
            travel,
            on_hover,
            on_pick,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let transition = travel_of(should_reduce_motion());
        let is_pending = result.kind == ResultKind::Pending;
        let is_guest = result.kind == ResultKind::Guest;
        let shows_email = !is_pending;
        let result_id = result.id;
        html::tag()
            .look(row_look())
            .id(option_id)
            .role(Role::ListBoxOption)
            .aria_selected(is_active)
            .on_pointer_move({
                let result_id = result_id;
                move |_| on_hover.call(result_id)
            })
            .on_click(move |_| on_pick.call(result_id))
            .when(is_active, |parent| {
                parent.child(TravelMark::new(travel, transition).look(tint_look()))
            })
            .child(ResultAvatar::new(result))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .items_baseline()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .children(
                                Highlighted::new()
                                    .text(result.name)
                                    .query(query.clone())
                                    .roots(window, cx),
                            ),
                    )
                    .when(shows_email, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .truncate()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .children(
                                    Highlighted::new()
                                        .text(result.email)
                                        .query(query.clone())
                                        .roots(window, cx),
                                ),
                        )
                    }),
            )
            .when(is_guest, |parent| {
                parent.child(
                    Badge::new()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .font_weight(FontWeight::NORMAL),
                        )
                        .variant(BadgeVariant::Secondary)
                        .child("Guest"),
                )
            })
            .when(is_picked, |parent| {
                parent.child(SelectedMark::new().label("Mentioned"))
            })
    }
}

struct MentionToken {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(MentionToken);

impl MentionToken {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
        }
    }
}

impl RenderOnce for MentionToken {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence, motion, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(
                Chip::new()
                    .look(Look::new().h_6().gap_0p5().px_1p5().text_size(px(13.0)))
                    .color(theme().primary)
                    .child(AtSignIcon::new().look(Look::new().size_3p5()))
                    .child("People"),
            )
            .carried(presence)
    }
}

struct SearchPeopleContent {
    key: Key,
}

roots!(SearchPeopleContent);

impl SearchPeopleContent {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for SearchPeopleContent {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let query = use_signal(window, cx, || FIRST_QUERY.to_string());
        let has_token = use_signal(window, cx, || true);
        let active_id = use_signal(window, cx, || None::<&'static str>);
        let picked_id = use_signal(window, cx, || Some(FIRST_PICK));
        let input_ref = use_signal(window, cx, || None::<FocusHandle>);
        let base_id = use_id(window, cx);
        let travel = use_travel_group(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let token_variants = chip_variants_of(should_reduce_motion());
        let typed_query = query();
        let normalized_query = normalized_of(&typed_query);
        let results = results_of(&normalized_query);
        let groups = groups_of(&results);
        let has_results = !results.is_empty();
        let token_shown = has_token();
        let shows_results = token_shown && has_results;
        let shows_no_match = token_shown && !has_results;
        let shown_active = shown_active_of(&results, active_id());
        let shown_active_id = shown_active.map(|result| result.id);
        let current_pick = picked_id();
        let picked_line = picked_line_of(current_pick);
        let no_match_line = format!("No one matches “{}”", typed_query.trim());
        let mut token_items = Vec::new();
        if token_shown {
            token_items.push("token");
        }
        let token = use_presence_list(
            window,
            cx,
            &token_items,
            |key: &&'static str| *key,
            PresenceMode::PopLayout,
        );
        let token_rows = token.rows();
        let focus_input = {
            let input_ref = input_ref.clone();
            move |_| {
                if let Some(element) = input_ref() {
                    spawn(async move {
                        control::focus(&element);
                    });
                }
            }
        };
        let change_query = {
            let has_token = has_token.clone();
            let query = query.clone();
            move |event: FormEvent| {
                let value = event.value();
                let types_the_token = !*has_token.peek() && value.starts_with('@');
                if types_the_token {
                    has_token.set(true);
                    query.set(value[1..].to_string());
                    return;
                }
                query.set(value);
            }
        };
        let moving_results = results.clone();
        let moving_base = base_id.clone();
        let move_active = {
            let active_id = active_id.clone();
            let shown_active_id = shown_active_id.clone();
            move |step: i64| {
                if moving_results.is_empty() {
                    return;
                }
                let current_index = index_of(&moving_results, shown_active_id);
                let next_index = next_index_of(current_index, step, moving_results.len());
                let next = moving_results[next_index];
                active_id.set(Some(next.id));
                let option_id = option_id_of(&moving_base, next.id);
                scroll_nearest(&option_id);
            }
        };
        let handle_key_down = {
            let picked_id = picked_id.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::ArrowDown {
                    prevent_default();
                    move_active(1);
                    return;
                }
                if key == WebKey::ArrowUp {
                    prevent_default();
                    move_active(-1);
                    return;
                }
                let is_enter = key == WebKey::Enter;
                let picks = shown_active.filter(|_| is_enter);
                if let Some(active) = picks {
                    prevent_default();
                    picked_id.set(Some(active.id));
                    return;
                }
                let is_backspace = key == WebKey::Backspace;
                let is_query_empty = query.peek().is_empty();
                let removes_token = is_backspace && is_query_empty;
                if removes_token {
                    has_token.set(false);
                }
            }
        };
        let own_field_look = cn([control_recipe(), field_look(), field_focus_look()]);
        Roots::new()
            .child(
                ModalHeader::new()
                    .child(ModalTitle::new().child("Mention someone"))
                    .child(
                        ModalDescription::new()
                            .child("Members, people invited and guests of the project"),
                    ),
            )
            .child(
                html::tag()
                    .look(own_field_look)
                    .on_click(focus_input)
                    .child(
                        SearchIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .children(
                        token_rows.into_iter().map(|row| {
                            MentionToken::new(row.presence, token_variants).key(row.key)
                        }),
                    )
                    .child(
                        html::input()
                            .look(field_input_look())
                            .on_mounted(move |event| input_ref.set(Some(event)))
                            .role(Role::ComboBox)
                            .aria_label("Search people")
                            .aria_expanded(shows_results)
                            .value(typed_query)
                            .placeholder("Type @ to search people")
                            .on_input(change_query)
                            .on_key_down(handle_key_down),
                    ),
            )
            .child(
                div()
                    .look(listbox_look())
                    .role(Role::ListBox)
                    .aria_label("People")
                    .when(shows_results, |parent| {
                        parent.children(groups.into_iter().map(|kind| {
                            div()
                                .id(kind.value())
                                .look(Look::new().flex().flex_col().gap_0p5())
                                .role(Role::Group)
                                .child(
                                    div()
                                        .look(
                                            Look::new().flex().items_center().gap_2().px_2().pb_1(),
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
                                                .child(kind.label()),
                                        )
                                        .child(
                                            Kbd::new()
                                                .child(in_group(&results, kind).len().to_string()),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col())
                                        .role(Role::List)
                                        .children(in_group(&results, kind).into_iter().map(
                                            |result| {
                                                ResultRow::new(result, travel)
                                                    .key(result.id)
                                                    .option_id(option_id_of(&base_id, result.id))
                                                    .query(normalized_query.clone())
                                                    .is_active(shown_active_id == Some(result.id))
                                                    .is_picked(current_pick == Some(result.id))
                                                    .on_hover({
                                                        let active_id = active_id.clone();
                                                        move |result_id: &'static str| {
                                                            active_id.set(Some(result_id))
                                                        }
                                                    })
                                                    .on_pick({
                                                        let picked_id = picked_id.clone();
                                                        move |result_id: &'static str| {
                                                            picked_id.set(Some(result_id))
                                                        }
                                                    })
                                            },
                                        )),
                                )
                        }))
                    })
                    .when(shows_no_match, |parent| {
                        parent.child(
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
                                        .child(no_match_line),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child("Search by name or e-mail address"),
                                ),
                        )
                    })
                    .when(!token_shown, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .py_8()
                                        .text_center()
                                        .text_size(px(13.0)),
                                )
                                .child("Type @ to search the people of the project"),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_4()
                            .gap_y_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                Kbd::new()
                                    .child(ChevronUpIcon::new())
                                    .child(div().look(Look::new().sr_only()).child("Up arrow")),
                            )
                            .child(
                                Kbd::new()
                                    .child(ChevronDownIcon::new())
                                    .child(div().look(Look::new().sr_only()).child("Down arrow")),
                            )
                            .child("to move"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(Kbd::new().child("Enter"))
                            .child("to pick"),
                    )
                    .child(
                        div().look(Look::new().ml_auto().min_w_0()).child(
                            Swap::new()
                                .swap_key(picked_line.clone())
                                .kind(SwapKind::Label)
                                .content(move || picked_line.clone()),
                        ),
                    ),
            )
    }
}

fn search_people(_: ()) -> AnyElement {
    SearchPeopleContent::new().into_any_element()
}

pub struct Modal11 {
    key: Key,
}

component!(Modal11);
ndekoui_gpui::default_new!(Modal11);

#[allow(dead_code)]
impl Modal11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal11 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(search_people)
            .trigger_label("Open mention search")
            .size(ModalSize::Md)
    }
}
