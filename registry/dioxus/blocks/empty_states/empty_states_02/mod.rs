pub mod data;
pub mod motion_parts;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ListFilterIcon, SearchIcon, XIcon};
use ndekoui_dioxus::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::position::Align;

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

const LIST: &str = "bg-card hairline-ring ring-border hairline-divide-y divide-border overflow-clip rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CLEAR_SEARCH: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 absolute end-1.5 top-1/2 inline-flex size-6 -translate-y-1/2 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]";

const ROLE_COUNT: &str = "bg-primary/10 text-primary-ink -me-1.5 inline-flex h-5 min-w-5 items-center justify-center rounded-full px-1.5 text-xs";

/// Every role id has its role in `ROLES`.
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

/// A list that leaves keeps the people it last drew, as React keeps the
/// element it rendered last while it leaves.
fn kept_members_of(
    current: Vec<&'static Member>,
    previous: &[&'static Member],
) -> Vec<&'static Member> {
    if !current.is_empty() {
        return current;
    }
    previous.to_vec()
}

/// The notice that leaves keeps the line it last drew.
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

#[component]
fn MemberRow(member: &'static Member) -> Element {
    rsx! {
        li { class: "flex h-14 items-center gap-3 px-3",
            Avatar { class: "size-8", seed: member.name }
            div { class: "min-w-0 flex-1",
                p { class: "truncate text-[13px] font-medium", "{member.name}" }
                p { class: "text-muted-foreground truncate text-xs", "{member.email}" }
            }
            Badge { variant: BadgeVariant::Outline, {role_name_of(member.role_id)} }
        }
    }
}

#[component]
fn NoMatch(line: String, on_clear: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex flex-col items-center px-6 py-12 text-center",
            span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                SearchIcon {}
            }
            p { class: "mt-4 text-sm font-medium", "No people match" }
            p { class: "text-muted-foreground mt-1 max-w-sm text-[13px] text-balance",
                "{line}"
            }
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| on_clear.call(()),
                class: "mt-4",
                XIcon {}
                "Clear filters"
            }
        }
    }
}

/// The people the search and the filter keep, or, once they keep nobody,
/// the people the list drew last.
#[component]
fn MemberList(query: Signal<String>, role_ids: Signal<Vec<RoleId>>) -> Element {
    let mut kept = use_hook(|| CopyValue::new(Vec::<&'static Member>::new()));
    let current = shown_members_of(&query.read(), &role_ids.read());
    let shown = kept_members_of(current, &kept.peek());
    *kept.write() = shown.clone();
    rsx! {
        for member in shown {
            MemberRow { key: "{member.id}", member }
        }
    }
}

/// The notice, keeping the line it drew last once someone matches.
#[component]
fn KeptNoMatch(
    query: Signal<String>,
    role_ids: Signal<Vec<RoleId>>,
    on_clear: EventHandler<()>,
) -> Element {
    let mut kept = use_hook(|| CopyValue::new(None::<String>));
    let previous = kept.cloned();
    let line = kept_line_of(&query.read(), &role_ids.read(), previous.as_ref());
    *kept.write() = Some(line.clone());
    rsx! {
        NoMatch { line, on_clear }
    }
}

/// The slot below the search, fading between the people and the notice.
#[component]
fn SwapSlot(
    slot: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
    query: Signal<String>,
    role_ids: Signal<Vec<RoleId>>,
    on_clear: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    if slot == LIST_SLOT {
        return rsx! {
            ul {
                aria_label: "People",
                class: LIST,
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                MemberList { query, role_ids }
            }
        };
    }
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            KeptNoMatch { query, role_ids, on_clear }
        }
    }
}

/// A people list whose search and role filter match nobody, saying what is
/// applied and how to get everyone back with Clear filters.
#[component]
pub fn EmptyStates02() -> Element {
    let mut query = use_signal(|| INITIAL_QUERY.to_string());
    let mut role_ids = use_signal(|| INITIAL_ROLES.to_vec());
    let shown = shown_members_of(&query.read(), &role_ids.read());
    let has_matches = !shown.is_empty();
    let has_query = !query.read().is_empty();
    let role_count = role_ids.read().len();
    let has_roles = role_count > 0;
    let role_count_value = role_count as f64;
    let slot = slot_of(has_matches);
    let swap = use_swap(&slot, |slot: &&'static str| *slot);
    let swap_rows = swap.rows();
    let swap_motion = fade_presence();
    let clear_all = move |()| {
        query.set(String::new());
        role_ids.set(Vec::new());
    };
    let clear_on_escape = move |event: KeyboardEvent| {
        if event.key() != Key::Escape {
            return;
        }
        event.prevent_default();
        query.set(String::new());
    };
    let total = MEMBERS.len();
    let people = people_count_of(total);
    let people_line = format!("{people} in {TEAM_NAME}");
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let chosen_roles = role_ids();
    rsx! {
        div { class: "bg-background text-foreground min-h-svh px-4 py-8 sm:px-8 sm:py-10",
            div { class: "mx-auto max-w-2xl",
                h1 { class: "text-sm font-semibold", "People" }
                p { class: "text-muted-foreground text-xs", "{people_line}" }
                div { class: "mt-4 flex items-center gap-2",
                    div { class: "relative min-w-0 flex-1",
                        SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" }
                        Input {
                            r#type: "search",
                            value: "{query}",
                            on_value_change: move |text: String| query.set(text),
                            onkeydown: clear_on_escape,
                            placeholder: "Search by name or email",
                            aria_label: "Search by name or email",
                            class: "ps-8 pe-9",
                        }
                        if has_query {
                            button {
                                r#type: "button",
                                onclick: move |_| query.set(String::new()),
                                aria_label: "Clear search",
                                class: CLEAR_SEARCH,
                                XIcon { class: "size-3.5" }
                            }
                        }
                    }
                    DropdownMenu {
                        DropdownMenuTrigger { class: trigger_class,
                            ListFilterIcon {}
                            "Role"
                            if has_roles {
                                span { class: ROLE_COUNT,
                                    MotionNumber { value: role_count_value }
                                    span { class: "sr-only", " selected" }
                                }
                            }
                        }
                        DropdownMenuContent { align: Align::End, class: "w-44",
                            for role in ROLES.iter() {
                                DropdownMenuCheckboxItem {
                                    key: "{role.name}",
                                    checked: chosen_roles.contains(&role.id),
                                    on_checked_change: move |checked: bool| {
                                        role_ids.with_mut(|current| *current = toggled_roles(current, role.id, checked));
                                    },
                                    "{role.name}"
                                }
                            }
                            DropdownMenuSeparator {}
                            DropdownMenuItem {
                                disabled: !has_roles,
                                onclick: move |_| role_ids.set(Vec::new()),
                                XIcon {}
                                "Clear filter"
                            }
                        }
                    }
                }
                AnimatedSize { class: "mt-4",
                    div { class: "relative",
                        for row in swap_rows {
                            SwapSlot {
                                key: "{row.key}",
                                slot: row.item,
                                presence: row.presence,
                                motion: swap_motion,
                                query,
                                role_ids,
                                on_clear: clear_all,
                            }
                        }
                    }
                }
            }
        }
    }
}
