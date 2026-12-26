use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronRightIcon, UserRoundPlusIcon, XIcon};

use crate::components::auth_kit::parts::account_chip::AccountChip;
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::email::email_problem_of;
use crate::components::auth_kit::parts::email_field::EmailField;
use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::auth_card::{AuthCard, AuthHead, StepSwap, SubmitButton};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const PICK: &str = "hover:bg-foreground/5 flex w-full min-w-0 flex-1 items-center gap-3 rounded-lg px-2 py-2 text-start transition-colors duration-150 disabled:pointer-events-none";

const ROW_ENTER: &str = "flex items-center gap-1 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1 starting:opacity-0 motion-reduce:starting:translate-y-0";

#[derive(Clone, Debug, PartialEq, Eq)]
struct Account {
    name: String,
    email: String,
    has_session: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    List,
    Password,
    Add,
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::List => "list",
        Step::Password => "password",
        Step::Add => "add",
        Step::Done => "done",
    }
}

fn first_accounts() -> Vec<Account> {
    vec![
        Account {
            name: "Nadia Osei".to_string(),
            email: "nadia@fernhollow.example".to_string(),
            has_session: true,
        },
        Account {
            name: "Nadia Osei, studio".to_string(),
            email: "nadia@tarnandash.example".to_string(),
            has_session: true,
        },
        Account {
            name: "Nadia at home".to_string(),
            email: "nadia.osei@postbox.example".to_string(),
            has_session: false,
        },
    ]
}

fn session_line_of(has_session: bool) -> &'static str {
    if has_session {
        return "Signed in";
    }
    "Signed out"
}

fn manage_label_of(is_managing: bool) -> &'static str {
    if is_managing {
        return "Done removing";
    }
    "Remove an account"
}

fn add_problem_of(email: &str, accounts: &[Account]) -> Option<String> {
    let problem = email_problem_of(email);
    if problem.is_some() {
        return problem;
    }
    let typed = email.trim();
    let is_known = accounts.iter().any(|account| account.email == typed);
    if is_known {
        return Some("This account is already in the list".to_string());
    }
    None
}

fn new_account_of(email: &str) -> Account {
    let email = email.trim().to_string();
    let local = email.split('@').next().unwrap_or_default();
    Account {
        name: local.to_string(),
        email,
        has_session: false,
    }
}

fn password_problem_of(password: &str) -> Option<String> {
    if password.is_empty() {
        return Some("Enter your password".to_string());
    }
    None
}

fn open_session(accounts: &mut [Account], email: &str) {
    for account in accounts {
        if account.email == email {
            account.has_session = true;
        }
    }
}

#[component]
fn AccountRow(
    account: Account,
    is_managing: RwSignal<bool>,
    on_pick: Callback<String>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let email = StoredValue::new(account.email.clone());
    let session_line = session_line_of(account.has_session);
    let remove_label = format!("Remove {} from this device", account.email);
    let remove_label = StoredValue::new(remove_label);
    let trailing = move || {
        if is_managing.get() {
            return None;
        }
        Some(view! { <ChevronRightIcon class="text-muted-foreground size-4 shrink-0" /> })
    };
    view! {
        <li class=ROW_ENTER>
            <button
                type="button"
                disabled=move || is_managing.get()
                class=cn(&[PICK, FOCUS_RING])
                on:click=move |_| on_pick.run(email.get_value())
            >
                <Avatar seed=account.email.clone() />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-[13px] font-medium">{account.name}</span>
                    <span class="text-muted-foreground truncate text-xs">{account.email}</span>
                </span>
                <span class="text-muted-foreground shrink-0 text-xs">{session_line}</span>
                {trailing}
            </button>
            <Show when=move || is_managing.get()>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    class="text-destructive-ink rounded-md"
                    attr:aria-label=remove_label.get_value()
                    on_click=move |_: ev::MouseEvent| on_remove.run(email.get_value())
                >
                    <XIcon />
                </Button>
            </Show>
        </li>
    }
}

fn row_key_of(account: &Account) -> (String, bool) {
    (account.email.clone(), account.has_session)
}

#[component]
pub fn AuthKit08() -> impl IntoView {
    let step = RwSignal::new(Step::List);
    let accounts = RwSignal::new(first_accounts());
    let is_managing = RwSignal::new(false);
    let picked = RwSignal::new(None::<Account>);
    let draft = RwSignal::new(String::new());
    let draft_error = RwSignal::new(None::<String>);
    let password = RwSignal::new(String::new());
    let password_error = RwSignal::new(None::<String>);

    let pick = Callback::new(move |email: String| {
        let known = accounts.get_untracked();
        let Some(account) = known.into_iter().find(|account| account.email == email) else {
            return;
        };
        let has_session = account.has_session;
        picked.set(Some(account));
        password.set(String::new());
        password_error.set(None);
        let next = match has_session {
            true => Step::Done,
            false => Step::Password,
        };
        step.set(next);
    });
    let remove = Callback::new(move |email: String| {
        accounts.update(|accounts| accounts.retain(|account| account.email != email));
        let is_empty = accounts.with_untracked(Vec::is_empty);
        if is_empty {
            is_managing.set(false);
        }
    });
    let open_list = move |_: ()| step.set(Step::List);
    let open_add = move |_: ()| {
        draft.set(String::new());
        draft_error.set(None);
        is_managing.set(false);
        step.set(Step::Add);
    };
    let change_draft = move |text: String| {
        draft.set(text);
        draft_error.set(None);
    };
    let add_account = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let typed = draft.get_untracked();
        let problem = accounts.with_untracked(|accounts| add_problem_of(&typed, accounts));
        let is_ready = problem.is_none();
        draft_error.set(problem);
        if !is_ready {
            return;
        }
        let account = new_account_of(&typed);
        accounts.update(|accounts| accounts.push(account));
        step.set(Step::List);
    };
    let change_password = move |text: String| {
        password.set(text);
        password_error.set(None);
    };
    let sign_in = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let problem = password.with_untracked(|text| password_problem_of(text));
        let is_ready = problem.is_none();
        password_error.set(problem);
        if !is_ready {
            return;
        }
        let account = picked.get_untracked();
        let email = account.map(|account| account.email).unwrap_or_default();
        accounts.update(|accounts| open_session(accounts, &email));
        step.set(Step::Done);
    };

    let has_accounts = Memo::new(move |_| accounts.with(|accounts| !accounts.is_empty()));
    let chosen_name = Signal::derive(move || {
        let account = picked.get();
        account.map(|account| account.name).unwrap_or_default()
    });
    let chosen_email = Signal::derive(move || {
        let account = picked.get();
        account.map(|account| account.email).unwrap_or_default()
    });
    let list_step = move || {
        view! {
            <AuthHead title="Choose an account">"Accounts used on this device."</AuthHead>
            <Show
                when=move || has_accounts.get()
                fallback=|| {
                    view! {
                        <p class="bg-foreground/[0.03] text-muted-foreground rounded-lg px-4 py-6 text-center text-[13px]">
                            "No account is left on this device. Add one to continue."
                        </p>
                    }
                }
            >
                <ul class="-mx-2 flex flex-col gap-0.5">
                    <For each=move || accounts.get() key=row_key_of let:account>
                        <AccountRow
                            account=account
                            is_managing=is_managing
                            on_pick=pick
                            on_remove=remove
                        />
                    </For>
                </ul>
            </Show>
            <div class="flex flex-col gap-2">
                <StepAction on_action=open_add>
                    <UserRoundPlusIcon />
                    "Add an account"
                </StepAction>
                <Show when=move || has_accounts.get()>
                    <StepAction
                        is_quiet=true
                        on_action=move |_: ()| is_managing.update(|current| *current = !*current)
                    >
                        {move || manage_label_of(is_managing.get())}
                    </StepAction>
                </Show>
            </div>
        }
        .into_any()
    };
    let password_step = move || {
        view! {
            <AuthHead title="Sign back in">"This account has no open session here."</AuthHead>
            <AccountChip name=chosen_name email=chosen_email />
            <form novalidate=true on:submit=sign_in class="flex flex-col gap-4">
                <PasswordField
                    label="Password"
                    value=password
                    error=password_error
                    autocomplete="current-password"
                    auto_focus=true
                    on_value_change=change_password
                />
                <SubmitButton label="Sign in" working_label="Signing in" is_working=false />
                <StepAction is_quiet=true on_action=open_list>
                    "Choose another account"
                </StepAction>
            </form>
            <PreviewNote text="This preview accepts any password." />
        }
        .into_any()
    };
    let add_step = move || {
        view! {
            <AuthHead title="Add an account">"It joins the list on this device only."</AuthHead>
            <form novalidate=true on:submit=add_account class="flex flex-col gap-4">
                <EmailField
                    label="Email"
                    value=draft
                    error=draft_error
                    auto_focus=true
                    on_value_change=change_draft
                />
                <SubmitButton label="Add account" working_label="Adding" is_working=false />
                <StepAction is_quiet=true on_action=open_list>
                    "Back to the list"
                </StepAction>
            </form>
        }
        .into_any()
    };
    let done_step = move || {
        view! {
            <DoneStep title="Halden is open" action="Switch account" on_action=open_list>
                "You are working as "
                <span class="text-foreground [overflow-wrap:anywhere]">{move || chosen_email.get()}</span>
            </DoneStep>
        }
        .into_any()
    };
    let shown_step = move || match step.get() {
        Step::List => list_step(),
        Step::Password => password_step(),
        Step::Add => add_step(),
        Step::Done => done_step(),
    };
    let step_key = Signal::derive(move || key_of(step.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
