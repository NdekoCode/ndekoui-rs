use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, TicketIcon};

use crate::components::auth_kit::parts::email::email_problem_of;
use crate::components::auth_kit::parts::email_field::EmailField;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap, SubmitButton};
use crate::components::ui::chat_motion::Swap;

const WORK_MS: u64 = 1000;

const FIRST_PLACE: usize = 212;

const PLACES_PER_INVITE: usize = 20;

const MAX_INVITES: usize = 3;

fn key_of(is_joined: bool) -> &'static str {
    if is_joined {
        return "joined";
    }
    "form"
}

fn place_of(invites: usize) -> usize {
    let gained = invites * PLACES_PER_INVITE;
    FIRST_PLACE - gained
}

fn invite_problem_of(invite: &str, email: &str, invited: &[String]) -> Option<String> {
    if invite.trim().is_empty() {
        return Some("Enter their email".to_string());
    }
    let problem = email_problem_of(invite);
    if problem.is_some() {
        return problem;
    }
    let typed = invite.trim();
    if typed == email {
        return Some("That is your own email".to_string());
    }
    let is_known = invited.iter().any(|known| known == typed);
    if is_known {
        return Some("You already invited this person".to_string());
    }
    None
}

fn left_line_of(invites: usize) -> String {
    let left = MAX_INVITES.saturating_sub(invites);
    match left {
        0 => "You used your three invitations.".to_string(),
        1 => "One invitation left.".to_string(),
        _ => format!("{left} invitations left."),
    }
}

#[component]
pub fn AuthKit19() -> impl IntoView {
    let is_joined = RwSignal::new(false);
    let is_joining = RwSignal::new(false);
    let email = RwSignal::new(String::new());
    let email_error = RwSignal::new(None::<String>);
    let invited = RwSignal::new(Vec::<String>::new());
    let invite = RwSignal::new(String::new());
    let invite_error = RwSignal::new(None::<String>);
    let finish = move || {
        is_joining.set(false);
        is_joined.set(true);
    };
    use_after(move || is_joining.get(), WORK_MS, finish);

    let change_email = move |text: String| {
        email.set(text);
        email_error.set(None);
    };
    let join = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if is_joining.get_untracked() {
            return;
        }
        let problem = email.with_untracked(|email| email_problem_of(email));
        let is_ready = problem.is_none();
        email_error.set(problem);
        is_joining.set(is_ready);
    };
    let change_invite = move |text: String| {
        invite.set(text);
        invite_error.set(None);
    };
    let send_invite = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let own_email = email.with_untracked(|email| email.trim().to_string());
        let typed = invite.get_untracked();
        let problem =
            invited.with_untracked(|invited| invite_problem_of(&typed, &own_email, invited));
        let is_ready = problem.is_none();
        invite_error.set(problem);
        if !is_ready {
            return;
        }
        let friend = typed.trim().to_string();
        invited.update(|invited| invited.push(friend));
        invite.set(String::new());
    };
    let leave = move |_: ()| {
        email.set(String::new());
        invited.set(Vec::new());
        invite.set(String::new());
        invite_error.set(None);
        is_joined.set(false);
    };

    let invite_count = Memo::new(move |_| invited.with(Vec::len));
    let place = Signal::derive(move || place_of(invite_count.get()).to_string());
    let can_invite = Memo::new(move |_| invite_count.get() < MAX_INVITES);
    let joined_step = move || {
        view! {
            <div class="flex flex-col items-center gap-1 text-center">
                <h2 class="text-muted-foreground text-[13px]">"Your place in line"</h2>
                <p role="status" class="text-5xl font-semibold tracking-tight tabular-nums">
                    <Swap swap_key=place>{move || place.get()}</Swap>
                </p>
                <p class="text-muted-foreground mt-1 text-[13px] text-pretty">
                    "Illustrative number. We write to "
                    <span class="text-foreground [overflow-wrap:anywhere]">{move || email.get()}</span>
                    " when it is your turn."
                </p>
            </div>
            <div class="border-border flex flex-col gap-4 border-t pt-5">
                <div class="flex flex-col gap-0.5">
                    <h3 class="text-[13px] font-medium">
                        {format!("Bring a colleague, move up {PLACES_PER_INVITE} places")}
                    </h3>
                    <p class="text-muted-foreground text-xs">
                        {move || left_line_of(invite_count.get())}
                    </p>
                </div>
                <Show when=move || { invite_count.get() > 0 }>
                    <ul class="flex flex-col gap-1.5 text-[13px]">
                        <For each=move || invited.get() key=String::clone let:friend>
                            <li class="flex items-center gap-2 transition-opacity duration-200 starting:opacity-0">
                                <CheckIcon class="text-success-foreground size-4 shrink-0" />
                                <span class="min-w-0 truncate">{friend}</span>
                            </li>
                        </For>
                    </ul>
                </Show>
                <Show when=move || can_invite.get()>
                    <form novalidate=true on:submit=send_invite class="flex flex-col gap-3">
                        <EmailField
                            label="Their email"
                            value=invite
                            error=invite_error
                            on_value_change=change_invite
                        />
                        <SubmitButton
                            label="Send invitation"
                            working_label="Sending"
                            is_working=false
                        />
                    </form>
                </Show>
            </div>
            <StepAction is_quiet=true on_action=leave>
                "Leave the list"
            </StepAction>
        }
        .into_any()
    };
    let form_step = move || {
        view! {
            <AuthHead
                mark=|| view! { <AuthMark><TicketIcon /></AuthMark> }
                title="Halden opens a few teams at a time"
            >
                "Leave your email and keep your place in line."
            </AuthHead>
            <form novalidate=true on:submit=join class="flex flex-col gap-4">
                <EmailField
                    label="Email"
                    value=email
                    error=email_error
                    read_only=is_joining
                    on_value_change=change_email
                />
                <SubmitButton
                    label="Join the waitlist"
                    working_label="Saving your place"
                    is_working=is_joining
                />
            </form>
        }
        .into_any()
    };
    let shown_step = move || match is_joined.get() {
        true => joined_step(),
        false => form_step(),
    };
    let step_key = Signal::derive(move || key_of(is_joined.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
