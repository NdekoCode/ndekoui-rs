use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronDownIcon, GlobeIcon, LinkIcon, LockIcon};
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::Button;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::switch::Switch;

use super::parts::library::{CARD, ENTER};

const SHARE_LINK: &str = "https://notes.example/s/garden-plan";

const ROLE_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 flex h-7 shrink-0 cursor-pointer items-center gap-1 rounded-md px-2 text-xs outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-3.5";

const GLYPH: &str = "bg-foreground/5 text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-md [&_svg]:size-4";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Edit,
    Comment,
    View,
}

impl Role {
    const ALL: [Self; 3] = [Self::Edit, Self::Comment, Self::View];

    fn label(self) -> &'static str {
        match self {
            Self::Edit => "Can edit",
            Self::Comment => "Can comment",
            Self::View => "Can view",
        }
    }

    fn of(label: &str) -> Self {
        let found = Self::ALL.into_iter().find(|role| role.label() == label);
        found.unwrap_or(Self::View)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Member {
    name: String,
    email: String,
    role: Role,
    is_pending: bool,
}

fn member_of(name: &str, email: &str, role: Role) -> Member {
    Member {
        name: name.to_string(),
        email: email.to_string(),
        role,
        is_pending: false,
    }
}

fn first_members() -> Vec<Member> {
    vec![
        member_of("Ilan Brandt", "ilan@garden.example", Role::Edit),
        member_of("Noor Haddad", "noor@garden.example", Role::Comment),
    ]
}

fn invite_problem_of(email: &str, members: &[Member]) -> Option<&'static str> {
    let Some((name, domain)) = email.split_once('@') else {
        return Some("Enter an email address, like mira@garden.example");
    };
    let has_dot = domain.contains('.') && !domain.ends_with('.');
    let is_complete = !name.is_empty() && has_dot;
    if !is_complete {
        return Some("The end of this address is missing");
    }
    let is_known = members.iter().any(|member| member.email == email);
    is_known.then_some("This person already has access")
}

fn invited(email: &str, role: Role) -> Member {
    Member {
        name: email.to_string(),
        email: email.to_string(),
        role,
        is_pending: true,
    }
}

fn set_role(members: &mut [Member], email: &str, role: Role) {
    let found = members.iter_mut().find(|member| member.email == email);
    if let Some(member) = found {
        member.role = role;
    }
}

fn access_hint_of(is_public: bool) -> &'static str {
    match is_public {
        true => "Anyone with the link can view",
        false => "Only the people above can open the note",
    }
}

#[component]
fn RoleMenu(
    #[prop(into)] role: Signal<Role>,
    #[prop(into)] label: String,
    #[prop(into)] on_change: Callback<Role>,
    #[prop(into, optional)] on_remove: Option<Callback<()>>,
) -> impl IntoView {
    let choice_view = |choice: Role| {
        view! {
            <DropdownMenuRadioItem value=choice.label() close_on_click=true>
                {choice.label()}
            </DropdownMenuRadioItem>
        }
    };
    let remove_view = move || {
        on_remove.map(|on_remove| {
            view! {
                <DropdownMenuSeparator />
                <DropdownMenuItem
                    variant=DropdownMenuItemVariant::Destructive
                    on_click=move |_: ev::MouseEvent| on_remove.run(())
                >
                    "Remove access"
                </DropdownMenuItem>
            }
        })
    };
    let role_label = Signal::derive(move || role.get().label().to_string());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=ROLE_BUTTON attr:aria-label=label>
                {move || role.get().label()}
                <ChevronDownIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                <DropdownMenuRadioGroup
                    value=role_label
                    on_value_change=move |label: String| on_change.run(Role::of(&label))
                >
                    {Role::ALL.into_iter().map(choice_view).collect_view()}
                </DropdownMenuRadioGroup>
                {remove_view()}
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

fn identity_view(member: &Member) -> AnyView {
    if member.is_pending {
        return view! {
            <Badge variant=BadgeVariant::Secondary class="w-fit">
                "Invited"
            </Badge>
        }
        .into_any();
    }
    let email = member.email.clone();
    view! { <span class="text-muted-foreground truncate text-xs">{email}</span> }.into_any()
}

#[component]
fn MemberRow(
    member: Member,
    members: RwSignal<Vec<Member>>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let email = StoredValue::new(member.email.clone());
    let fallback = member.role;
    let role = Signal::derive(move || {
        members.with(|members| {
            let wanted = email.get_value();
            let found = members.iter().find(|member| member.email == wanted);
            found.map_or(fallback, |member| member.role)
        })
    });
    let change = move |role: Role| {
        members.update(|members| set_role(members, &email.get_value(), role));
    };
    let identity = identity_view(&member);
    view! {
        <li class=cn(&[ENTER, "flex items-center gap-2.5 py-1"])>
            <Avatar seed=member.name.clone() class="size-8" />
            <div class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">{member.name.clone()}</span>
                {identity}
            </div>
            <RoleMenu
                role=role
                label=format!("Role of {}", member.name)
                on_change=change
                on_remove=Callback::new(move |_: ()| on_remove.run(email.get_value()))
            />
        </li>
    }
}

fn access_icon_of(is_public: bool) -> AnyView {
    if is_public {
        return view! { <GlobeIcon /> }.into_any();
    }
    view! { <LockIcon /> }.into_any()
}

#[component]
pub fn Notes10() -> impl IntoView {
    let members = RwSignal::new(first_members());
    let email = RwSignal::new(String::new());
    let invite_role = RwSignal::new(Role::View);
    let problem = RwSignal::new(None::<&'static str>);
    let is_public = RwSignal::new(false);
    let cannot_invite = Signal::derive(move || email.with(|email| email.trim().is_empty()));
    let invite = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let typed = email.get_untracked().trim().to_lowercase();
        let found = members.with_untracked(|members| invite_problem_of(&typed, members));
        problem.set(found);
        if found.is_some() {
            return;
        }
        let member = invited(&typed, invite_role.get_untracked());
        members.update(|members| members.push(member));
        email.set(String::new());
        toast::success("Invitation ready to send", ToastOptions::new());
    };
    let remove = Callback::new(move |email: String| {
        let found = members.with_untracked(|members| {
            let found = members.iter().find(|member| member.email == email);
            found.cloned()
        });
        let Some(member) = found else {
            return;
        };
        members.update(|members| members.retain(|kept| kept.email != email));
        let message = format!("{} no longer has access", member.name);
        let restore = move |_: &ev::MouseEvent| {
            members.update(|members| members.push(member.clone()));
        };
        let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
        toast::message(message, options);
    });
    let change_email = move |text: String| {
        email.set(text);
        problem.set(None);
    };
    view! {
        <section
            aria-label="Share the note"
            class=cn(&[CARD, "flex w-full min-w-0 max-w-md flex-col gap-4 p-4"])
        >
            <div class="flex flex-col gap-0.5">
                <h3 class="text-sm font-medium">"Share \"Garden plan\""</h3>
                <p class="text-muted-foreground text-xs">"People get the role you pick here."</p>
            </div>
            <form on:submit=invite class="flex flex-col gap-1.5">
                <div class="flex gap-2">
                    <div class="relative min-w-0 flex-1">
                        <Input
                            class="pr-28"
                            attr:r#type="text"
                            attr:inputmode="email"
                            attr:placeholder="Email address"
                            attr:aria-label="Email address"
                            attr:aria-invalid=move || problem.get().is_some().to_string()
                            aria_describedby="share-problem"
                            value=email
                            on_value_change=change_email
                        />
                        <div class="absolute top-1/2 right-1 -translate-y-1/2">
                            <RoleMenu
                                role=invite_role
                                label="Role of the new person"
                                on_change=move |role: Role| invite_role.set(role)
                            />
                        </div>
                    </div>
                    <Button r#type="submit" disabled=cannot_invite>
                        "Invite"
                    </Button>
                </div>
                <p
                    id="share-problem"
                    role="alert"
                    class="text-destructive-ink text-xs empty:hidden"
                >
                    {move || problem.get()}
                </p>
            </form>
            <ul class="flex flex-col gap-1">
                <li class="flex items-center gap-2.5 py-1">
                    <Avatar seed="Mira Solberg" class="size-8" />
                    <div class="flex min-w-0 flex-1 flex-col">
                        <span class="truncate text-[13px] font-medium">"Mira Solberg (you)"</span>
                        <span class="text-muted-foreground truncate text-xs">
                            "mira@garden.example"
                        </span>
                    </div>
                    <span class="text-muted-foreground px-2 text-xs">"Owner"</span>
                </li>
                <For each=move || members.get() key=|member| member.email.clone() let:member>
                    <MemberRow member=member members=members on_remove=remove />
                </For>
            </ul>
            <div class="bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3">
                <label class="flex cursor-pointer items-center gap-2.5">
                    <span class=GLYPH>{move || access_icon_of(is_public.get())}</span>
                    <span class="flex min-w-0 flex-1 flex-col">
                        <span class="text-[13px] font-medium">"Share by link"</span>
                        <span class="text-muted-foreground text-xs text-pretty">
                            {move || access_hint_of(is_public.get())}
                        </span>
                    </span>
                    <Switch
                        checked=is_public
                        on_checked_change=move |next: bool| is_public.set(next)
                    />
                </label>
                <Show when=move || is_public.get()>
                    <div class=cn(
                        &[
                            ENTER,
                            "bg-card hairline-ring ring-border flex h-8 items-center gap-2 rounded-md pr-1 pl-2.5",
                        ],
                    )>
                        <LinkIcon class="text-muted-foreground size-3.5 shrink-0" />
                        <span class="min-w-0 flex-1 truncate text-xs">{SHARE_LINK}</span>
                        <CopyButton text=SHARE_LINK label="Copy the link" />
                    </div>
                </Show>
            </div>
            <p class="text-muted-foreground text-xs">"Fictional people and link."</p>
        </section>
    }
}
