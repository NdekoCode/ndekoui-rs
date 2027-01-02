use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{MailPlusIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;

use super::data::{
    INVITE_LIMIT, PLACES_PER_INVITE, invite_link_of, invites_line_of, place_of, progress_of,
};
use super::parts::{TextField, focus_problem, focus_title};
use super::rules::email_problem_of;

fn invited_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2p5()
        .py_2()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.starting(|look| look.translate_y(px(0.0))))
        .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0))
}

fn invite_problem_of(address: &str, own: &str, invited: &[String]) -> Option<String> {
    let problem = email_problem_of(address);
    if problem.is_some() {
        return problem;
    }
    let is_own = address == own;
    if is_own {
        return Some("That is your own address".to_string());
    }
    let is_known = invited.iter().any(|known| known == address);
    if is_known {
        return Some("You already invited this person".to_string());
    }
    None
}

pub struct PlaceCard {
    key: Key,
    email: String,
}

component!(PlaceCard);
ndekoui_gpui::default_new!(PlaceCard);

#[allow(dead_code)]
impl PlaceCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            email: String::new(),
        }
    }

    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = email.into();
        self
    }
}

impl RenderOnce for PlaceCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { email, .. } = self;

        let invited = use_signal(window, cx, Vec::<String>::new);
        let friend = use_signal(window, cx, String::new);
        let friend_error = use_signal(window, cx, || None::<String>);

        let invite_count = invited.read().len();
        let is_full = invite_count == INVITE_LIMIT;
        let place = place_of(invite_count);
        let progress = progress_of(place);
        let link = invite_link_of(&email);

        let invite = {
            let friend = friend.clone();
            let friend_error = friend_error.clone();
            let invited = invited.clone();
            move |_: FormEvent| {
                prevent_default();
                let address = friend.peek().trim().to_lowercase();
                let problem = invite_problem_of(&address, &email, &invited.peek());
                let has_problem = problem.is_some();
                friend_error.set(problem);
                if has_problem {
                    focus_problem();
                    return;
                }
                invited.write().insert(0, address);
                friend.set(String::new());
            }
        };

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .flex_col()
                    .gap_6()
                    .rounded(theme().radius_xl)
                    .p_5()
                    .sm(|look| look.p_6()),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().items_end().justify_between().gap_4())
                            .child(
                                div()
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Your place in line"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(rems(2.25))
                                                    .line_height(rems(2.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .tabular(),
                                            )
                                            .child(MotionNumber::new().value(f64::from(place))),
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
                                    .child("Illustrative"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.07))
                                    .h_1p5()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true)
                            .child(
                                div().look(cn([
                                    Look::new()
                                        .bg(theme().primary)
                                        .block()
                                        .h_full()
                                        .w_full()
                                        .origin(0.0, 0.5)
                                        .rounded_full()
                                        .transition(Moves::MOVE, 500, Curve::OutStrong)
                                        .motion_reduce(|look| look.no_transition()),
                                    Look::new().scale_x(progress as f32 / 100.0).scale_y(1.0),
                                ])),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(format!("Your place in line is {place}")),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(format!(
                                "Each friend you invite moves you up {PLACES_PER_INVITE} places."
                            )),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .py_1p5()
                            .pr_2()
                            .pl_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0)),
                            )
                            .child(link.clone()),
                    )
                    .child(
                        CopyButton::new()
                            .text(link.clone())
                            .label("Copy your invitation link"),
                    ),
            )
            .child(control::form(
                invite,
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        TextField::new(friend, friend_error)
                            .label("Invite a friend")
                            .kind("email")
                            .placeholder("friend@company.com")
                            .read_only(is_full),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(invites_line_of(invite_count)),
                            )
                            .child(
                                Button::new()
                                    .r#type("submit")
                                    .variant(ButtonVariant::Outline)
                                    .disabled(is_full)
                                    .child(MailPlusIcon::new())
                                    .child("Send invitation"),
                            ),
                    ),
            ))
            .when(invite_count > 0, |parent| {
                parent.child(
                    div()
                        .look(Look::new().children_look(|look| {
                            look.not_last(|look| {
                                look.border_b(theme().hairline).border_color(theme().border)
                            })
                        }))
                        .role(Role::List)
                        .aria_label("Friends you invited")
                        .children(invited().into_iter().map(|address| {
                            div()
                                .id(address.clone())
                                .look(invited_look())
                                .child(
                                    Avatar::new()
                                        .look(Look::new().size_7())
                                        .seed(address.clone()),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .min_w_0()
                                                .flex_1()
                                                .truncate()
                                                .text_size(px(13.0)),
                                        )
                                        .child(address.clone()),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label(format!(
                                            "Take back the invitation for {address}"
                                        ))
                                        .on_click({
                                            let invited = invited.clone();
                                            move |_| {
                                                invited.write().retain(|known| *known != address);
                                                focus_title();
                                            }
                                        })
                                        .child(XIcon::new()),
                                )
                        })),
                )
            })
    }
}
