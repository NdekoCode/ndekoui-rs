use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::icons::{CheckIcon, ClockIcon, SendIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::auth_kit::parts::account_kit::enter_look;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::{AuthCard, ErrorPresence, StepSwap};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::textarea::Textarea;

const SEND_MS: u64 = 1000;

const MIN_REASON: usize = 10;

const VIEWER: &str = "viewer";

const EDITOR: &str = "editor";

fn mark_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .svg_look(|look| look.size_3p5())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Writing,
    Sending,
    Sent,
    Approved,
    Declined,
}

fn access_segments() -> Vec<Segment> {
    vec![
        Segment::new(VIEWER, "View and comment"),
        Segment::new(EDITOR, "Edit"),
    ]
}

fn access_text_of(access: &str) -> &'static str {
    if access == EDITOR {
        return "edit";
    }
    "view and comment"
}

fn reason_problem_of(reason: &str) -> Option<String> {
    let length = reason.trim().chars().count();
    if length == 0 {
        return Some("Say why you need it, Oskar decides on that".to_string());
    }
    if length < MIN_REASON {
        return Some("A few more words help Oskar decide".to_string());
    }
    None
}

fn step_key_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Writing | Phase::Sending => "form",
        Phase::Sent => "sent",
        Phase::Approved => "approved",
        Phase::Declined => "declined",
    }
}

fn morph_of(phase: Phase) -> MorphState {
    if phase == Phase::Sending {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn send_labels() -> MorphLabels {
    MorphLabels::new("Ask for access", "Sending", "Sent")
}

fn title_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Writing | Phase::Sending => "Tarn & Ash is private",
        Phase::Sent => "Oskar has your request",
        Phase::Approved => "You can come in",
        Phase::Declined => "Not this time",
    }
}

fn line_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Writing | Phase::Sending => {
            "You are signed in as ines@fernhollow.example. Ask an owner to let you in."
        }
        Phase::Sent => "You get an email as soon as there is an answer.",
        Phase::Approved => "Oskar approved your request. The workspace is in your switcher.",
        Phase::Declined => "Oskar answered: this one closes on Friday, ask me for the next.",
    }
}

fn answer_title_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Approved => "Approved by Oskar Vell",
        Phase::Declined => "Declined by Oskar Vell",
        _ => "Waiting for Oskar Vell",
    }
}

fn answer_tone_of(phase: Phase) -> Look {
    match phase {
        Phase::Approved => Look::new()
            .bg(theme().success.opacity(0.15))
            .text_color(theme().success_foreground),
        Phase::Declined => Look::new()
            .bg(theme().destructive.opacity(0.1))
            .text_color(theme().destructive_ink),
        _ => Look::new()
            .bg(theme().foreground.opacity(0.06))
            .text_color(theme().muted_foreground),
    }
}

fn answer_glyph(phase: Phase) -> AnyElement {
    match phase {
        Phase::Approved => CheckIcon::new().into_any_element(),
        Phase::Declined => XIcon::new().into_any_element(),
        _ => ClockIcon::new().into_any_element(),
    }
}

struct Progression {
    key: Key,
    phase: Phase,
    access: String,
    reason: String,
}

component!(Progression);

impl Progression {
    #[track_caller]
    pub fn new(phase: Phase) -> Self {
        Self {
            key: Key::here(),
            phase,
            access: String::new(),
            reason: String::new(),
        }
    }

    pub fn access(mut self, access: impl Into<String>) -> Self {
        self.access = access.into();
        self
    }

    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = reason.into();
        self
    }
}

impl RenderOnce for Progression {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            phase,
            access,
            reason,
            ..
        } = self;

        let wanted = access_text_of(&access);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_lg)
                    .p_3()
                    .text_size(px(13.0)),
            )
            .role(Role::List)
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        div()
                            .look(cn([
                                mark_look(),
                                Look::new()
                                    .bg(theme().primary.opacity(0.1))
                                    .text_color(theme().primary_ink),
                            ]))
                            .child(SendIcon::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .gap_0p5()
                                    .pt_0p5(),
                            )
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(format!("You asked to {wanted}")),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .line_clamp(3)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(reason),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        div()
                            .look(cn([mark_look(), answer_tone_of(phase)]))
                            .child(answer_glyph(phase)),
                    )
                    .child(
                        div()
                            .look(Look::new().pt_0p5().font_weight(FontWeight::MEDIUM))
                            .child(answer_title_of(phase)),
                    ),
            )
    }
}

pub struct AuthKit46 {
    key: Key,
}

component!(AuthKit46);
ndekoui_gpui::default_new!(AuthKit46);

#[allow(dead_code)]
impl AuthKit46 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit46 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let phase = use_signal(window, cx, || Phase::Writing);
        let access = use_signal(window, cx, || VIEWER.to_string());
        let reason = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let timeouts = use_timeouts(window, cx);
        let current = phase();
        let has_error = error.read().is_some();
        let send = {
            let error = error.clone();
            let phase = phase.clone();
            let reason = reason.clone();
            move |_: ClickEvent| {
                let problem = reason_problem_of(&reason.peek());
                let has_problem = problem.is_some();
                error.set(problem);
                if has_problem {
                    return;
                }
                phase.set(Phase::Sending);
                timeouts.schedule(
                    {
                        let phase = phase.clone();
                        move || phase.set(Phase::Sent)
                    },
                    SEND_MS,
                );
            }
        };
        let actions = move || match current {
            Phase::Sent => div()
                .look(Look::new().flex().flex_col().gap_2())
                .child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Lg)
                        .on_click({
                            let phase = phase.clone();
                            move |_| phase.set(Phase::Writing)
                        })
                        .child("Take the request back"),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .justify_center()
                                .gap_1()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("Answer as Oskar")
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let phase = phase.clone();
                                    move |_| phase.set(Phase::Approved)
                                })
                                .child("Approve"),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| phase.set(Phase::Declined))
                                .child("Decline"),
                        ),
                )
                .into_any_element(),
            Phase::Approved => Button::new()
                .size(ButtonSize::Lg)
                .on_click(move |_| {
                    toast::message("Tarn & Ash would open here", ToastOptions::new());
                })
                .child("Open Tarn & Ash")
                .into_any_element(),
            _ => Button::new()
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Lg)
                .on_click({
                    let reason = reason.clone();
                    move |_| {
                        reason.set(String::new());
                        phase.set(Phase::Writing);
                    }
                })
                .child("Ask again")
                .into_any_element(),
        };
        let content = Drawing::new({
            let current = current.clone();
            move || match current {
                Phase::Writing | Phase::Sending => Roots::new()
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5().text_size(px(13.0)))
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child("What you need to do"),
                            )
                            .child(
                                Segments::new()
                                    .value(access())
                                    .segments(access_segments())
                                    .label("What you need to do")
                                    .on_value_change({
                                        let access = access.clone();
                                        move |value: String| access.set(value)
                                    }),
                            ),
                    )
                    .child(
                        Field::new()
                            .look(Look::new().gap_0())
                            .invalid(has_error)
                            .child(FieldLabel::new().look(Look::new().mb_1p5()).child("Why"))
                            .child(
                                Textarea::new()
                                    .look(Look::new().min_h_20())
                                    .aria_label("Why")
                                    .aria_invalid(has_error)
                                    .placeholder("I am drawing the covers of the spring list")
                                    .value(reason())
                                    .on_value_change({
                                        let error = error.clone();
                                        let reason = reason.clone();
                                        move |value: String| {
                                            reason.set(value);
                                            error.set(None);
                                        }
                                    }),
                            )
                            .child(ErrorPresence::new().error(error())),
                    )
                    .child(
                        MorphButton::new()
                            .look(Look::new().w_full())
                            .state(morph_of(current))
                            .labels(send_labels())
                            .size(ButtonSize::Lg)
                            .on_click(send.clone()),
                    )
                    .into_any_element(),
                _ => Roots::new()
                    .child(Progression::new(current).access(access()).reason(reason()))
                    .child(actions())
                    .into_any_element(),
            }
        });
        AuthCard::new()
            .footer(
                div()
                    .look(Look::new().flex().items_center().justify_center().gap_2())
                    .child(Avatar::new().look(Look::new().size_5()).seed("Oskar Vell"))
                    .child("Oskar Vell owns this workspace")
                    .into_any_element(),
            )
            .child(
                CompanyMark::new()
                    .look(Look::new().size_11().rounded(theme().radius_xl))
                    .seed("Tarn & Ash"),
            )
            .child(
                StepSwap::new()
                    .step_key(step_key_of(current))
                    .content(move || {
                        Roots::new()
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().flex().flex_col().gap_1p5(),
                                        enter_look(),
                                    ]))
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
                                            .child(title_of(current)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(line_of(current)),
                                    ),
                            )
                            .child(content.clone())
                    }),
            )
    }
}
