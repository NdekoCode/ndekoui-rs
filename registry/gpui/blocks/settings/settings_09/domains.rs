use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{GlobeIcon, PlusIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::card_look;
use super::model::Organization;

struct DomainRow {
    key: Key,
    domain: String,
    organization: Signal<Organization>,
}

component!(DomainRow);

impl DomainRow {
    #[track_caller]
    pub fn new(organization: Signal<Organization>) -> Self {
        Self {
            key: Key::here(),
            domain: String::new(),
            organization,
        }
    }

    pub fn domain(mut self, domain: impl Into<String>) -> Self {
        self.domain = domain.into();
        self
    }
}

impl RenderOnce for DomainRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            domain,
            organization,
            ..
        } = self;

        let organization = organization;
        let shown = domain.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .rounded(theme().radius_lg)
                    .py_1p5()
                    .pr_1p5()
                    .pl_3()
                    .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
                    .motion_reduce(|look| look.no_transition())
                    .starting(|look| look.translate_y(rems(0.25)).opacity(0.0)),
            )
            .child(
                GlobeIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_4()
                        .flex_shrink_0(),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(shown.clone()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Remove {shown}"))
                    .on_click(move |_| organization.write().remove_domain(&domain))
                    .child(XIcon::new()),
            )
    }
}

pub struct Domains {
    key: Key,
    organization: Signal<Organization>,
}

component!(Domains);

#[allow(dead_code)]
impl Domains {
    #[track_caller]
    pub fn new(organization: Signal<Organization>) -> Self {
        Self {
            key: Key::here(),
            organization,
        }
    }
}

impl RenderOnce for Domains {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { organization, .. } = self;

        let organization = organization;
        let domains = organization.read().domains.clone();
        let domain = organization.read().domain.clone();
        let error = organization.read().domain_error.clone();
        let add = {
            let organization = organization.clone();
            move |_: FormEvent| {
                prevent_default();
                organization.write().add_domain();
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new().flex().flex_col().gap_4().p_5(),
            ]))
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
                            .child("Open door"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                "People with an email at these domains join without an invitation.",
                            ),
                    ),
            )
            .map(|parent| {
                if domains.is_empty() {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("The door is closed. Everyone needs an invitation."),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .role(Role::List)
                        .children(domains.into_iter().map(|domain| {
                            DomainRow::new(organization)
                                .key(domain.clone())
                                .domain(domain)
                        })),
                )
            })
            .child(control::form(
                add,
                div()
                    .look(Look::new().flex().items_start().gap_2())
                    .child(
                        Field::new()
                            .look(Look::new().min_w_0().flex_1().gap_0())
                            .invalid(error.is_some())
                            .child(
                                FieldLabel::new()
                                    .look(Look::new().sr_only())
                                    .child("Domain"),
                            )
                            .child(
                                Input::new()
                                    .value(domain)
                                    .placeholder("studio.example")
                                    .on_value_change(move |text: String| {
                                        organization.write().change_domain(text)
                                    }),
                            )
                            .child(ErrorPresence::new().error(error)),
                    )
                    .child(
                        Button::new()
                            .r#type("submit")
                            .variant(ButtonVariant::Outline)
                            .child(PlusIcon::new())
                            .child("Add domain"),
                    ),
            ))
    }
}
