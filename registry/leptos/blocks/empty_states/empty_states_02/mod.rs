pub mod data;
pub mod motion_parts;

use leptos::prelude::*;
use ndekoui_leptos::icons::{ListFilterIcon, SearchIcon, XIcon};
use ndekoui_leptos::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::position::Align;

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

use self::data::{INITIAL_QUERY, INITIAL_ROLES, MEMBERS, Member, ROLES, Role, RoleId, TEAM_NAME};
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

fn member_row_of(member: &'static Member) -> impl IntoView {
    view! {
        <li class="flex h-14 items-center gap-3 px-3">
            <Avatar class="size-8" seed=member.name />
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px] font-medium">{member.name}</p>
                <p class="text-muted-foreground truncate text-xs">{member.email}</p>
            </div>
            <Badge variant=BadgeVariant::Outline>{role_name_of(member.role_id)}</Badge>
        </li>
    }
}

fn role_item_of(role: &'static Role, role_ids: RwSignal<Vec<RoleId>>) -> impl IntoView {
    let role_id = role.id;
    let is_checked = Signal::derive(move || role_ids.with(|role_ids| role_ids.contains(&role_id)));
    let toggle = move |checked: bool| {
        role_ids.update(|current| *current = toggled_roles(current, role_id, checked));
    };
    view! {
        <DropdownMenuCheckboxItem checked=is_checked on_checked_change=toggle>
            {role.name}
        </DropdownMenuCheckboxItem>
    }
}

#[component]
fn NoMatch(line: Memo<String>, on_clear: Callback<()>) -> impl IntoView {
    view! {
        <div class="flex flex-col items-center px-6 py-12 text-center">
            <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                <SearchIcon />
            </span>
            <p class="mt-4 text-sm font-medium">"No people match"</p>
            <p class="text-muted-foreground mt-1 max-w-sm text-[13px] text-balance">
                {move || line.get()}
            </p>
            <Button variant=ButtonVariant::Outline on_click=move |_| on_clear.run(()) class="mt-4">
                <XIcon />
                "Clear filters"
            </Button>
        </div>
    }
}

/// The slot below the search, fading between the people and the notice.
#[component]
fn SwapSlot(
    kind: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    query: RwSignal<String>,
    role_ids: RwSignal<Vec<RoleId>>,
    on_clear: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let style = move || presence.style();
    if kind == LIST_SLOT {
        let shown = Memo::new(move |previous: Option<&Vec<&'static Member>>| {
            let roles_now = role_ids.get();
            let current = query.with(|query| shown_members_of(query, &roles_now));
            let Some(previous) = previous else {
                return current;
            };
            kept_members_of(current, previous)
        });
        return view! {
            <ul aria-label="People" class=LIST style=style node_ref=presence.node()>
                <For each=move || shown.get() key=|member| member.id let:member>
                    {member_row_of(member)}
                </For>
            </ul>
        }
        .into_any();
    }
    let line = Memo::new(move |previous: Option<&String>| {
        let roles_now = role_ids.get();
        query.with(|query| kept_line_of(query, &roles_now, previous))
    });
    view! {
        <div style=style node_ref=presence.node()>
            <NoMatch line=line on_clear=on_clear />
        </div>
    }
    .into_any()
}

/// A people list whose search and role filter match nobody, saying what is
/// applied and how to get everyone back with Clear filters.
#[component]
pub fn EmptyStates02() -> impl IntoView {
    let query = RwSignal::new(INITIAL_QUERY.to_string());
    let role_ids = RwSignal::new(INITIAL_ROLES.to_vec());
    let has_matches = Memo::new(move |_| {
        let roles_now = role_ids.get();
        let shown = query.with(|query| shown_members_of(query, &roles_now));
        !shown.is_empty()
    });
    let has_query = Memo::new(move |_| query.with(|query| !query.is_empty()));
    let role_count = Memo::new(move |_| role_ids.with(Vec::len));
    let has_roles = Memo::new(move |_| role_count.get() > 0);
    let role_count_value = Signal::derive(move || role_count.get() as f64);
    let slot = Memo::new(move |_| slot_of(has_matches.get()));
    let swap = use_swap(slot, |slot: &&'static str| *slot);
    let swap_motion = Signal::stored(fade_presence());
    let clear_all = Callback::new(move |()| {
        query.set(String::new());
        role_ids.set(Vec::new());
    });
    let clear_on_escape = move |event: leptos::ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        query.set(String::new());
    };
    let value = Signal::derive(move || query.get());
    let change_query = move |text: String| query.set(text);
    let total = MEMBERS.len();
    let people = people_count_of(total);
    let people_line = format!("{people} in {TEAM_NAME}");
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let role_items = move || {
        let items = ROLES.iter().map(|role| role_item_of(role, role_ids));
        items.collect_view()
    };
    view! {
        <div class="bg-background text-foreground min-h-svh px-4 py-8 sm:px-8 sm:py-10">
            <div class="mx-auto max-w-2xl">
                <h1 class="text-sm font-semibold">"People"</h1>
                <p class="text-muted-foreground text-xs">{people_line}</p>
                <div class="mt-4 flex items-center gap-2">
                    <div class="relative min-w-0 flex-1">
                        <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" />
                        <Input
                            attr:r#type="search"
                            value=value
                            on_value_change=change_query
                            on:keydown=clear_on_escape
                            attr:placeholder="Search by name or email"
                            attr:aria-label="Search by name or email"
                            class="ps-8 pe-9"
                        />
                        <Show when=move || has_query.get()>
                            <button
                                type="button"
                                on:click=move |_| query.set(String::new())
                                aria-label="Clear search"
                                class=CLEAR_SEARCH
                            >
                                <XIcon class="size-3.5" />
                            </button>
                        </Show>
                    </div>
                    <DropdownMenu>
                        <DropdownMenuTrigger class=trigger_class>
                            <ListFilterIcon />
                            "Role"
                            <Show when=move || has_roles.get()>
                                <span class=ROLE_COUNT>
                                    <MotionNumber value=role_count_value />
                                    <span class="sr-only">" selected"</span>
                                </span>
                            </Show>
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End class="w-44">
                            {role_items}
                            <DropdownMenuSeparator />
                            <DropdownMenuItem
                                disabled=move || !has_roles.get()
                                on_click=move |_| role_ids.set(Vec::new())
                            >
                                <XIcon />
                                "Clear filter"
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </div>
                <AnimatedSize class="mt-4">
                    <div class="relative">
                        <For each=move || swap.rows() key=|row| row.key let:row>
                            <SwapSlot
                                kind=row.item
                                presence=row.presence
                                motion=swap_motion
                                query=query
                                role_ids=role_ids
                                on_clear=clear_all
                            />
                        </For>
                    </div>
                </AnimatedSize>
            </div>
        </div>
    }
}
