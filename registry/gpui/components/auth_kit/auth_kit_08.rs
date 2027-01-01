use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{ChevronRightIcon, UserRoundPlusIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::auth_kit::parts::account_chip::AccountChip;
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::email::email_problem_of;
use crate::components::auth_kit::parts::email_field::EmailField;
use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::auth_card::{AuthCard, AuthHead, StepSwap, SubmitButton};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn pick_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .min_w_0()
        .flex_1()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .disabled(|look| look.pointer_events_none())
}

fn row_enter_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_1()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.starting(|look| look.translate_y(px(0.0))))
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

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

struct AccountRow {
    key: Key,
    account: Account,
    is_managing: bool,
    on_pick: EventHandler<Account>,
    on_remove: EventHandler<String>,
}

component!(AccountRow);

impl AccountRow {
    #[track_caller]
    pub fn new(account: Account) -> Self {
        Self {
            key: Key::here(),
            account,
            is_managing: false,
            on_pick: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn is_managing(mut self, is_managing: bool) -> Self {
        self.is_managing = is_managing;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(Account) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for AccountRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            account,
            is_managing,
            on_pick,
            on_remove,
            ..
        } = self;

        let picked = account.clone();
        let removed_email = account.email.clone();
        let session_line = session_line_of(account.has_session);
        div()
            .look(row_enter_look())
            .child(
                html::button()
                    .look(cn([pick_look(), focus_ring()]))
                    .disabled(is_managing)
                    .on_click(move |_| on_pick.call(picked.clone()))
                    .child(Avatar::new().seed(account.email.clone()))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(account.name.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(account.email.clone()),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(session_line),
                    )
                    .when(!is_managing, |parent| {
                        parent.child(
                            ChevronRightIcon::new().look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .size_4()
                                    .flex_shrink_0(),
                            ),
                        )
                    }),
            )
            .when(is_managing, |parent| {
                parent.child(
                    Button::new()
                        .look(
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .rounded(theme().radius_md),
                        )
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::IconSm)
                        .aria_label(format!("Remove {} from this device", account.email))
                        .on_click(move |_| on_remove.call(removed_email.clone()))
                        .child(XIcon::new()),
                )
            })
    }
}

pub struct AuthKit08 {
    key: Key,
}

component!(AuthKit08);
ndekoui_gpui::default_new!(AuthKit08);

#[allow(dead_code)]
impl AuthKit08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::List);
        let accounts = use_signal(window, cx, first_accounts);
        let is_managing = use_signal(window, cx, || false);
        let picked = use_signal(window, cx, || None::<Account>);
        let draft = use_signal(window, cx, String::new);
        let draft_error = use_signal(window, cx, || None::<String>);
        let password = use_signal(window, cx, String::new);
        let password_error = use_signal(window, cx, || None::<String>);

        let pick = {
            let password = password.clone();
            let password_error = password_error.clone();
            let picked = picked.clone();
            let step = step.clone();
            move |account: Account| {
                let has_session = account.has_session;
                picked.set(Some(account));
                password.set(String::new());
                password_error.set(None);
                let next = match has_session {
                    true => Step::Done,
                    false => Step::Password,
                };
                step.set(next);
            }
        };
        let remove = {
            let accounts = accounts.clone();
            let is_managing = is_managing.clone();
            move |email: String| {
                accounts.write().retain(|account| account.email != email);
                let is_empty = accounts.peek().is_empty();
                if is_empty {
                    is_managing.set(false);
                }
            }
        };
        let open_list = {
            let step = step.clone();
            move |_: ()| step.set(Step::List)
        };
        let open_add = {
            let draft = draft.clone();
            let draft_error = draft_error.clone();
            let is_managing = is_managing.clone();
            let step = step.clone();
            move |_: ()| {
                draft.set(String::new());
                draft_error.set(None);
                is_managing.set(false);
                step.set(Step::Add);
            }
        };
        let change_draft = {
            let draft = draft.clone();
            let draft_error = draft_error.clone();
            move |text: String| {
                draft.set(text);
                draft_error.set(None);
            }
        };
        let add_account = {
            let accounts = accounts.clone();
            let draft = draft.clone();
            let draft_error = draft_error.clone();
            let step = step.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = add_problem_of(&draft.peek(), &accounts.peek());
                let is_ready = problem.is_none();
                draft_error.set(problem);
                if !is_ready {
                    return;
                }
                let account = new_account_of(&draft.peek());
                accounts.write().push(account);
                step.set(Step::List);
            }
        };
        let change_password = {
            let password = password.clone();
            let password_error = password_error.clone();
            move |text: String| {
                password.set(text);
                password_error.set(None);
            }
        };
        let sign_in = {
            let accounts = accounts.clone();
            let password = password.clone();
            let password_error = password_error.clone();
            let picked = picked.clone();
            let step = step.clone();
            move |_: FormEvent| {
                prevent_default();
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
            }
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
        let shown_step = Drawing::new({
            let current = current.clone();
            move || match current {
                Step::List => Roots::new()
                    .child(
                        AuthHead::new()
                            .title("Choose an account")
                            .child("Accounts used on this device."),
                    )
                    .map(|parent| {
                        if has_accounts {
                            return parent.child(
                                div()
                                    .look(Look::new().mx_neg_2().flex().flex_col().gap_0p5())
                                    .role(Role::List)
                                    .children(accounts().into_iter().map(|account| {
                                        AccountRow::new(account.clone())
                                            .key(account.email.clone())
                                            .is_managing(managing)
                                            .on_pick(pick.clone())
                                            .on_remove(remove.clone())
                                    })),
                            );
                        }
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.03))
                                        .text_color(theme().muted_foreground)
                                        .rounded(theme().radius_lg)
                                        .px_4()
                                        .py_6()
                                        .text_center()
                                        .text_size(px(13.0)),
                                )
                                .child("No account is left on this device. Add one to continue."),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                StepAction::new()
                                    .on_action(open_add.clone())
                                    .child(UserRoundPlusIcon::new())
                                    .child("Add an account"),
                            )
                            .when(has_accounts, |parent| {
                                parent.child(
                                    StepAction::new()
                                        .is_quiet(true)
                                        .on_action({
                                            let is_managing = is_managing.clone();
                                            move |_| is_managing.toggle()
                                        })
                                        .child(manage_label_of(managing)),
                                )
                            }),
                    )
                    .into_any_element(),
                Step::Password => Roots::new()
                    .child(
                        AuthHead::new()
                            .title("Sign back in")
                            .child("This account has no open session here."),
                    )
                    .child(
                        AccountChip::new()
                            .name(chosen_name.clone())
                            .email(chosen_email.clone()),
                    )
                    .child(control::form(
                        sign_in.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                PasswordField::new()
                                    .label("Password")
                                    .value(password())
                                    .when_some(password_error(), |parent, error| {
                                        parent.error(error)
                                    })
                                    .autocomplete("current-password")
                                    .auto_focus(true)
                                    .on_value_change(change_password.clone()),
                            )
                            .child(
                                SubmitButton::new()
                                    .label("Sign in")
                                    .working_label("Signing in")
                                    .is_working(false),
                            )
                            .child(
                                StepAction::new()
                                    .is_quiet(true)
                                    .on_action(open_list.clone())
                                    .child("Choose another account"),
                            ),
                    ))
                    .child(PreviewNote::new().text("This preview accepts any password."))
                    .into_any_element(),
                Step::Add => Roots::new()
                    .child(
                        AuthHead::new()
                            .title("Add an account")
                            .child("It joins the list on this device only."),
                    )
                    .child(control::form(
                        add_account.clone(),
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                EmailField::new()
                                    .label("Email")
                                    .value(draft())
                                    .when_some(draft_error(), |parent, error| parent.error(error))
                                    .auto_focus(true)
                                    .on_value_change(change_draft.clone()),
                            )
                            .child(
                                SubmitButton::new()
                                    .label("Add account")
                                    .working_label("Adding")
                                    .is_working(false),
                            )
                            .child(
                                StepAction::new()
                                    .is_quiet(true)
                                    .on_action(open_list.clone())
                                    .child("Back to the list"),
                            ),
                    ))
                    .into_any_element(),
                Step::Done => DoneStep::new()
                    .title("Halden is open")
                    .action("Switch account")
                    .on_action(open_list.clone())
                    .child("You are working as ")
                    .child(
                        div()
                            .look(Look::new().text_color(theme().foreground))
                            .child(chosen_email.clone()),
                    )
                    .into_any_element(),
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(current))
                .content(move || shown_step.clone()),
        )
    }
}
