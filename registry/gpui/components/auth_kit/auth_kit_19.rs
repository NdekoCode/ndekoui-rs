use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{CheckIcon, TicketIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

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

pub struct AuthKit19 {
    key: Key,
}

component!(AuthKit19);
ndekoui_gpui::default_new!(AuthKit19);

#[allow(dead_code)]
impl AuthKit19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit19 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_joined = use_signal(window, cx, || false);
        let is_joining = use_signal(window, cx, || false);
        let email = use_signal(window, cx, String::new);
        let email_error = use_signal(window, cx, || None::<String>);
        let invited = use_signal(window, cx, Vec::<String>::new);
        let invite = use_signal(window, cx, String::new);
        let invite_error = use_signal(window, cx, || None::<String>);
        let finish = {
            let is_joined = is_joined.clone();
            let is_joining = is_joining.clone();
            move || {
                is_joining.set(false);
                is_joined.set(true);
            }
        };
        use_after(
            window,
            cx,
            {
                let is_joining = is_joining.clone();
                move || *is_joining.read()
            },
            WORK_MS,
            finish,
        );

        let change_email = {
            let email = email.clone();
            let email_error = email_error.clone();
            move |text: String| {
                email.set(text);
                email_error.set(None);
            }
        };
        let join = {
            let email = email.clone();
            let email_error = email_error.clone();
            let is_joining = is_joining.clone();
            move |_: FormEvent| {
                prevent_default();
                if *is_joining.peek() {
                    return;
                }
                let problem = email_problem_of(&email.peek());
                let is_ready = problem.is_none();
                email_error.set(problem);
                is_joining.set(is_ready);
            }
        };
        let change_invite = {
            let invite = invite.clone();
            let invite_error = invite_error.clone();
            move |text: String| {
                invite.set(text);
                invite_error.set(None);
            }
        };
        let send_invite = {
            let email = email.clone();
            let invite = invite.clone();
            let invite_error = invite_error.clone();
            let invited = invited.clone();
            move |_: FormEvent| {
                prevent_default();
                let own_email = email.peek().trim().to_string();
                let problem = invite_problem_of(&invite.peek(), &own_email, &invited.peek());
                let is_ready = problem.is_none();
                invite_error.set(problem);
                if !is_ready {
                    return;
                }
                let friend = invite.peek().trim().to_string();
                invited.write().push(friend);
                invite.set(String::new());
            }
        };
        let leave = {
            let email = email.clone();
            let invite = invite.clone();
            let invite_error = invite_error.clone();
            let invited = invited.clone();
            let is_joined = is_joined.clone();
            move |_: ()| {
                email.set(String::new());
                invited.set(Vec::new());
                invite.set(String::new());
                invite_error.set(None);
                is_joined.set(false);
            }
        };

        let invite_count = invited.read().len();
        let place = place_of(invite_count);
        let can_invite = invite_count < MAX_INVITES;
        let shown_step = Drawing::new({
            let is_joined = is_joined.clone();
            move || {
                match is_joined() {
                true => {
                    Roots::new()
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap_1()
                                        .text_center(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child("Your place in line"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(rems(3.0))
                                                .line_height(relative(1.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .tracking(-0.025)
                                                .tabular(),
                                        )
                                        .role(Role::Status)
                                        .child(
                                            Swap::new()
                                                .swap_key(place.to_string())
                                                .content({
                                                    let place = place.clone();
                                                    move || place.to_string()
                                                }),
                                        ),
                                )
                                .child(
                                    html::inline()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .mt_1()
                                                .text_size(px(13.0)),
                                        )
                                        .child("Illustrative number. We write to ")
                                        .child(
                                            div()
                                                .look(Look::new().text_color(theme().foreground))
                                                .child(email.to_string()),
                                        )
                                        .child(" when it is your turn."),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .border_color(theme().border)
                                        .flex()
                                        .flex_col()
                                        .gap_4()
                                        .border_t_1()
                                        .pt_5(),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_0p5())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(
                                                    format!(
                                                        "Bring a colleague, move up {PLACES_PER_INVITE} places"
                                                    ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(left_line_of(invite_count)),
                                        ),
                                )
                                .when(
                                    invite_count > 0,
                                    |parent| {
                                        parent
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().flex().flex_col().gap_1p5().text_size(px(13.0)),
                                                    )
                                                    .role(Role::List)
                                                    .children(
                                                        invited()
                                                            .into_iter()
                                                            .map(|friend| {
                                                                div()
                                                                    .id(friend.clone())
                                                                    .look(
                                                                        Look::new()
                                                                            .flex()
                                                                            .items_center()
                                                                            .gap_2()
                                                                            .transition(Moves::OPACITY, 200, Curve::Default)
                                                                            .starting(|look| look.opacity(0.0)),
                                                                    )
                                                                    .child(
                                                                        CheckIcon::new()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().success_foreground)
                                                                                    .size_4()
                                                                                    .flex_shrink_0(),
                                                                            ),
                                                                    )
                                                                    .child(
                                                                        div().look(Look::new().min_w_0().truncate()).child(friend),
                                                                    )
                                                            }),
                                                    ),
                                            )
                                    },
                                )
                                .when(
                                    can_invite,
                                    |parent| {
                                        parent
                                            .child(
                                                control::form(
                                                    send_invite.clone(),
                                                    div()
                                                        .look(Look::new().flex().flex_col().gap_3())
                                                        .child(
                                                            EmailField::new()
                                                                .label("Their email")
                                                                .value(invite())
                                                                .when_some(
                                                                    invite_error(),
                                                                    |parent, error| parent.error(error),
                                                                )
                                                                .on_value_change(change_invite.clone()),
                                                        )
                                                        .child(
                                                            SubmitButton::new()
                                                                .label("Send invitation")
                                                                .working_label("Sending")
                                                                .is_working(false),
                                                        ),
                                                ),
                                            )
                                    },
                                ),
                        )
                        .child(
                            StepAction::new()
                                .is_quiet(true)
                                .on_action(leave.clone())
                                .child("Leave the list"),
                        )
                        .into_any_element()
                }
                false => {
                    Roots::new()
                        .child(
                            AuthHead::new()
                                .mark(
                                    AuthMark::new().child(TicketIcon::new()).into_any_element(),
                                )
                                .title("Halden opens a few teams at a time")
                                .child("Leave your email and keep your place in line."),
                        )
                        .child(
                            control::form(
                                join.clone(),
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(
                                        EmailField::new()
                                            .label("Email")
                                            .value(email())
                                            .when_some(
                                                email_error(),
                                                |parent, error| parent.error(error),
                                            )
                                            .read_only(is_joining())
                                            .on_value_change(change_email.clone()),
                                    )
                                    .child(
                                        SubmitButton::new()
                                            .label("Join the waitlist")
                                            .working_label("Saving your place")
                                            .is_working(is_joining()),
                                    ),
                            ),
                        )
                        .into_any_element()
                }
            }
            }
        });

        AuthCard::new().child(
            StepSwap::new()
                .step_key(key_of(is_joined()))
                .content(move || shown_step.clone()),
        )
    }
}
