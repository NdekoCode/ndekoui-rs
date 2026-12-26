use leptos::prelude::*;
use ndekoui_leptos::icons::{SearchIcon, UserMinusIcon};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

use super::choice_menu::{Choice, ChoiceMenu};
use super::invite::role_choices;
use super::model::{EVERYONE, Member, ROLES, Role, Team};

fn filter_choices() -> Vec<Choice> {
    let mut choices = role_choices(&ROLES);
    choices.insert(0, Choice::new(EVERYONE, EVERYONE));
    choices
}

#[component]
fn MemberActions(member: Member, team: RwSignal<Team>) -> impl IntoView {
    let id = member.id;
    let change_role = Callback::new(move |label: String| {
        team.update(|team| team.change_role(id, Role::named(&label)));
    });
    view! {
        <ChoiceMenu
            label=format!("Role of {}", member.name)
            value=member.role.label()
            choices=role_choices(&ROLES)
            on_change=change_role
            class="w-24 shrink-0"
        />
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            attr:aria-label=format!("Remove {}", member.name)
            on_click=move |_| team.update(|team| team.ask_to_remove(&member))
        >
            <UserMinusIcon />
        </Button>
    }
}

#[component]
fn MemberRow(member: Member, team: RwSignal<Team>) -> impl IntoView {
    let name = member.name;
    let email = member.email;
    let seen = member.seen;
    let is_last_owner = team.with_untracked(|team| team.is_last_owner(&member));
    let you = member
        .is_you
        .then(|| view! { <Badge variant=BadgeVariant::Secondary>"You"</Badge> });
    let only_owner = is_last_owner.then(|| {
        view! { <p class="text-muted-foreground shrink-0 px-2 text-right text-xs @2xl:w-34">"Only owner"</p> }
    });
    let can_change = !is_last_owner;
    let actions = can_change.then(|| view! { <MemberActions member=member team=team /> });
    view! {
        <li class="flex items-center gap-3 py-2.5">
            <Avatar seed=name class="size-9" />
            <div class="min-w-0 flex-1">
                <p class="flex items-center gap-1.5 text-[13px] font-medium">
                    <span class="truncate">{name}</span>
                    {you}
                </p>
                <p class="text-muted-foreground truncate text-xs">{email}</p>
            </div>
            <p class="text-muted-foreground hidden w-24 shrink-0 text-xs @2xl:block">{seen}</p>
            {only_owner}
            {actions}
        </li>
    }
}

#[component]
pub fn RemoveDialog(team: RwSignal<Team>) -> impl IntoView {
    let is_open = Signal::derive(move || team.with(|team| team.leaving.is_some()));
    let name = move || team.with(|team| team.leaving_name);
    let follow_open = move |next: bool| {
        if !next {
            team.update(|team| team.leaving = None);
        }
    };
    view! {
        <AlertDialog open=is_open on_open_change=follow_open>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Remove " {name}</AlertDialogTitle>
                    <AlertDialogDescription>
                        "Their work stays here. They need a new invitation to come back."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Keep them"</AlertDialogCancel>
                    <AlertDialogAction
                        variant=ButtonVariant::Destructive
                        on_click=move |_| team.update(Team::remove)
                    >
                        <UserMinusIcon />
                        "Remove member"
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}

#[component]
pub fn MemberList(team: RwSignal<Team>) -> impl IntoView {
    let shown = Memo::new(move |_| team.with(Team::shown));
    let has_members = move || shown.with(|shown| !shown.is_empty());
    let query = Signal::derive(move || team.with(|team| team.query.clone()));
    let filter = Signal::derive(move || team.with(|team| team.filter.clone()));
    let change_filter = Callback::new(move |label: String| {
        team.update(|team| team.filter = label);
    });
    let rows = move || {
        let shown = shown.get().into_iter();
        shown
            .map(|member| view! { <MemberRow member=member team=team /> })
            .collect_view()
    };
    let empty = move || {
        view! {
            <EmptyState
                title="No member matches"
                description="Try another name or show every role."
            >
                <Button
                    variant=ButtonVariant::Outline
                    on_click=move |_| team.update(Team::clear_filters)
                >
                    "Show everyone"
                </Button>
            </EmptyState>
        }
    };
    view! {
        <div class="flex gap-2">
            <div class="relative min-w-0 flex-1">
                <SearchIcon class="text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" />
                <Input
                    attr:r#type="search"
                    attr:aria-label="Search a member"
                    attr:placeholder="Search a member"
                    value=query
                    on_value_change=move |text: String| team.update(|team| team.query = text)
                    class="pl-8"
                />
            </div>
            <ChoiceMenu
                label="Shown roles"
                value=filter
                choices=filter_choices()
                on_change=change_filter
                class="w-28 @lg:w-32"
            />
        </div>
        <Show when=has_members fallback=empty>
            <ul class="flex flex-col">{rows}</ul>
        </Show>
    }
}
