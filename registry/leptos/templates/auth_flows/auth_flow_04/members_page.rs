use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{Trash2Icon, UsersIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;

use super::choice_select::ChoiceSelect;
use super::console::Console;
use super::data::{
    ALL_ROLES, Ask, Member, OWNER, ROLE_FILTERS, ROLES, invite_problem_of, member_of, shown_members,
};
use super::panel::{Panel, PanelRow, RowPanel, SearchBox};
use super::parts::{TextField, focus_problem, focus_title};
use super::rules::email_problem_of;

#[component]
fn InviteForm(console: Console) -> impl IntoView {
    let email = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let role = RwSignal::new(ROLES[1].to_string());

    let invite = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let address = email.get_untracked().trim().to_string();
        let shape_problem = email_problem_of(&address);
        let known_problem = console
            .members
            .with_untracked(|members| invite_problem_of(members, &address));
        let problem = shape_problem.or(known_problem);
        let has_problem = problem.is_some();
        error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        console.invite(&address, &role.get_untracked());
        email.set(String::new());
        toast::success("Invitation sent", ToastOptions::new());
    };

    view! {
        <Panel>
            <form novalidate=true on:submit=invite class="flex flex-wrap items-start gap-3">
                <div class="min-w-0 flex-1 basis-56">
                    <TextField
                        label="Invite by email"
                        kind="email"
                        placeholder="name@company.com"
                        value=email
                        error=error
                    />
                </div>
                <div class="flex gap-2 max-sm:w-full sm:pt-6.5">
                    <ChoiceSelect
                        label="Role of the invited person"
                        options=&ROLES
                        value=role
                        on_change=move |next: String| role.set(next)
                        class="min-w-28"
                    />
                    <Button r#type="submit">"Send invitation"</Button>
                </div>
            </form>
        </Panel>
    }
}

#[component]
fn MemberRow(console: Console, member: Member) -> impl IntoView {
    let id = member.id;
    let name = member.name;
    let seed = name.clone();
    let is_pending = member.is_pending;
    let first_role = member.role;
    let is_owner = first_role == OWNER;
    let role = Signal::derive(move || {
        let found = console.members.with(|members| member_of(members, id));
        found.map_or_else(|| first_role.clone(), |member| member.role)
    });
    let pending_badge =
        move || is_pending.then(|| view! { <Badge variant=BadgeVariant::Info>"Invited"</Badge> });
    let action = match is_owner {
        true => view! { <Badge variant=BadgeVariant::Secondary>"Owner"</Badge> }.into_any(),
        false => view! {
            <div class="flex items-center gap-1">
                <ChoiceSelect
                    label=format!("Role of {name}")
                    options=&ROLES
                    value=role
                    on_change=move |next: String| console.change_role(id, &next)
                    class="min-w-28"
                />
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label=format!("Remove {name}")
                    on_click=move |_: ev::MouseEvent| console.ask_about(Ask::RemoveMember(id))
                >
                    <Trash2Icon />
                </Button>
            </div>
        }
        .into_any(),
    };
    view! {
        <PanelRow
            lead=move || view! { <Avatar seed=seed.clone() class="size-9" /> }
            title=name
            line=member.email
            badge=pending_badge
        >
            {action}
        </PanelRow>
    }
}

#[component]
pub fn MembersPage(console: Console) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let role = RwSignal::new(ALL_ROLES.to_string());
    let shown = Memo::new(move |_| {
        let members = console.members.get();
        shown_members(&members, &text.get(), &role.get())
    });
    let is_empty = Memo::new(move |_| shown.with(Vec::is_empty));
    let clear = move |_: ev::MouseEvent| {
        text.set(String::new());
        role.set(ALL_ROLES.to_string());
        focus_title();
    };
    let list = move || {
        if is_empty.get() {
            return view! {
                <EmptyState
                    title="Nobody matches"
                    description="Try another name or role."
                    icon=move || view! { <UsersIcon /> }
                >
                    <Button variant=ButtonVariant::Outline on_click=clear>
                        "Clear the filters"
                    </Button>
                </EmptyState>
            }
            .into_any();
        }
        view! {
            <RowPanel label="Members">
                <For
                    each=move || shown.get()
                    key=|member| member.id
                    children=move |member| view! { <MemberRow console=console member=member /> }
                />
            </RowPanel>
        }
        .into_any()
    };
    view! {
        <InviteForm console=console />
        <div class="flex flex-wrap gap-2">
            <SearchBox label="Search people" value=text />
            <div class="w-32 shrink-0">
                <ChoiceSelect
                    label="Filter by role"
                    options=&ROLE_FILTERS
                    value=role
                    on_change=move |next: String| role.set(next)
                />
            </div>
        </div>
        {list}
    }
}
