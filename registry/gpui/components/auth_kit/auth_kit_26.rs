use gpui::Role;
use ndekoui_gpui::icons::{ChevronRightIcon, LoaderCircleIcon, LogOutIcon, MailOpenIcon, PlusIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{html, toast};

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

fn choice_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_2()
        .text_left()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.99))
        .disabled(|look| look.pointer_events_none())
}

fn mark_look() -> Look {
    Look::new().size_9().rounded(theme().radius_lg)
}

fn section_label_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .px_2()
        .pb_1()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
}

#[derive(PartialEq, Clone)]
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

struct OrganisationChoice {
    key: Key,
    organisation: &'static Organisation,
    is_new: bool,
    is_opening: bool,
    is_blocked: bool,
    on_open: EventHandler<&'static Organisation>,
}

component!(OrganisationChoice);

impl OrganisationChoice {
    #[track_caller]
    pub fn new(organisation: &'static Organisation) -> Self {
        Self {
            key: Key::here(),
            organisation,
            is_new: false,
            is_opening: false,
            is_blocked: false,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn is_new(mut self, is_new: bool) -> Self {
        self.is_new = is_new;
        self
    }

    pub fn is_opening(mut self, is_opening: bool) -> Self {
        self.is_opening = is_opening;
        self
    }

    pub fn is_blocked(mut self, is_blocked: bool) -> Self {
        self.is_blocked = is_blocked;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(&'static Organisation) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for OrganisationChoice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            organisation,
            is_new,
            is_opening,
            is_blocked,
            on_open,
            ..
        } = self;

        html::button()
            .look(choice_look())
            .disabled(is_blocked)
            .on_click(move |_| on_open.call(organisation))
            .child(CompanyMark::new().look(mark_look()).seed(organisation.name))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_center().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(organisation.name),
                            )
                            .when(organisation.is_last, |parent| {
                                parent.child(
                                    Badge::new()
                                        .variant(BadgeVariant::Secondary)
                                        .child("Last opened"),
                                )
                            })
                            .when(is_new, |parent| {
                                parent.child(
                                    Badge::new().variant(BadgeVariant::Success).child("Joined"),
                                )
                            }),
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
                            .child(facts_of(organisation)),
                    ),
            )
            .map(|parent| {
                if is_opening {
                    return parent.child(
                        LoaderCircleIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .flex_shrink_0()
                                .animate(Animation::Spin),
                        ),
                    );
                }
                parent.child(
                    ChevronRightIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .flex_shrink_0(),
                    ),
                )
            })
    }
}

struct InvitationRow {
    key: Key,
    invitation: &'static Invitation,
    answer: Answer,
    on_accept: EventHandler<()>,
    on_decline: EventHandler<()>,
}

component!(InvitationRow);

impl InvitationRow {
    #[track_caller]
    pub fn new(invitation: &'static Invitation, answer: Answer) -> Self {
        Self {
            key: Key::here(),
            invitation,
            answer,
            on_accept: Callback::new(|_| {}),
            on_decline: Callback::new(|_| {}),
        }
    }

    pub fn on_accept(mut self, on_accept: impl Fn(()) + 'static) -> Self {
        self.on_accept = Callback::new(on_accept);
        self
    }

    pub fn on_decline(mut self, on_decline: impl Fn(()) + 'static) -> Self {
        self.on_decline = Callback::new(on_decline);
        self
    }
}

impl RenderOnce for InvitationRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            invitation,
            answer,
            on_accept,
            on_decline,
            ..
        } = self;

        let is_joining = answer == Answer::Joining;
        let name = invitation.organisation.name;
        Fold::new().open(is_open(answer)).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().primary.opacity(0.05))
                        .mb_2()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x_3()
                        .gap_y_2()
                        .rounded(theme().radius_lg)
                        .p_2(),
                )
                .child(CompanyMark::new().look(mark_look()).seed(name))
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .min_w_0()
                                .flex_1()
                                .flex_basis(rems(10.0))
                                .flex_col()
                                .gap_0p5(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(name),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(offer_of(invitation)),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().items_center().gap_1())
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .disabled(is_joining)
                                .aria_label(format!("Decline {name}"))
                                .on_click(move |_| on_decline.call(()))
                                .child("Decline"),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().rounded(theme().radius_md))
                                .size(ButtonSize::Sm)
                                .disabled(is_joining)
                                .aria_label(format!("Join {name}"))
                                .on_click(move |_| on_accept.call(()))
                                .when(is_joining, |parent| {
                                    parent.child(
                                        LoaderCircleIcon::new()
                                            .look(Look::new().size_3p5().animate(Animation::Spin)),
                                    )
                                })
                                .child("Join"),
                        ),
                ),
        )
    }
}

pub struct AuthKit26 {
    key: Key,
}

component!(AuthKit26);
ndekoui_gpui::default_new!(AuthKit26);

#[allow(dead_code)]
impl AuthKit26 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit26 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let answers = use_signal(window, cx, || [Answer::Waiting; INVITATIONS.len()]);
        let opening = use_signal(window, cx, || None::<&'static str>);
        let timeouts = use_timeouts(window, cx);
        let current = answers();
        let waiting = waiting_count_of(&current);
        let declined = declined_of(&current);
        let is_blocked = opening().is_some();

        let open = {
            let opening = opening.clone();
            let timeouts = timeouts.clone();
            move |organisation: &'static Organisation| {
                opening.set(Some(organisation.id));
                let finish = {
                    let opening = opening.clone();
                    move || {
                        opening.set(None);
                        toast::message(opened_line_of(organisation.name), ToastOptions::new());
                    }
                };
                timeouts.schedule(finish, OPEN_MS);
            }
        };
        let accept = {
            let answers = answers.clone();
            move |index: usize| {
                answers.write()[index] = Answer::Joining;
                timeouts.schedule(
                    {
                        let answers = answers.clone();
                        move || answers.write()[index] = Answer::Joined
                    },
                    JOIN_MS,
                );
            }
        };

        AuthCard::new()
            .footer(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .text_left(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_center().gap_2())
                            .child(
                                Avatar::new()
                                    .look(Look::new().size_5())
                                    .seed("Ines Valcourt"),
                            )
                            .child(
                                div()
                                    .look(Look::new().truncate())
                                    .child("ines@fernhollow.example"),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| {
                                toast::message(
                                    "The sign in screen would open here",
                                    ToastOptions::new(),
                                );
                            })
                            .child(LogOutIcon::new().look(Look::new().size_3p5()))
                            .child("Sign out"),
                    )
                    .into_any_element(),
            )
            .child(
                AuthHead::new()
                    .title("Choose an organisation")
                    .child("You can switch at any time from the sidebar."),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4())
                    .child(
                        Fold::new()
                            .open(waiting > 0)
                            .child(div().look(section_label_look()).child(count_of(
                                waiting,
                                "pending invitation",
                                None,
                            )))
                            .children(INVITATIONS.iter().enumerate().map(|(index, invitation)| {
                                InvitationRow::new(invitation, current[index])
                                    .key(invitation.organisation.id)
                                    .on_accept({
                                        let accept = accept.clone();
                                        let index = index.clone();
                                        move |_| accept(index)
                                    })
                                    .on_decline({
                                        let answers = answers.clone();
                                        move |_| answers.write()[index] = Answer::Declined
                                    })
                            })),
                    )
                    .children(declined.into_iter().map(|index| {
                        div()
                            .id(index)
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .px_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().items_center().gap_2())
                                    .child(
                                        MailOpenIcon::new()
                                            .look(Look::new().size_4().flex_shrink_0()),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new())
                                            .role(Role::Status)
                                            .child(declined_line_of(index)),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click({
                                        let answers = answers.clone();
                                        move |_| answers.write()[index] = Answer::Waiting
                                    })
                                    .child("Undo"),
                            )
                    }))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(div().look(section_label_look()).child("Your organisations"))
                            .children(ORGANISATIONS.iter().map(|organisation| {
                                OrganisationChoice::new(organisation)
                                    .key(organisation.id)
                                    .is_new(false)
                                    .is_opening(opening() == Some(organisation.id))
                                    .is_blocked(is_blocked)
                                    .on_open(open)
                            }))
                            .children(INVITATIONS.iter().enumerate().map(|(index, invitation)| {
                                Fold::new()
                                    .key(invitation.organisation.id)
                                    .open(current[index] == Answer::Joined)
                                    .child(
                                        OrganisationChoice::new(&invitation.organisation)
                                            .is_new(true)
                                            .is_opening(
                                                opening() == Some(invitation.organisation.id),
                                            )
                                            .is_blocked(is_blocked)
                                            .on_open(open),
                                    )
                            }))
                            .child(
                                html::button()
                                    .look(choice_look())
                                    .disabled(is_blocked)
                                    .on_click(move |_| {
                                        toast::message(
                                            "The creation form would open here",
                                            ToastOptions::new(),
                                        );
                                    })
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .border_color(theme().border)
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .size_9()
                                                    .flex_shrink_0()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(theme().radius_lg)
                                                    .border_1()
                                                    .border_dashed(),
                                            )
                                            .child(PlusIcon::new().look(Look::new().size_4())),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Create an organisation"),
                                    ),
                            ),
                    ),
            )
    }
}
