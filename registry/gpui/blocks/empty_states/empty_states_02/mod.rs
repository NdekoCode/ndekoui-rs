pub mod data;
pub mod motion_parts;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ListFilterIcon, SearchIcon, XIcon};
use ndekoui_gpui::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;

use self::data::{INITIAL_QUERY, INITIAL_ROLES, MEMBERS, Member, ROLES, RoleId, TEAM_NAME};
use self::motion_parts::fade_presence;

const LIST_SLOT: &str = "list";

const NO_MATCH_SLOT: &str = "no-match";

fn list_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .children_look(|look| {
            look.not_last(|look| look.border_b(theme().hairline).border_color(theme().border))
        })
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn clear_search_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .right_1p5()
        .top_1_2()
        .flex()
        .size_6()
        .translate_y(relative(-0.5))
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn role_count_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .mr_neg_1p5()
        .flex()
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn role_name_of(role_id: RoleId) -> &'static str {
    let role = ROLES.iter().find(|role| role.id == role_id);
    let Some(role) = role else {
        return "";
    };
    role.name
}

fn matches_query(member: &Member, query: &str) -> bool {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return true;
    }
    let name = member.name.to_lowercase();
    let email = member.email.to_lowercase();
    let is_name_match = name.contains(&needle);
    let is_email_match = email.contains(&needle);
    is_name_match || is_email_match
}

fn matches_roles(member: &Member, role_ids: &[RoleId]) -> bool {
    if role_ids.is_empty() {
        return true;
    }
    role_ids.contains(&member.role_id)
}

fn is_shown(member: &Member, query: &str, role_ids: &[RoleId]) -> bool {
    let is_query_match = matches_query(member, query);
    let is_role_match = matches_roles(member, role_ids);
    is_query_match && is_role_match
}

fn shown_members_of(query: &str, role_ids: &[RoleId]) -> Vec<&'static Member> {
    let shown = MEMBERS
        .iter()
        .filter(|member| is_shown(member, query, role_ids));
    shown.collect()
}

fn people_count_of(count: usize) -> String {
    if count == 1 {
        return "1 person".to_string();
    }
    format!("{count} people")
}

fn reach_of(total: usize) -> String {
    if total == 1 {
        return "the one person".to_string();
    }
    format!("all {total} people")
}

fn role_phrase_of(role_ids: &[RoleId]) -> String {
    let names = role_ids.iter().map(|role_id| role_name_of(*role_id));
    let names: Vec<&str> = names.collect();
    let joined = names.join(" or ");
    if names.len() == 1 {
        return format!("the {joined} role");
    }
    format!("the {joined} roles")
}

fn empty_line_of(query: &str, role_ids: &[RoleId], total: usize) -> String {
    let trimmed = query.trim();
    let has_roles = !role_ids.is_empty();
    let reach = reach_of(total);
    if trimmed.is_empty() {
        let roles = role_phrase_of(role_ids);
        return format!("No one has {roles}, clear the filter to see {reach}");
    }
    if !has_roles {
        return format!("No one matches “{trimmed}”, clear the search to see {reach}");
    }
    let roles = role_phrase_of(role_ids);
    format!("No one matching “{trimmed}” has {roles}, clear the filters to see {reach}")
}

fn toggled_roles(role_ids: &[RoleId], role_id: RoleId, is_included: bool) -> Vec<RoleId> {
    let others = role_ids.iter().filter(|current| **current != role_id);
    let mut without_role: Vec<RoleId> = others.copied().collect();
    if is_included {
        without_role.push(role_id);
    }
    without_role
}

fn slot_of(has_matches: bool) -> &'static str {
    if has_matches {
        return LIST_SLOT;
    }
    NO_MATCH_SLOT
}

fn kept_members_of(
    current: Vec<&'static Member>,
    previous: &[&'static Member],
) -> Vec<&'static Member> {
    if !current.is_empty() {
        return current;
    }
    previous.to_vec()
}

fn kept_line_of(query: &str, role_ids: &[RoleId], previous: Option<&String>) -> String {
    let line = empty_line_of(query, role_ids, MEMBERS.len());
    let Some(previous) = previous else {
        return line;
    };
    let shown = shown_members_of(query, role_ids);
    if shown.is_empty() {
        return line;
    }
    previous.clone()
}

struct MemberRow {
    key: Key,
    member: &'static Member,
}

component!(MemberRow);

impl MemberRow {
    #[track_caller]
    pub fn new(member: &'static Member) -> Self {
        Self {
            key: Key::here(),
            member,
        }
    }
}

impl RenderOnce for MemberRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { member, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .h(rems(3.5))
                    .items_center()
                    .gap_3()
                    .px_3(),
            )
            .child(Avatar::new().look(Look::new().size_8()).seed(member.name))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(member.name),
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
                            .child(member.email),
                    ),
            )
            .child(
                Badge::new()
                    .variant(BadgeVariant::Outline)
                    .child(role_name_of(member.role_id)),
            )
    }
}

struct NoMatch {
    key: Key,
    line: String,
    on_clear: EventHandler<()>,
}

component!(NoMatch);

impl NoMatch {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            line: String::new(),
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for NoMatch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { line, on_clear, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .px_6()
                    .py_12()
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
                    .child(SearchIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_4()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("No people match"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_1()
                            .max_w_96()
                            .text_size(px(13.0))
                            .balance(),
                    )
                    .child(line),
            )
            .child(
                Button::new()
                    .look(Look::new().mt_4())
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| on_clear.call(()))
                    .child(XIcon::new())
                    .child("Clear filters"),
            )
    }
}

struct MemberList {
    key: Key,
    query: Signal<String>,
    role_ids: Signal<Vec<RoleId>>,
}

roots!(MemberList);

impl MemberList {
    #[track_caller]
    pub fn new(query: Signal<String>, role_ids: Signal<Vec<RoleId>>) -> Self {
        Self {
            key: Key::here(),
            query,
            role_ids,
        }
    }
}

impl RenderRoots for MemberList {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            query, role_ids, ..
        } = self;

        let kept = use_hook(window, cx, || CopyValue::new(Vec::<&'static Member>::new()));
        let current = shown_members_of(&query.read(), &role_ids.read());
        let shown = kept_members_of(current, &kept.peek());
        *kept.write() = shown.clone();
        Roots::new().children(
            shown
                .into_iter()
                .map(|member| MemberRow::new(member).key(member.id)),
        )
    }
}

struct KeptNoMatch {
    key: Key,
    query: Signal<String>,
    role_ids: Signal<Vec<RoleId>>,
    on_clear: EventHandler<()>,
}

component!(KeptNoMatch);

impl KeptNoMatch {
    #[track_caller]
    pub fn new(query: Signal<String>, role_ids: Signal<Vec<RoleId>>) -> Self {
        Self {
            key: Key::here(),
            query,
            role_ids,
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for KeptNoMatch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            query,
            role_ids,
            on_clear,
            ..
        } = self;

        let kept = use_hook(window, cx, || CopyValue::new(None::<String>));
        let previous = kept.cloned();
        let line = kept_line_of(&query.read(), &role_ids.read(), previous.as_ref());
        *kept.write() = Some(line.clone());
        NoMatch::new()
            .line(line)
            .on_clear(move |event| on_clear.call(event))
    }
}

struct SwapSlot {
    key: Key,
    slot: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
    query: Signal<String>,
    role_ids: Signal<Vec<RoleId>>,
    on_clear: EventHandler<()>,
}

component!(SwapSlot);

impl SwapSlot {
    #[track_caller]
    pub fn new(
        presence: PresenceRow,
        motion: PresenceMotion,
        query: Signal<String>,
        role_ids: Signal<Vec<RoleId>>,
    ) -> Self {
        Self {
            key: Key::here(),
            slot: "",
            presence,
            motion,
            query,
            role_ids,
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn slot(mut self, slot: &'static str) -> Self {
        self.slot = slot;
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for SwapSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            slot,
            presence,
            motion,
            query,
            role_ids,
            on_clear,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        if slot == LIST_SLOT {
            return div()
                .look(cn([list_look(), presence.look()]))
                .role(Role::List)
                .aria_label("People")
                .children(MemberList::new(query, role_ids).roots(window, cx))
                .carried(presence)
                .into_any_element();
        }
        div()
            .look(presence.look())
            .child(KeptNoMatch::new(query, role_ids).on_clear(move |event| on_clear.call(event)))
            .carried(presence)
            .into_any_element()
    }
}

pub struct EmptyStates02 {
    key: Key,
}

component!(EmptyStates02);
ndekoui_gpui::default_new!(EmptyStates02);

#[allow(dead_code)]
impl EmptyStates02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EmptyStates02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let query = use_signal(window, cx, || INITIAL_QUERY.to_string());
        let role_ids = use_signal(window, cx, || INITIAL_ROLES.to_vec());
        let shown = shown_members_of(&query.read(), &role_ids.read());
        let has_matches = !shown.is_empty();
        let has_query = !query.read().is_empty();
        let role_count = role_ids.read().len();
        let has_roles = role_count > 0;
        let role_count_value = role_count as f64;
        let slot = slot_of(has_matches);
        let swap = use_swap(window, cx, &slot, |slot: &&'static str| *slot);
        let swap_rows = swap.rows();
        let swap_motion = fade_presence();
        let clear_all = {
            let query = query.clone();
            let role_ids = role_ids.clone();
            move |()| {
                query.set(String::new());
                role_ids.set(Vec::new());
            }
        };
        let clear_on_escape = {
            let query = query.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) != WebKey::Escape {
                    return;
                }
                prevent_default();
                query.set(String::new());
            }
        };
        let total = MEMBERS.len();
        let people = people_count_of(total);
        let people_line = format!("{people} in {TEAM_NAME}");
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let chosen_roles = role_ids();
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .px_4()
                    .py_8()
                    .sm(|look| look.px_8().py_10()),
            )
            .child(
                div()
                    .look(Look::new().mx_auto().max_w(rems(42.0)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("People"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(people_line),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_4().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(Look::new().relative().min_w_0().flex_1())
                                    .child(
                                        SearchIcon::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .pointer_events_none()
                                                .absolute()
                                                .left_2p5()
                                                .top_1_2()
                                                .size_4()
                                                .translate_y(relative(-0.5)),
                                        ),
                                    )
                                    .child(
                                        Input::new()
                                            .look(Look::new().pl_8().pr_9())
                                            .r#type("search")
                                            .value(query.to_string())
                                            .on_value_change({
                                                let query = query.clone();
                                                move |text: String| query.set(text)
                                            })
                                            .on_key_down(clear_on_escape)
                                            .placeholder("Search by name or email")
                                            .aria_label("Search by name or email"),
                                    )
                                    .when(has_query, |parent| {
                                        parent.child(
                                            html::button()
                                                .look(clear_search_look())
                                                .on_click({
                                                    let query = query.clone();
                                                    move |_| query.set(String::new())
                                                })
                                                .aria_label("Clear search")
                                                .child(XIcon::new().look(Look::new().size_3p5())),
                                        )
                                    }),
                            )
                            .child(
                                DropdownMenu::new()
                                    .child(
                                        DropdownMenuTrigger::new()
                                            .look(trigger_look)
                                            .child(ListFilterIcon::new())
                                            .child("Role")
                                            .when(has_roles, |parent| {
                                                parent.child(
                                                    div()
                                                        .look(role_count_look())
                                                        .child(
                                                            MotionNumber::new()
                                                                .value(role_count_value),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(Look::new().sr_only())
                                                                .child(" selected"),
                                                        ),
                                                )
                                            }),
                                    )
                                    .child(
                                        DropdownMenuContent::new()
                                            .look(Look::new().w(rems(11.0)))
                                            .align(Align::End)
                                            .children(ROLES.iter().map(|role| {
                                                DropdownMenuCheckboxItem::new()
                                                    .key(role.name)
                                                    .checked(chosen_roles.contains(&role.id))
                                                    .on_checked_change({
                                                        let role = role.clone();
                                                        let role_ids = role_ids.clone();
                                                        move |checked: bool| {
                                                            role_ids.with_mut(|current| {
                                                                *current = toggled_roles(
                                                                    current, role.id, checked,
                                                                );
                                                            });
                                                        }
                                                    })
                                                    .child(role.name)
                                            }))
                                            .child(DropdownMenuSeparator::new())
                                            .child(
                                                DropdownMenuItem::new()
                                                    .disabled(!has_roles)
                                                    .on_click({
                                                        let role_ids = role_ids.clone();
                                                        move |_| role_ids.set(Vec::new())
                                                    })
                                                    .child(XIcon::new())
                                                    .child("Clear filter"),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        AnimatedSize::new().look(Look::new().mt_4()).child(
                            div()
                                .look(Look::new().relative())
                                .children(swap_rows.into_iter().map(|row| {
                                    SwapSlot::new(row.presence, swap_motion, query, role_ids)
                                        .key(row.key)
                                        .slot(row.item)
                                        .on_clear(clear_all)
                                })),
                        ),
                    ),
            )
    }
}
