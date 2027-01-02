use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{ArrowLeftIcon, ChevronRightIcon, PlusIcon, UsersIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::auth_card::SubmitButton;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

use super::choices::{ChoiceChips, ColorChoice};
use super::data::{ADDRESS_HOST, INVITE_CODE, ORGANISATION, SIZES, Step, Way};
use super::parts::{PreviewNote, StepTitle, TextField};
use super::rules::slug_of;
use super::session::Session;

fn way_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .group("group")
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .text_left()
        .transition(Moves::SHADOW | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.ring_color(theme().foreground.opacity(0.2)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.99))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

fn way_mark_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().primary_ink)
        .flex()
        .size_10()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

fn address_line_of(name: &str) -> String {
    let slug = slug_of(name);
    if slug.is_empty() {
        return format!("Your address will end in {ADDRESS_HOST}");
    }
    format!("Your address will be {slug}.{ADDRESS_HOST}")
}

pub struct BackButton {
    key: Key,
    session: Session,
    step: Step,
}

component!(BackButton);

#[allow(dead_code)]
impl BackButton {
    #[track_caller]
    pub fn new(session: Session, step: Step) -> Self {
        Self {
            key: Key::here(),
            session,
            step,
        }
    }
}

impl RenderOnce for BackButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { session, step, .. } = self;

        Button::new()
            .r#type("button")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Lg)
            .on_click(move |_| session.go_to(step))
            .child(ArrowLeftIcon::new())
            .child("Back")
    }
}

pub struct ChoiceStep {
    key: Key,
    session: Session,
}

roots!(ChoiceStep);

#[allow(dead_code)]
impl ChoiceStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for ChoiceStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        let takes_focus = *session.has_moved.peek();
        Roots::new()
            .child(
                StepTitle::new()
                    .title("Where will you work?")
                    .takes_focus(takes_focus)
                    .child("Start an organisation, or join one that already exists."),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        html::button()
                            .look(way_look())
                            .on_click({
                                let session = session.clone();
                                move |_| session.start(Way::Create)
                            })
                            .child(
                                div()
                                    .look(way_mark_look())
                                    .data("aria-hidden", true)
                                    .child(PlusIcon::new().look(Look::new().size(rems(1.125)))),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Create an organisation"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child("You name it, invite people and pick a plan."),
                                    ),
                            )
                            .child(
                                ChevronRightIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_4(),
                                ),
                            ),
                    )
                    .child(
                        html::button()
                            .look(way_look())
                            .on_click(move |_| session.start(Way::Join))
                            .child(
                                div()
                                    .look(way_mark_look())
                                    .data("aria-hidden", true)
                                    .child(UsersIcon::new().look(Look::new().size(rems(1.125)))),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Join with an invitation"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child("Someone sent you a code."),
                                    ),
                            )
                            .child(
                                ChevronRightIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_4(),
                                ),
                            ),
                    ),
            )
    }
}

pub struct DetailsStep {
    key: Key,
    session: Session,
}

roots!(DetailsStep);

#[allow(dead_code)]
impl DetailsStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for DetailsStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        Roots::new()
            .child(
                StepTitle::new()
                    .title("Name your organisation")
                    .takes_focus(true)
                    .child("Members see the name and the colour."),
            )
            .child(control::form(
                {
                    let session = session.clone();
                    move |_: FormEvent| {
                        prevent_default();
                        session.save_details();
                    }
                },
                div()
                    .look(Look::new().flex().flex_col().gap_5())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                TextField::new(session.name, session.name_error)
                                    .label("Organisation name")
                                    .autocomplete("organization")
                                    .placeholder("Quarry Lane Repairs"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(address_line_of(&session.name.read())),
                            ),
                    )
                    .child(ChoiceChips::new(&SIZES, session.size).label("How many people?"))
                    .child(ColorChoice::new(session.color).label("Colour"))
                    .child(
                        div()
                            .look(Look::new().flex().gap_2())
                            .child(BackButton::new(session, Step::Choice))
                            .child(
                                SubmitButton::new()
                                    .look(Look::new().min_w_0().flex_1())
                                    .label("Continue")
                                    .working_label("Saving")
                                    .is_working(false),
                            ),
                    ),
            ))
    }
}

pub struct CodeStep {
    key: Key,
    session: Session,
}

roots!(CodeStep);

#[allow(dead_code)]
impl CodeStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for CodeStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        Roots::new()
            .child(
                StepTitle::new()
                    .title("Enter your invitation code")
                    .takes_focus(true)
                    .child("It is at the bottom of the email you received."),
            )
            .child(control::form(
                {
                    let session = session.clone();
                    move |_: FormEvent| {
                        prevent_default();
                        session.check_invitation();
                    }
                },
                div()
                    .look(Look::new().flex().flex_col().gap_4())
                    .child(
                        TextField::new(session.code, session.code_error)
                            .label("Invitation code")
                            .placeholder("ABC-0000")
                            .read_only(session.is_checking.cloned()),
                    )
                    .child(
                        PreviewNote::new()
                            .text("The code in this preview is")
                            .secret(INVITE_CODE),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().gap_2())
                            .child(BackButton::new(session, Step::Choice))
                            .child(
                                SubmitButton::new()
                                    .look(Look::new().min_w_0().flex_1())
                                    .label("Find the organisation")
                                    .working_label("Looking")
                                    .is_working(session.is_checking.cloned()),
                            ),
                    ),
            ))
    }
}

pub struct OrganisationStep {
    key: Key,
    session: Session,
}

roots!(OrganisationStep);

#[allow(dead_code)]
impl OrganisationStep {
    #[track_caller]
    pub fn new(session: Session) -> Self {
        Self {
            key: Key::here(),
            session,
        }
    }
}

impl RenderRoots for OrganisationStep {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { session, .. } = self;

        Roots::new()
            .child(
                StepTitle::new()
                    .title("Is this the right place?")
                    .takes_focus(true)
                    .child(format!(
                        "{} invited you as a member.",
                        ORGANISATION.invited_by
                    )),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .items_center()
                            .gap_4()
                            .rounded(theme().radius_xl)
                            .p_4(),
                    )
                    .child(
                        CompanyMark::new()
                            .seed(ORGANISATION.name)
                            .size(CompanyMarkSize::Lg),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(ORGANISATION.name),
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
                                    .child(ORGANISATION.line),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .children_look(|look| look.not_first(|look| look.ml_neg_2()))
                                    .max_sm(|look| look.hidden()),
                            )
                            .data("aria-hidden", true)
                            .children(ORGANISATION.members.into_iter().map(|member| {
                                Avatar::new()
                                    .key(member)
                                    .look(Look::new().ring(px(2.0), theme().card).size_7())
                                    .seed(member)
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(BackButton::new(session, Step::Code))
                    .child(
                        Button::new()
                            .look(Look::new().min_w_0().flex_1())
                            .size(ButtonSize::Lg)
                            .on_click(move |_| session.prepare())
                            .child(format!("Join {}", ORGANISATION.name)),
                    ),
            )
    }
}
