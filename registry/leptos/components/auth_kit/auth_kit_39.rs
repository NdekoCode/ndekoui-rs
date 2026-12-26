use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon, RefreshCwIcon, TriangleAlertIcon};
use ndekoui_leptos::position::Align;

use crate::components::auth_kit::parts::account_kit::{
    ASSIGNABLE_ROLES, AccountPanel, PANEL_FOOT, ROW, RowText,
};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::recipes::ControlSize;
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const SYNC_MS: u64 = 1700;

const NO_ACCESS: &str = "none";

#[derive(Clone, Copy, PartialEq, Eq)]
struct Group {
    name: &'static str,
    people: usize,
    role: &'static str,
}

const GROUPS: [Group; 4] = [
    Group {
        name: "Design and research",
        people: 8,
        role: "member",
    },
    Group {
        name: "IT administrators",
        people: 2,
        role: "admin",
    },
    Group {
        name: "Accounting",
        people: 1,
        role: "viewer",
    },
    Group {
        name: "Freelancers and external partners",
        people: 5,
        role: NO_ACCESS,
    },
];

const SKIPPED: [(&str, &str); 2] = [
    ("Juno Hask", "No email in the directory"),
    ("Lena Marsh", "Same email as Priya Sandhill"),
];

type Roles = [&'static str; GROUPS.len()];

#[derive(Clone, Copy, PartialEq, Eq)]
enum SyncState {
    Idle,
    Running,
    Fresh,
    Paused,
}

fn first_roles() -> Roles {
    GROUPS.map(|group| group.role)
}

fn tone_of(sync: SyncState) -> StatusOrbTone {
    match sync {
        SyncState::Running => StatusOrbTone::Loading,
        SyncState::Paused => StatusOrbTone::Neutral,
        _ => StatusOrbTone::Success,
    }
}

fn title_of(sync: SyncState) -> &'static str {
    match sync {
        SyncState::Running => "Syncing now",
        SyncState::Paused => "Sync is paused",
        _ => "In sync",
    }
}

fn line_of(sync: SyncState) -> &'static str {
    match sync {
        SyncState::Idle => "Last run 14 minutes ago, next one in 46 minutes",
        SyncState::Running => "Reading groups and people from your directory",
        SyncState::Fresh => "Last run just now, next one in an hour",
        SyncState::Paused => "People who leave your company keep their access here",
    }
}

fn mapped_people_of(roles: &Roles) -> usize {
    let mut people = 0;
    for (index, group) in GROUPS.iter().enumerate() {
        if roles[index] != NO_ACCESS {
            people += group.people;
        }
    }
    people
}

fn unmapped_count_of(roles: &Roles) -> usize {
    roles.iter().filter(|role| **role == NO_ACCESS).count()
}

fn unmapped_line_of(count: usize) -> String {
    let groups = count_of(count, "group has", Some("groups have"));
    format!("{groups} no role. Those people cannot sign in.")
}

fn role_items() -> Vec<ItemLabel> {
    let mut items = vec![ItemLabel::new(NO_ACCESS, "No access")];
    for role in ASSIGNABLE_ROLES {
        items.push(ItemLabel::new(role.value(), role.label()));
    }
    items
}

fn role_named(value: Option<String>) -> &'static str {
    let picked = value.unwrap_or_default();
    let mut roles = ASSIGNABLE_ROLES.iter().map(|role| role.value());
    let found = roles.find(|role| *role == picked);
    found.unwrap_or(NO_ACCESS)
}

fn sync_icon_class_of(sync: SyncState) -> &'static str {
    if sync == SyncState::Running {
        return "size-3.5 animate-spin";
    }
    "size-3.5"
}

#[component]
fn GroupRow(index: usize, roles: RwSignal<Roles>) -> impl IntoView {
    let group = GROUPS[index];
    let value = Signal::derive(move || {
        let role = roles.with(|roles| roles[index]);
        Some(Some(role.to_string()))
    });
    let change = move |value: Option<String>| {
        roles.update(|roles| roles[index] = role_named(value));
    };
    let options = move || {
        let options = ASSIGNABLE_ROLES
            .iter()
            .map(|role| view! { <SelectItem value=role.value()>{role.label()}</SelectItem> });
        options.collect_view()
    };
    view! {
        <li class=ROW>
            <RowText title=group.name line=count_of(group.people, "person", Some("people")) />
            <Select items=role_items() value=value on_value_change=change>
                <SelectTrigger
                    size=ControlSize::Sm
                    attr:aria-label=format!("Role for {}", group.name)
                    class="w-30 shrink-0"
                >
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align=Align::End>
                    <SelectItem value=NO_ACCESS>"No access"</SelectItem>
                    {options}
                </SelectContent>
            </Select>
        </li>
    }
}

#[component]
pub fn AuthKit39() -> impl IntoView {
    let sync = RwSignal::new(SyncState::Idle);
    let roles = RwSignal::new(first_roles());
    let shows_skipped = RwSignal::new(false);
    let timeouts = use_timeouts();
    let unmapped = Memo::new(move |_| roles.with(unmapped_count_of));
    let mapped = move || roles.with(mapped_people_of);
    let has_unmapped = Signal::derive(move || unmapped.get() > 0);
    let is_paused = Memo::new(move |_| sync.get() == SyncState::Paused);
    let is_running = Signal::derive(move || sync.get() == SyncState::Running);
    let tone = Signal::derive(move || tone_of(sync.get()));
    let title = Signal::derive(move || title_of(sync.get()).to_string());
    let line = Signal::derive(move || line_of(sync.get()).to_string());
    let icon_class = Signal::derive(move || sync_icon_class_of(sync.get()).to_string());
    let run = move |_: ev::MouseEvent| {
        sync.set(SyncState::Running);
        timeouts.schedule(move || sync.set(SyncState::Fresh), SYNC_MS);
    };
    let toggle_pause = move |_: ev::MouseEvent| {
        if is_paused.get_untracked() {
            sync.set(SyncState::Running);
            timeouts.schedule(move || sync.set(SyncState::Fresh), SYNC_MS);
            return;
        }
        timeouts.clear_all();
        sync.set(SyncState::Paused);
    };
    let toggle_skipped =
        move |_: ev::MouseEvent| shows_skipped.update(|is_open| *is_open = !*is_open);
    let rows = (0..GROUPS.len()).map(move |index| view! { <GroupRow index=index roles=roles /> });
    let skipped = SKIPPED.iter().map(|(name, reason)| {
        view! {
            <li class="flex items-center gap-3">
                <Avatar seed=*name class="size-7" />
                <RowText title=*name line=*reason />
            </li>
        }
    });
    let pause = || {
        view! {
            <PauseIcon class="size-3.5" />
            "Pause"
        }
    };
    let people_line = move || count_of(mapped(), "person with access", Some("people with access"));

    view! {
        <AccountPanel
            class="max-w-2xl"
            title="Directory sync"
            line="People and roles follow the groups of your company directory"
        >
            <div class="bg-foreground/[0.03] mx-4 mb-3 flex flex-wrap items-center gap-3 rounded-lg p-3 sm:mx-5">
                <div role="status" class="flex min-w-0 flex-1 basis-56 items-start gap-3">
                    <StatusOrb tone=tone />
                    <RowText title=title line=line />
                </div>
                <div class="flex gap-1.5">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=toggle_pause
                    >
                        <Show when=move || is_paused.get() fallback=pause>
                            <PlayIcon class="size-3.5" />
                            "Resume"
                        </Show>
                    </Button>
                    <Show when=move || !is_paused.get()>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            class="rounded-md"
                            disabled=is_running
                            on_click=run
                        >
                            <RefreshCwIcon class=icon_class />
                            "Sync now"
                        </Button>
                    </Show>
                </div>
            </div>
            <ul class="hairline-divide-y divide-border flex flex-col">{rows.collect_view()}</ul>
            <Fold open=has_unmapped>
                <p
                    role="status"
                    class="text-warning-foreground flex items-start gap-2 px-4 py-3 text-xs text-pretty sm:px-5"
                >
                    <TriangleAlertIcon class="size-4 shrink-0" />
                    {move || unmapped_line_of(unmapped.get())}
                </p>
            </Fold>
            <Fold open=shows_skipped id="auth-kit-39-skipped">
                <ul class="bg-foreground/[0.03] mx-4 mb-3 flex flex-col gap-3 rounded-lg p-3 sm:mx-5">
                    {skipped.collect_view()}
                </ul>
            </Fold>
            <div class=PANEL_FOOT>
                <span class="tabular-nums">{people_line}</span>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:aria-expanded=move || shows_skipped.get().to_string()
                    attr:aria-controls="auth-kit-39-skipped"
                    on_click=toggle_skipped
                >
                    <Show
                        when=move || shows_skipped.get()
                        fallback=|| "See the 2 people skipped"
                    >
                        "Hide the 2 people skipped"
                    </Show>
                </Button>
            </div>
        </AccountPanel>
    }
}
