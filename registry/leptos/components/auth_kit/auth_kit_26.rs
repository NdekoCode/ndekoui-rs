use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ChevronRightIcon, LoaderCircleIcon, LogOutIcon, MailOpenIcon, PlusIcon,
};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::account_kit::OrgRole;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::words::count_of;
use crate::components::ui::auth_card::{AuthCard, AuthHead};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::company_mark::CompanyMark;

const OPEN_MS: u64 = 1000;

const JOIN_MS: u64 = 900;

const CHOICE: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-lg p-2 text-start transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] active:scale-[0.99] disabled:pointer-events-none";

const MARK: &str = "size-9 rounded-lg";

const SECTION_LABEL: &str = "text-muted-foreground px-2 pb-1 text-xs font-medium";

#[derive(PartialEq)]
struct Organisation {
    id: &'static str,
    name: &'static str,
    role: OrgRole,
    members: usize,
    is_last: bool,
}

#[derive(PartialEq)]
struct Invitation {
    organisation: Organisation,
    inviter: &'static str,
}

const ORGANISATIONS: [Organisation; 2] = [
    Organisation {
        id: "fernhollow",
        name: "Fernhollow",
        role: OrgRole::Admin,
        members: 14,
        is_last: true,
    },
    Organisation {
        id: "tarn",
        name: "Tarn & Ash Bookbinding Cooperative",
        role: OrgRole::Member,
        members: 6,
        is_last: false,
    },
];

const INVITATIONS: [Invitation; 2] = [
    Invitation {
        organisation: Organisation {
            id: "quillmoor",
            name: "Quillmoor",
            role: OrgRole::Member,
            members: 23,
            is_last: false,
        },
        inviter: "Oskar Vell",
    },
    Invitation {
        organisation: Organisation {
            id: "lanternfield",
            name: "Lanternfield",
            role: OrgRole::Viewer,
            members: 1,
            is_last: false,
        },
        inviter: "Juno Hask",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    Waiting,
    Joining,
    Joined,
    Declined,
}

fn facts_of(organisation: &Organisation) -> String {
    let members = count_of(organisation.members, "member", None);
    format!("{} · {members}", organisation.role.label())
}

fn offer_of(invitation: &Invitation) -> String {
    let role = invitation.organisation.role.label();
    format!("{} invites you as {role}", invitation.inviter)
}

fn waiting_count_of(answers: &[Answer]) -> usize {
    let open = answers.iter().filter(|answer| is_open(**answer));
    open.count()
}

fn is_open(answer: Answer) -> bool {
    matches!(answer, Answer::Waiting | Answer::Joining)
}

fn declined_of(answers: &[Answer]) -> Vec<usize> {
    let mut indexes: Vec<usize> = (0..answers.len()).collect();
    indexes.retain(|index| answers[*index] == Answer::Declined);
    indexes
}

fn declined_line_of(index: usize) -> String {
    let invitation = &INVITATIONS[index];
    format!("Invitation from {} declined", invitation.organisation.name)
}

fn opened_line_of(name: &str) -> String {
    format!("{name} would open here")
}

#[component]
fn OrganisationChoice(
    organisation: &'static Organisation,
    is_new: bool,
    opening: RwSignal<Option<&'static str>>,
    on_open: Callback<&'static Organisation>,
) -> impl IntoView {
    let is_opening = move || opening.get() == Some(organisation.id);
    let is_blocked = move || opening.get().is_some();
    view! {
        <button
            type="button"
            disabled=is_blocked
            on:click=move |_| on_open.run(organisation)
            class=CHOICE
        >
            <CompanyMark seed=organisation.name class=MARK />
            <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                <span class="flex min-w-0 items-center gap-1.5">
                    <span class="truncate text-[13px] font-medium">{organisation.name}</span>
                    {organisation
                        .is_last
                        .then(|| {
                            view! { <Badge variant=BadgeVariant::Secondary>"Last opened"</Badge> }
                        })}
                    {is_new
                        .then(|| view! { <Badge variant=BadgeVariant::Success>"Joined"</Badge> })}
                </span>
                <span class="text-muted-foreground truncate text-xs">
                    {facts_of(organisation)}
                </span>
            </span>
            <Show
                when=is_opening
                fallback=|| {
                    view! {
                        <ChevronRightIcon class="text-muted-foreground size-4 shrink-0" />
                    }
                }
            >
                <LoaderCircleIcon class="text-muted-foreground size-4 shrink-0 animate-spin" />
            </Show>
        </button>
    }
}

#[component]
fn InvitationRow(
    invitation: &'static Invitation,
    #[prop(into)] answer: Signal<Answer>,
    #[prop(into)] on_accept: Callback<()>,
    #[prop(into)] on_decline: Callback<()>,
) -> impl IntoView {
    let is_shown = Signal::derive(move || is_open(answer.get()));
    let is_joining = Signal::derive(move || answer.get() == Answer::Joining);
    let name = invitation.organisation.name;
    view! {
        <Fold open=is_shown>
            <div class="bg-primary/[0.05] mb-2 flex flex-wrap items-center gap-x-3 gap-y-2 rounded-lg p-2">
                <CompanyMark seed=name class=MARK />
                <div class="flex min-w-0 flex-1 basis-40 flex-col gap-0.5">
                    <span class="truncate text-[13px] font-medium">{name}</span>
                    <span class="text-muted-foreground text-xs text-pretty">
                        {offer_of(invitation)}
                    </span>
                </div>
                <div class="flex items-center gap-1">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=is_joining
                        attr:aria-label=format!("Decline {name}")
                        on_click=move |_| on_decline.run(())
                    >
                        "Decline"
                    </Button>
                    <Button
                        size=ButtonSize::Sm
                        class="rounded-md"
                        disabled=is_joining
                        attr:aria-label=format!("Join {name}")
                        on_click=move |_| on_accept.run(())
                    >
                        <Show when=move || is_joining.get()>
                            <LoaderCircleIcon class="size-3.5 animate-spin" />
                        </Show>
                        "Join"
                    </Button>
                </div>
            </div>
        </Fold>
    }
}

#[component]
pub fn AuthKit26() -> impl IntoView {
    let answers = RwSignal::new([Answer::Waiting; INVITATIONS.len()]);
    let opening = RwSignal::new(None::<&'static str>);
    let timeouts = use_timeouts();
    let waiting = Memo::new(move |_| answers.with(|answers| waiting_count_of(answers)));
    let has_waiting = Signal::derive(move || waiting.get() > 0);
    let declined = Memo::new(move |_| answers.with(|answers| declined_of(answers)));
    let set_answer = move |index: usize, answer: Answer| {
        answers.update(|answers| answers[index] = answer);
    };

    let open = Callback::new(move |organisation: &'static Organisation| {
        opening.set(Some(organisation.id));
        let finish = move || {
            opening.set(None);
            toast::message(opened_line_of(organisation.name), ToastOptions::new());
        };
        timeouts.schedule(finish, OPEN_MS);
    });
    let accept = move |index: usize| {
        set_answer(index, Answer::Joining);
        timeouts.schedule(move || set_answer(index, Answer::Joined), JOIN_MS);
    };
    let sign_out = move |_: ev::MouseEvent| {
        toast::message("The sign in screen would open here", ToastOptions::new());
    };
    let create = move |_: ev::MouseEvent| {
        toast::message("The creation form would open here", ToastOptions::new());
    };
    let invitations = INVITATIONS
        .iter()
        .enumerate()
        .map(move |(index, invitation)| {
            let answer = Signal::derive(move || answers.with(|answers| answers[index]));
            view! {
                <InvitationRow
                    invitation=invitation
                    answer=answer
                    on_accept=move |()| accept(index)
                    on_decline=move |()| set_answer(index, Answer::Declined)
                />
            }
        });
    let organisations = ORGANISATIONS.iter().map(move |organisation| {
        view! {
            <OrganisationChoice
                organisation=organisation
                is_new=false
                opening=opening
                on_open=open
            />
        }
    });
    let joined = INVITATIONS
        .iter()
        .enumerate()
        .map(move |(index, invitation)| {
            let is_joined =
                Signal::derive(move || answers.with(|answers| answers[index] == Answer::Joined));
            view! {
                <Fold open=is_joined>
                    <OrganisationChoice
                        organisation=&invitation.organisation
                        is_new=true
                        opening=opening
                        on_open=open
                    />
                </Fold>
            }
        });
    let declined_note = move |index: usize| {
        let undo = move |_: ev::MouseEvent| set_answer(index, Answer::Waiting);
        view! {
            <div class="text-muted-foreground flex items-center justify-between gap-2 px-2 text-xs">
                <span class="flex min-w-0 items-center gap-2">
                    <MailOpenIcon class="size-4 shrink-0" />
                    <span role="status">{declined_line_of(index)}</span>
                </span>
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=undo>
                    "Undo"
                </Button>
            </div>
        }
    };
    let declined_notes = move || {
        let notes = declined.get().into_iter().map(declined_note);
        notes.collect_view()
    };

    view! {
        <AuthCard footer=move || {
            view! {
                <span class="flex items-center justify-between gap-3 text-start">
                    <span class="flex min-w-0 items-center gap-2">
                        <Avatar seed="Ines Valcourt" class="size-5" />
                        <span class="truncate">"ines@fernhollow.example"</span>
                    </span>
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=sign_out>
                        <LogOutIcon class="size-3.5" />
                        "Sign out"
                    </Button>
                </span>
            }
        }>
            <AuthHead title="Choose an organisation">
                "You can switch at any time from the sidebar."
            </AuthHead>
            <div class="flex flex-col gap-4">
                <Fold open=has_waiting>
                    <p aria-live="polite" class=SECTION_LABEL>
                        {move || count_of(waiting.get(), "pending invitation", None)}
                    </p>
                    {invitations.collect_view()}
                </Fold>
                {declined_notes}
                <div class="flex flex-col">
                    <p class=SECTION_LABEL>"Your organisations"</p>
                    {organisations.collect_view()}
                    {joined.collect_view()}
                    <button
                        type="button"
                        disabled=move || opening.get().is_some()
                        on:click=create
                        class=CHOICE
                    >
                        <span class="border-border text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg border border-dashed">
                            <PlusIcon class="size-4" />
                        </span>
                        <span class="text-[13px] font-medium">"Create an organisation"</span>
                    </button>
                </div>
            </div>
        </AuthCard>
    }
}
