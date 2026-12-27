use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronDownIcon, GlobeIcon, LinkIcon, LockIcon};
use ndekoui_dioxus::toast::{self, ToastAction, ToastOptions};

use crate::components::avatar::Avatar;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::Button;
use crate::components::copy_button::CopyButton;
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::input::Input;
use crate::components::switch::Switch;

use self::parts::library::{CARD, ENTER};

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
    role: Role,
    #[props(into)] label: String,
    on_change: EventHandler<Role>,
    on_remove: Option<EventHandler<()>>,
) -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: ROLE_BUTTON, aria_label: label,
                {role.label()}
                ChevronDownIcon {}
            }
            DropdownMenuContent {
                DropdownMenuRadioGroup {
                    value: role.label(),
                    on_value_change: move |label: String| on_change.call(Role::of(&label)),
                    for choice in Role::ALL {
                        DropdownMenuRadioItem {
                            key: "{choice.label()}",
                            value: choice.label(),
                            close_on_click: true,
                            {choice.label()}
                        }
                    }
                }
                if let Some(on_remove) = on_remove {
                    DropdownMenuSeparator {}
                    DropdownMenuItem {
                        variant: DropdownMenuItemVariant::Destructive,
                        onclick: move |_| on_remove.call(()),
                        "Remove access"
                    }
                }
            }
        }
    }
}

#[component]
pub fn Notes10() -> Element {
    let mut members = use_signal(first_members);
    let mut email = use_signal(String::new);
    let mut invite_role = use_signal(|| Role::View);
    let mut problem = use_signal(|| None::<&'static str>);
    let mut is_public = use_signal(|| false);
    let cannot_invite = email.read().trim().is_empty();
    let invite = move |event: FormEvent| {
        event.prevent_default();
        let typed = email.peek().trim().to_lowercase();
        let found = invite_problem_of(&typed, &members.peek());
        problem.set(found);
        if found.is_some() {
            return;
        }
        members.write().push(invited(&typed, *invite_role.peek()));
        email.set(String::new());
        toast::success("Invitation ready to send", ToastOptions::new());
    };
    let mut remove = move |member: Member| {
        members.write().retain(|kept| kept.email != member.email);
        let message = format!("{} no longer has access", member.name);
        let restore = move |_: &MouseEvent| {
            let mut members = members;
            members.write().push(member.clone());
        };
        let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
        toast::message(message, options);
    };
    rsx! {
        section { aria_label: "Share the note", class: cn(&[CARD, "flex w-full min-w-0 max-w-md flex-col gap-4 p-4"]),
            div { class: "flex flex-col gap-0.5",
                h3 { class: "text-sm font-medium", "Share \"Garden plan\"" }
                p { class: "text-muted-foreground text-xs", "People get the role you pick here." }
            }
            form { onsubmit: invite, class: "flex flex-col gap-1.5",
                div { class: "flex gap-2",
                    div { class: "relative min-w-0 flex-1",
                        Input {
                            class: "pr-28",
                            r#type: "text",
                            inputmode: "email",
                            placeholder: "Email address",
                            aria_label: "Email address",
                            aria_invalid: "{problem().is_some()}",
                            aria_describedby: "share-problem",
                            value: email(),
                            on_value_change: move |text: String| {
                                email.set(text);
                                problem.set(None);
                            },
                        }
                        div { class: "absolute top-1/2 right-1 -translate-y-1/2",
                            RoleMenu {
                                role: invite_role(),
                                label: "Role of the new person",
                                on_change: move |role| invite_role.set(role),
                            }
                        }
                    }
                    Button { r#type: "submit", disabled: cannot_invite, "Invite" }
                }
                p { id: "share-problem", role: "alert", class: "text-destructive-ink text-xs empty:hidden",
                    {problem().unwrap_or_default()}
                }
            }
            ul { class: "flex flex-col gap-1",
                li { class: "flex items-center gap-2.5 py-1",
                    Avatar { seed: "Mira Solberg", class: "size-8" }
                    div { class: "flex min-w-0 flex-1 flex-col",
                        span { class: "truncate text-[13px] font-medium", "Mira Solberg (you)" }
                        span { class: "text-muted-foreground truncate text-xs", "mira@garden.example" }
                    }
                    span { class: "text-muted-foreground px-2 text-xs", "Owner" }
                }
                for member in members() {
                    li { key: "{member.email}", class: cn(&[ENTER, "flex items-center gap-2.5 py-1"]),
                        Avatar { seed: member.name.clone(), class: "size-8" }
                        div { class: "flex min-w-0 flex-1 flex-col",
                            span { class: "truncate text-[13px] font-medium", "{member.name}" }
                            if member.is_pending {
                                Badge { variant: BadgeVariant::Secondary, class: "w-fit", "Invited" }
                            } else {
                                span { class: "text-muted-foreground truncate text-xs", "{member.email}" }
                            }
                        }
                        RoleMenu {
                            role: member.role,
                            label: "Role of {member.name}",
                            on_change: {
                                let email = member.email.clone();
                                move |role| set_role(&mut members.write(), &email, role)
                            },
                            on_remove: {
                                let member = member.clone();
                                move |_| remove(member.clone())
                            },
                        }
                    }
                }
            }
            div { class: "bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3",
                label { class: "flex cursor-pointer items-center gap-2.5",
                    span { class: GLYPH,
                        if is_public() {
                            GlobeIcon {}
                        } else {
                            LockIcon {}
                        }
                    }
                    span { class: "flex min-w-0 flex-1 flex-col",
                        span { class: "text-[13px] font-medium", "Share by link" }
                        span { class: "text-muted-foreground text-xs text-pretty", {access_hint_of(is_public())} }
                    }
                    Switch {
                        checked: is_public(),
                        on_checked_change: move |next| is_public.set(next),
                    }
                }
                if is_public() {
                    div { class: cn(&[ENTER, "bg-card hairline-ring ring-border flex h-8 items-center gap-2 rounded-md pr-1 pl-2.5"]),
                        LinkIcon { class: "text-muted-foreground size-3.5 shrink-0" }
                        span { class: "min-w-0 flex-1 truncate text-xs", {SHARE_LINK} }
                        CopyButton { text: SHARE_LINK, label: "Copy the link" }
                    }
                }
            }
            p { class: "text-muted-foreground text-xs", "Fictional people and link." }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
