use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::tags_input::TagsInput;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(32.0))
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const SEATS: usize = 6;

const SEND_MS: u64 = 900;

const MEMBER: &str = "ada@fernhall.example";

#[derive(Clone, Debug, PartialEq)]
struct Invite {
    email: String,
    role: String,
}

fn roles() -> Vec<Segment> {
    vec![
        Segment::new("Editor", "Editor"),
        Segment::new("Viewer", "Viewer"),
    ]
}

fn is_email(text: &str) -> bool {
    let Some((name, domain)) = text.split_once('@') else {
        return false;
    };
    let has_name = !name.is_empty();
    let has_dot = domain.contains('.');
    let is_closed = !domain.starts_with('.') && !domain.ends_with('.');
    has_name && has_dot && is_closed
}

fn problem_of(email: &str, invites: &[Invite], written: usize) -> Option<String> {
    let is_full = invites.len() + written >= SEATS;
    if is_full {
        return Some("No seat left on this plan.".to_string());
    }
    if !is_email(email) {
        return Some(format!("{email} is not an email address."));
    }
    if email == MEMBER {
        return Some(format!("{email} is already on the team."));
    }
    let is_waiting = invites.iter().any(|invite| invite.email == email);
    is_waiting.then(|| format!("{email} already has an invitation."))
}

fn seats_text_of(free: usize) -> String {
    match free {
        0 => "No seat left on this plan.".to_string(),
        _ => format!("{} left on this plan.", count_of(free, "seat", None)),
    }
}

fn send_label_of(count: usize, is_sending: bool) -> String {
    if is_sending {
        return "Sending".to_string();
    }
    match count {
        0 => "Send invitations".to_string(),
        _ => format!("Send {}", count_of(count, "invitation", None)),
    }
}

fn invites_of(emails: Vec<String>, role: &str) -> Vec<Invite> {
    let invites = emails.into_iter().map(|email| Invite {
        email,
        role: role.to_string(),
    });
    invites.collect()
}

pub struct TagsInput01 {
    key: Key,
}

component!(TagsInput01);
ndekoui_gpui::default_new!(TagsInput01);

#[allow(dead_code)]
impl TagsInput01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TagsInput01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let emails = use_signal(window, cx, || vec!["noah@fernhall.example".to_string()]);
        let role = use_signal(window, cx, || "Editor".to_string());
        let invites = use_signal(window, cx, Vec::<Invite>::new);
        let is_sending = use_signal(window, cx, || false);
        use_cleanup_effect(window, cx, {
            let emails = emails.clone();
            let invites = invites.clone();
            let is_sending = is_sending.clone();
            let role = role.clone();
            move || {
                if !is_sending() {
                    return;
                }
                let timer = start_timeout(
                    {
                        let emails = emails.clone();
                        let invites = invites.clone();
                        let is_sending = is_sending.clone();
                        let role = role.clone();
                        move || {
                            let sent = invites_of(emails.peek().clone(), &role.peek());
                            invites.write().extend(sent);
                            emails.set(Vec::new());
                            is_sending.set(false);
                        }
                    },
                    SEND_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let count = emails.read().len();
        let used = invites.read().len() + count;
        let free = SEATS.saturating_sub(used);
        let has_invites = !invites.read().is_empty();
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Invite people")
            .child(
                div()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Invite people to Fernhall"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(seats_text_of(free)),
                    ),
            )
            .child(
                TagsInput::new()
                    .label("Email addresses")
                    .placeholder("name@company.example")
                    .hint("Paste a whole list, commas and spaces are fine.")
                    .value(emails())
                    .disabled(is_sending())
                    .validate({
                        let emails = emails.clone();
                        let invites = invites.clone();
                        move |email: String| {
                            problem_of(&email, &invites.read(), emails.read().len())
                        }
                    })
                    .on_value_change(move |next: Vec<String>| emails.set(next)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        Segments::new()
                            .label("Role of the people invited")
                            .value(role())
                            .segments(roles())
                            .on_value_change(move |next: String| role.set(next)),
                    )
                    .child(
                        Button::new()
                            .disabled(count == 0 || is_sending())
                            .on_click({
                                let is_sending = is_sending.clone();
                                move |_| is_sending.set(true)
                            })
                            .child(send_label_of(count, is_sending())),
                    ),
            )
            .child(AnimatedSize::new().when(has_invites, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1())
                        .role(Role::List)
                        .children(invites.cloned().into_iter().map(|invite| {
                            div()
                                .id(invite.email.clone())
                                .look(
                                    Look::new()
                                        .flex()
                                        .h_10()
                                        .items_center()
                                        .gap_2p5()
                                        .transition(Moves::OPACITY, 200, Curve::Default)
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .child(
                                    Avatar::new()
                                        .look(Look::new().size_6().flex_shrink_0())
                                        .seed(invite.email.clone()),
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
                                        .child(invite.email.clone()),
                                )
                                .child(
                                    Badge::new()
                                        .variant(BadgeVariant::Secondary)
                                        .child(invite.role.clone()),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .aria_label(format!(
                                            "Cancel the invitation of {}",
                                            invite.email
                                        ))
                                        .on_click({
                                            let invites = invites.clone();
                                            move |_| {
                                                invites
                                                    .write()
                                                    .retain(|listed| listed.email != invite.email);
                                            }
                                        })
                                        .child("Cancel"),
                                )
                        })),
                )
            }))
    }
}
