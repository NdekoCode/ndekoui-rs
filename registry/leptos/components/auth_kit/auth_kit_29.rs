use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{EllipsisIcon, LinkIcon, SearchIcon, SendIcon, UserMinusIcon};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::account_kit::{AccountPanel, OrgRole, RoleSelect};
use crate::components::lib::words::count_of;
use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

const ALL: &str = "all";

const ACTIVE: &str = "active";

const PENDING: &str = "pending";

const PERSON_CELL: &str = "w-full max-w-0 py-2.5 ps-4 sm:ps-5";

const SEEN_CELL: &str = "text-muted-foreground hidden text-xs whitespace-nowrap sm:table-cell";

#[derive(Clone, PartialEq)]
struct Member {
    name: &'static str,
    email: &'static str,
    role: OrgRole,
    seen: &'static str,
    is_pending: bool,
}

fn members() -> Vec<Member> {
    vec![
        Member {
            name: "Ines Valcourt",
            email: "ines@fernhollow.example",
            role: OrgRole::Owner,
            seen: "Now",
            is_pending: false,
        },
        Member {
            name: "Oskar Lindqvist-Moreau",
            email: "oskar.lindqvist-moreau@fernhollow.example",
            role: OrgRole::Admin,
            seen: "2 hours ago",
            is_pending: false,
        },
        Member {
            name: "Priya Sandhill",
            email: "priya@fernhollow.example",
            role: OrgRole::Member,
            seen: "Yesterday",
            is_pending: false,
        },
        Member {
            name: "Tomas Reyle",
            email: "tomas@fernhollow.example",
            role: OrgRole::Viewer,
            seen: "12 December",
            is_pending: false,
        },
        Member {
            name: "Amara Dunfield",
            email: "amara@fernhollow.example",
            role: OrgRole::Member,
            seen: "Invited 3 days ago",
            is_pending: true,
        },
        Member {
            name: "Juno Hask",
            email: "juno.hask@quillmoor.example",
            role: OrgRole::Viewer,
            seen: "Invited today",
            is_pending: true,
        },
    ]
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new(ALL, "Everyone"),
        Segment::new(ACTIVE, "Active"),
        Segment::new(PENDING, "Pending"),
    ]
}

fn is_in_group(member: &Member, group: &str) -> bool {
    match group {
        ACTIVE => !member.is_pending,
        PENDING => member.is_pending,
        _ => true,
    }
}

fn is_named(member: &Member, search: &str) -> bool {
    let query = search.trim().to_lowercase();
    let name = member.name.to_lowercase();
    name.contains(&query) || member.email.contains(&query)
}

fn shown_of(members: &[Member], search: &str, group: &str) -> Vec<Member> {
    let mut shown = members.to_vec();
    shown.retain(|member| is_in_group(member, group));
    shown.retain(|member| is_named(member, search));
    shown
}

fn summary_of(members: &[Member]) -> String {
    let pending = members.iter().filter(|member| member.is_pending).count();
    let active = members.len() - pending;
    let people = count_of(active, "member", None);
    let invitations = count_of(pending, "pending invitation", None);
    format!("{people}, {invitations}")
}

fn removal_title_of(member: &Member) -> String {
    if member.is_pending {
        return format!("Withdraw the invitation of {}", member.name);
    }
    format!("Remove {}", member.name)
}

fn removal_line_of(member: &Member) -> &'static str {
    if member.is_pending {
        return "The link in their email stops working. You can invite them again later.";
    }
    "They lose access right away. Their projects stay with the organisation."
}

fn removal_action_of(member: &Member) -> &'static str {
    if member.is_pending {
        return "Withdraw invitation";
    }
    "Remove member"
}

fn removed_line_of(member: &Member) -> String {
    if member.is_pending {
        return format!("Invitation of {} withdrawn", member.name);
    }
    format!("{} removed", member.name)
}

fn role_in(people: &[Member], email: &str) -> OrgRole {
    let member = people.iter().find(|person| person.email == email);
    member.map_or(OrgRole::Viewer, |person| person.role)
}

#[component]
fn MemberRow(
    member: Member,
    people: RwSignal<Vec<Member>>,
    on_remove: Callback<Member>,
) -> impl IntoView {
    let is_owner = member.role == OrgRole::Owner;
    let is_pending = member.is_pending;
    let name = member.name;
    let email = member.email;
    let action = removal_action_of(&member);
    let removed = StoredValue::new(member.clone());
    let role = Signal::derive(move || people.with(|people| role_in(people, email)));
    let change_role = move |role: OrgRole| {
        people.update(|people| {
            for person in people.iter_mut() {
                if person.email == email {
                    person.role = role;
                }
            }
        });
    };
    let send_again = move |_: ev::MouseEvent| {
        let line = format!("Invitation sent again to {name}");
        toast::success(line, ToastOptions::new());
    };
    let copy_link = move |_: ev::MouseEvent| {
        toast::message("The profile link would be copied", ToastOptions::new());
    };
    let ask = move |_: ev::MouseEvent| on_remove.run(removed.get_value());
    let role_view = if is_owner {
        view! { <span class="text-muted-foreground px-2 text-[13px]">"Owner"</span> }.into_any()
    } else {
        view! {
            <RoleSelect
                value=role
                label=format!("Role of {name}")
                on_value_change=change_role
            />
        }
        .into_any()
    };
    view! {
        <TableRow>
            <TableCell class=PERSON_CELL>
                <div class="flex min-w-0 items-center gap-3">
                    <Avatar seed=name class="size-8 shrink-0" />
                    <div class="flex min-w-0 flex-col gap-0.5">
                        <span class="flex min-w-0 items-center gap-1.5">
                            <span class="truncate text-[13px] font-medium">{name}</span>
                            {is_pending
                                .then(|| {
                                    view! { <Badge variant=BadgeVariant::Warning>"Pending"</Badge> }
                                })}
                        </span>
                        <span class="text-muted-foreground truncate text-xs">{email}</span>
                    </div>
                </div>
            </TableCell>
            <TableCell class=SEEN_CELL>{member.seen}</TableCell>
            <TableCell class="text-end">{role_view}</TableCell>
            <TableCell class="pe-3 text-end sm:pe-4">
                <DropdownMenu disabled=is_owner>
                    <DropdownMenuTrigger
                        class=button_variants(ButtonVariant::Ghost, ButtonSize::IconSm)
                        disabled=is_owner
                        attr:aria-label=format!("Actions for {name}")
                    >
                        <EllipsisIcon class="size-4" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::End class="w-48">
                        {is_pending
                            .then(|| {
                                view! {
                                    <DropdownMenuItem on_click=send_again>
                                        <SendIcon />
                                        "Send again"
                                    </DropdownMenuItem>
                                }
                            })}
                        <DropdownMenuItem on_click=copy_link>
                            <LinkIcon />
                            "Copy profile link"
                        </DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem
                            variant=DropdownMenuItemVariant::Destructive
                            on_click=ask
                        >
                            <UserMinusIcon />
                            {action}
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </TableCell>
        </TableRow>
    }
}

#[component]
pub fn AuthKit29() -> impl IntoView {
    let people = RwSignal::new(members());
    let search = RwSignal::new(String::new());
    let group = RwSignal::new(ALL.to_string());
    let target = RwSignal::new(None::<Member>);
    let is_asking = RwSignal::new(false);
    let shown = Memo::new(move |_| {
        let query = search.get();
        let picked = group.get();
        people.with(|people| shown_of(people, &query, &picked))
    });
    let is_empty = move || shown.with(Vec::is_empty);
    let line = Signal::derive(move || people.with(|people| summary_of(people)));

    let ask = Callback::new(move |member: Member| {
        target.set(Some(member));
        is_asking.set(true);
    });
    let remove = move |_: ev::MouseEvent| {
        let Some(member) = target.get_untracked() else {
            return;
        };
        people.update(|people| people.retain(|person| person.email != member.email));
        is_asking.set(false);
        toast::success(removed_line_of(&member), ToastOptions::new());
    };
    let clear = move |_: ev::MouseEvent| {
        search.set(String::new());
        group.set(ALL.to_string());
    };
    let change_search = move |value: String| search.set(value);
    let change_group = move |value: String| group.set(value);
    let change_asking = move |is_open: bool| is_asking.set(is_open);

    let table = move || {
        view! {
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead class="ps-4 sm:ps-5">"Person"</TableHead>
                        <TableHead class="hidden sm:table-cell">"Last seen"</TableHead>
                        <TableHead class="pe-4 text-end">"Role"</TableHead>
                        <TableHead>
                            <span class="sr-only">"Actions"</span>
                        </TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <For each=move || shown.get() key=|member| member.email let:member>
                        <MemberRow member=member people=people on_remove=ask />
                    </For>
                </TableBody>
            </Table>
        }
    };
    let removal = move || {
        let member = target.get()?;
        let title = removal_title_of(&member);
        let line = removal_line_of(&member);
        let action = removal_action_of(&member);
        let question = view! {
            <AlertDialogHeader>
                <AlertDialogTitle>{title}</AlertDialogTitle>
                <AlertDialogDescription>{line}</AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel>"Keep"</AlertDialogCancel>
                <AlertDialogAction variant=ButtonVariant::Destructive on_click=remove>
                    {action}
                </AlertDialogAction>
            </AlertDialogFooter>
        };
        Some(question)
    };

    view! {
        <AccountPanel class="max-w-3xl" title="Members" line=line>
            <div class="flex flex-wrap items-center gap-2 px-4 pb-3 sm:px-5">
                <div class="relative min-w-0 flex-1 basis-52">
                    <SearchIcon class="text-muted-foreground pointer-events-none absolute inset-y-0 start-2.5 my-auto size-4" />
                    <Input
                        attr:r#type="search"
                        attr:aria-label="Search members"
                        attr:placeholder="Search by name or email"
                        value=search
                        on_value_change=change_search
                        class="ps-8"
                    />
                </div>
                <Segments
                    value=group
                    segments=segments()
                    label="Show"
                    on_value_change=change_group
                />
            </div>
            <Show when=is_empty fallback=table>
                <div
                    role="status"
                    class="bg-foreground/[0.03] mx-4 mb-4 flex flex-col items-center gap-3 rounded-lg px-4 py-10 text-center sm:mx-5"
                >
                    <p class="text-muted-foreground text-pretty">"Nobody matches this search."</p>
                    <Button variant=ButtonVariant::Outline on_click=clear>
                        "Show everyone"
                    </Button>
                </div>
            </Show>
            <AlertDialog open=is_asking on_open_change=change_asking>
                <AlertDialogContent>{removal}</AlertDialogContent>
            </AlertDialog>
        </AccountPanel>
    }
}
