use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{CalendarIcon, EyeIcon, MailIcon, TriangleAlertIcon, UserShieldIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{html, toast};

use crate::components::auth_kit::parts::account_kit::enter_look;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::words::count_of;
use crate::components::ui::auth_card::{AuthCard, StepSwap};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

const JOIN_MS: u64 = 1100;

const INVITED_EMAIL: &str = "ines@quillmoor.example";

const OTHER_EMAIL: &str = "ines.valcourt@postbox.example";

const TEAM: [&str; 4] = [
    "Oskar Vell",
    "Priya Sandhill",
    "Tomas Reyle",
    "Amara Dunfield",
];

fn face_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().card)
        .size_8()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
}

fn fact_look() -> Look {
    Look::new().flex().items_start().gap_3().px_3().py_2p5()
}

fn fact_icon_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .mt_px()
        .size_4()
        .flex_shrink_0()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    WrongAccount,
    Ready,
    Joining,
    Joined,
    Declined,
}

fn step_key_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Joined => "joined",
        Stage::Declined => "declined",
        _ => "invitation",
    }
}

fn morph_of(stage: Stage) -> MorphState {
    if stage == Stage::Joining {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn join_labels() -> MorphLabels {
    MorphLabels::new("Join Quillmoor", "Joining", "Joined")
}

fn own_face_of(stage: Stage) -> Look {
    if stage == Stage::Joined {
        return Look::new().scale(1.0).opacity(1.0);
    }
    Look::new().mr_neg_6().scale(0.9).opacity(0.0)
}

fn team_size_of(stage: Stage) -> usize {
    if stage == Stage::Joined {
        return TEAM.len() + 1;
    }
    TEAM.len()
}

struct TeamFaces {
    key: Key,
    stage: Stage,
}

component!(TeamFaces);

impl TeamFaces {
    #[track_caller]
    pub fn new(stage: Stage) -> Self {
        Self {
            key: Key::here(),
            stage,
        }
    }
}

impl RenderOnce for TeamFaces {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { stage, .. } = self;

        let own_look = cn([face_look(), own_face_of(stage)]);
        let size = count_of(team_size_of(stage), "person", Some("people"));
        div()
            .look(Look::new().flex().flex_col().items_center().gap_3())
            .child(
                CompanyMark::new()
                    .look(Look::new().size(rems(3.5)).rounded(theme().radius_xl))
                    .seed("Quillmoor"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .children_look(|look| look.not_first(|look| look.ml_neg_2())),
                            )
                            .data("aria-hidden", true)
                            .children(
                                TEAM.into_iter().map(|name| {
                                    Avatar::new().key(name).look(face_look()).seed(name)
                                }),
                            )
                            .child(Avatar::new().look(own_look).seed("Ines Valcourt")),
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
                            .child(size),
                    ),
            )
    }
}

struct Facts {
    key: Key,
}

component!(Facts);

impl Facts {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Facts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .rounded(theme().radius_lg)
                    .py_1()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(fact_look())
                    .child(UserShieldIcon::new().look(fact_icon_look()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_20()
                                    .flex_shrink_0(),
                            )
                            .child("Your role"),
                    )
                    .child(div().child("Member")),
            )
            .child(
                div()
                    .look(fact_look())
                    .child(EyeIcon::new().look(fact_icon_look()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_20()
                                    .flex_shrink_0(),
                            )
                            .child("You will see"),
                    )
                    .child(
                        div()
                            .look(Look::new())
                            .child("Projects, comments and the names of the team"),
                    ),
            )
            .child(
                div()
                    .look(fact_look())
                    .child(CalendarIcon::new().look(fact_icon_look()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_20()
                                    .flex_shrink_0(),
                            )
                            .child("Open until"),
                    )
                    .child(div().child("Friday 16 January")),
            )
    }
}

pub struct AuthKit27 {
    key: Key,
}

component!(AuthKit27);
ndekoui_gpui::default_new!(AuthKit27);

#[allow(dead_code)]
impl AuthKit27 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit27 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stage = use_signal(window, cx, || Stage::WrongAccount);
        let timeouts = use_timeouts(window, cx);
        let current = stage();
        let is_wrong = current == Stage::WrongAccount;
        let is_joining = current == Stage::Joining;
        let join = {
            let stage = stage.clone();
            move |_: ClickEvent| {
                stage.set(Stage::Joining);
                timeouts.schedule(
                    {
                        let stage = stage.clone();
                        move || stage.set(Stage::Joined)
                    },
                    JOIN_MS,
                );
            }
        };
        let step = Drawing::new({
            let current = current.clone();
            move || {
                match current {
                Stage::Joined => {
                    Roots::new()
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1p5().text_center())
                                .role(Role::Status)
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_lg()
                                                .line_height(rems(1.75))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .balance(),
                                        )
                                        .child("You are in"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child(
                                            "Oskar has been told. Quillmoor is now in your organisation switcher.",
                                        ),
                                ),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().w_full())
                                .size(ButtonSize::Lg)
                                .on_click(move |_| {
                                    toast::message(
                                        "Quillmoor would open here",
                                        ToastOptions::new(),
                                    );
                                })
                                .child("Open Quillmoor"),
                        )
                        .into_any_element()
                }
                Stage::Declined => {
                    Roots::new()
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1p5().text_center())
                                .role(Role::Status)
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_lg()
                                                .line_height(rems(1.75))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .balance(),
                                        )
                                        .child("Invitation declined"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child(
                                            "Nobody is notified. The link still works until Friday 16 January.",
                                        ),
                                ),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().w_full())
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Lg)
                                .on_click({
                                    let stage = stage.clone();
                                    move |_| stage.set(Stage::Ready)
                                })
                                .child("Look at the invitation again"),
                        )
                        .into_any_element()
                }
                _ => {
                    Roots::new()
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1p5().text_center())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_lg()
                                                .line_height(rems(1.75))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .balance(),
                                        )
                                        .child("Join Quillmoor"),
                                )
                                .child(
                                    html::inline()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child("Oskar Vell invited ")
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().foreground)
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(INVITED_EMAIL),
                                        ),
                                ),
                        )
                        .child(Facts::new())
                        .map(|parent| {
                            if is_wrong {
                                return parent
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().warning.opacity(0.1))
                                                    .flex()
                                                    .flex_col()
                                                    .gap_3()
                                                    .rounded(theme().radius_lg)
                                                    .p_3()
                                                    .text_size(px(13.0)),
                                            )
                                            .role(Role::Alert)
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().warning_foreground)
                                                            .flex()
                                                            .items_start()
                                                            .gap_2(),
                                                    )
                                                    .child(
                                                        TriangleAlertIcon::new()
                                                            .look(Look::new().mt_px().size_4().flex_shrink_0()),
                                                    )
                                                    .child(
                                                        html::inline()
                                                            .child("You are signed in as ")
                                                            .child(
                                                                div()
                                                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                                    .child(OTHER_EMAIL),
                                                            )
                                                            .child(". This invitation is for your other address."),
                                                    ),
                                            )
                                            .child(
                                                Button::new()
                                                    .on_click({
                                                        let stage = stage.clone();
                                                        move |_| stage.set(Stage::Ready)
                                                    })
                                                    .child(MailIcon::new())
                                                    .child("Switch to the invited account"),
                                            ),
                                    );
                            }
                            parent
                                .child(
                                    div()
                                        .look(
                                            cn([Look::new().flex().flex_col().gap_2(), enter_look()]),
                                        )
                                        .child(
                                            MorphButton::new()
                                                .look(Look::new().w_full())
                                                .state(morph_of(current))
                                                .labels(join_labels())
                                                .size(ButtonSize::Lg)
                                                .on_click(join.clone()),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Lg)
                                                .disabled(is_joining)
                                                .on_click({
                                                    let stage = stage.clone();
                                                    move |_| stage.set(Stage::Declined)
                                                })
                                                .child("Decline"),
                                        ),
                                )
                        })
                        .into_any_element()
                }
            }
            }
        });
        AuthCard::new()
            .footer(
                "You can leave an organisation whenever you want, from its settings."
                    .into_any_element(),
            )
            .child(TeamFaces::new(current))
            .child(
                StepSwap::new()
                    .step_key(step_key_of(current))
                    .content(move || step.clone()),
            )
    }
}
