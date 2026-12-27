use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronRightIcon, UserRoundPlusIcon, XIcon};

use crate::components::auth_kit_08::parts::account_chip::AccountChip;
use crate::components::auth_kit_08::parts::done_step::DoneStep;
use crate::components::auth_kit_08::parts::email::email_problem_of;
use crate::components::auth_kit_08::parts::email_field::EmailField;
use crate::components::auth_kit_08::parts::password_field::PasswordField;
use crate::components::auth_kit_08::parts::preview_note::PreviewNote;
use crate::components::auth_kit_08::parts::step_action::StepAction;
use crate::components::recipes::FOCUS_RING;
use crate::components::auth_card::{AuthCard, AuthHead, StepSwap, SubmitButton};
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};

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
    is_managing: bool,
    on_pick: EventHandler<Account>,
    on_remove: EventHandler<String>,
) -> Element {
    let picked = account.clone();
    let removed_email = account.email.clone();
    let session_line = session_line_of(account.has_session);
    rsx! {
        li { class: ROW_ENTER,
            button {
                r#type: "button",
                disabled: is_managing,
                class: cn(&[PICK, FOCUS_RING]),
                onclick: move |_| on_pick.call(picked.clone()),
                Avatar { seed: account.email.clone() }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-[13px] font-medium", "{account.name}" }
                    span { class: "text-muted-foreground truncate text-xs", "{account.email}" }
                }
                span { class: "text-muted-foreground shrink-0 text-xs", "{session_line}" }
                if !is_managing {
                    ChevronRightIcon { class: "text-muted-foreground size-4 shrink-0" }
                }
            }
            if is_managing {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    class: "text-destructive-ink rounded-md",
                    aria_label: "Remove {account.email} from this device",
                    onclick: move |_| on_remove.call(removed_email.clone()),
                    XIcon {}
                }
            }
        }
    }
}

#[component]
pub fn AuthKit08() -> Element {
    let mut step = use_signal(|| Step::List);
    let mut accounts = use_signal(first_accounts);
    let mut is_managing = use_signal(|| false);
    let mut picked = use_signal(|| None::<Account>);
    let mut draft = use_signal(String::new);
    let mut draft_error = use_signal(|| None::<String>);
    let mut password = use_signal(String::new);
    let mut password_error = use_signal(|| None::<String>);

    let pick = move |account: Account| {
        let has_session = account.has_session;
        picked.set(Some(account));
        password.set(String::new());
        password_error.set(None);
        let next = match has_session {
            true => Step::Done,
            false => Step::Password,
        };
        step.set(next);
    };
    let remove = move |email: String| {
        accounts.write().retain(|account| account.email != email);
        let is_empty = accounts.peek().is_empty();
        if is_empty {
            is_managing.set(false);
        }
    };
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
    let add_account = move |event: FormEvent| {
        event.prevent_default();
        let problem = add_problem_of(&draft.peek(), &accounts.peek());
        let is_ready = problem.is_none();
        draft_error.set(problem);
        if !is_ready {
            return;
        }
        let account = new_account_of(&draft.peek());
        accounts.write().push(account);
        step.set(Step::List);
    };
    let change_password = move |text: String| {
        password.set(text);
        password_error.set(None);
    };
    let sign_in = move |event: FormEvent| {
        event.prevent_default();
        let problem = password_problem_of(&password.peek());
        let is_ready = problem.is_none();
        password_error.set(problem);
        if !is_ready {
            return;
        }
        let account = picked.peek().clone();
        let email = account.map(|account| account.email);
        open_session(&mut accounts.write(), &email.unwrap_or_default());
        step.set(Step::Done);
    };

    let current = step();
    let managing = is_managing();
    let has_accounts = !accounts.read().is_empty();
    let chosen = picked();
    let chosen_name = chosen
        .clone()
        .map(|account| account.name)
        .unwrap_or_default();
    let chosen_email = chosen.map(|account| account.email).unwrap_or_default();
    let shown_step = match current {
        Step::List => rsx! {
            AuthHead { title: "Choose an account", "Accounts used on this device." }
            if has_accounts {
                ul { class: "-mx-2 flex flex-col gap-0.5",
                    for account in accounts() {
                        AccountRow {
                            key: "{account.email}",
                            account: account.clone(),
                            is_managing: managing,
                            on_pick: pick,
                            on_remove: remove,
                        }
                    }
                }
            } else {
                p { class: "bg-foreground/[0.03] text-muted-foreground rounded-lg px-4 py-6 text-center text-[13px]",
                    "No account is left on this device. Add one to continue."
                }
            }
            div { class: "flex flex-col gap-2",
                StepAction { on_action: open_add,
                    UserRoundPlusIcon {}
                    "Add an account"
                }
                if has_accounts {
                    StepAction { is_quiet: true, on_action: move |_| is_managing.toggle(),
                        "{manage_label_of(managing)}"
                    }
                }
            }
        },
        Step::Password => rsx! {
            AuthHead { title: "Sign back in", "This account has no open session here." }
            AccountChip { name: chosen_name, email: chosen_email }
            form {
                novalidate: true,
                onsubmit: sign_in,
                class: "flex flex-col gap-4",
                PasswordField {
                    label: "Password",
                    value: password(),
                    error: password_error(),
                    autocomplete: "current-password",
                    auto_focus: true,
                    on_value_change: change_password,
                }
                SubmitButton {
                    label: "Sign in",
                    working_label: "Signing in",
                    is_working: false,
                }
                StepAction { is_quiet: true, on_action: open_list, "Choose another account" }
            }
            PreviewNote { text: "This preview accepts any password." }
        },
        Step::Add => rsx! {
            AuthHead { title: "Add an account", "It joins the list on this device only." }
            form {
                novalidate: true,
                onsubmit: add_account,
                class: "flex flex-col gap-4",
                EmailField {
                    label: "Email",
                    value: draft(),
                    error: draft_error(),
                    auto_focus: true,
                    on_value_change: change_draft,
                }
                SubmitButton {
                    label: "Add account",
                    working_label: "Adding",
                    is_working: false,
                }
                StepAction { is_quiet: true, on_action: open_list, "Back to the list" }
            }
        },
        Step::Done => rsx! {
            DoneStep {
                title: "Halden is open",
                action: "Switch account",
                on_action: open_list,
                "You are working as "
                span { class: "text-foreground [overflow-wrap:anywhere]", "{chosen_email}" }
            }
        },
    };

    rsx! {
        AuthCard {
            StepSwap { step_key: key_of(current), {shown_step} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
