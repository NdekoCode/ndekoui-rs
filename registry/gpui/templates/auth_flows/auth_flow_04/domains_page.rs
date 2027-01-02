use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{GlobeIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::auth_card::SwapLabel;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::empty_state::EmptyState;

use super::console::Console;
use super::data::{Ask, Domain, VERIFY_HOST, WORK_MS, domain_problem_of, record_of};
use super::panel::{Panel, PanelRow, RowMark, RowPanel};
use super::parts::{TextField, focus_problem, use_delay};

fn domain_line_of(domain: &Domain) -> &'static str {
    if domain.is_verified {
        return "People with this address can use single sign-on.";
    }
    if domain.checks == 0 {
        return "Add the record below where you manage the domain, then check it.";
    }
    "The last check did not find the record. It can take a few minutes to appear."
}

fn check_label_of(is_checking: bool) -> &'static str {
    if is_checking {
        return "Checking";
    }
    "Check the record"
}

struct AddDomainForm {
    key: Key,
    console: Console,
}

component!(AddDomainForm);

impl AddDomainForm {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderOnce for AddDomainForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { console, .. } = self;

        let name = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let add = {
            let error = error.clone();
            let name = name.clone();
            move |_: FormEvent| {
                prevent_default();
                let problem = domain_problem_of(&console.domains.peek(), &name.peek());
                let has_problem = problem.is_some();
                error.set(problem);
                if has_problem {
                    focus_problem();
                    return;
                }
                console.add_domain(&name.peek());
                name.set(String::new());
            }
        };
        Panel::new().child(control::form(
            add,
            div()
                .look(Look::new().flex().flex_wrap().items_start().gap_3())
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1().flex_basis(rems(14.0)))
                        .child(
                            TextField::new(name, error)
                                .label("Add a domain")
                                .placeholder("company.example"),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().sm(|look| look.pt(rems(1.625))))
                        .child(Button::new().r#type("submit").child("Add domain")),
                ),
        ))
    }
}

struct DomainRow {
    key: Key,
    console: Console,
    domain: Domain,
}

component!(DomainRow);

impl DomainRow {
    #[track_caller]
    pub fn new(console: Console, domain: Domain) -> Self {
        Self {
            key: Key::here(),
            console,
            domain,
        }
    }
}

impl RenderOnce for DomainRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            console, domain, ..
        } = self;

        let id = domain.id;
        let record = record_of(id);
        let is_checking = use_signal(window, cx, || false);
        use_delay(window, cx, is_checking, WORK_MS, {
            let console = console.clone();
            let id = id.clone();
            let is_checking = is_checking.clone();
            move || {
                is_checking.set(false);
                console.check_domain(id);
            }
        });
        PanelRow::new()
            .lead(
                RowMark::new()
                    .child(GlobeIcon::new().look(Look::new().size_4()))
                    .into_any_element(),
            )
            .title(domain.name.clone())
            .line(domain_line_of(&domain))
            .badge(if domain.is_verified {
                Badge::new()
                    .variant(BadgeVariant::Success)
                    .child("Verified")
                    .into_any_element()
            } else {
                Badge::new()
                    .variant(BadgeVariant::Secondary)
                    .child("Waiting")
                    .into_any_element()
            })
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .aria_label(format!("Remove {}", domain.name))
                    .on_click(move |_| console.ask_about(Ask::RemoveDomain(id)))
                    .child(Trash2Icon::new()),
            )
            .when(!domain.is_verified, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.035))
                                .flex()
                                .w_full()
                                .flex_wrap()
                                .items_center()
                                .gap_x_6()
                                .gap_y_3()
                                .rounded(theme().radius_lg)
                                .p_3()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(
                            div()
                                .look(Look::new().min_w_0())
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child("TXT record name"),
                                )
                                .child(
                                    div()
                                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                                        .child(VERIFY_HOST),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().min_w_0().flex_1().flex_basis(rems(11.0)))
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child("Value"),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().items_center().gap_1())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .min_w_0()
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(record.clone()),
                                        )
                                        .child(
                                            CopyButton::new()
                                                .text(record.clone())
                                                .label("Copy the value"),
                                        ),
                                ),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .disabled(is_checking())
                                .focusable_when_disabled(true)
                                .on_click({
                                    let is_checking = is_checking.clone();
                                    move |_| is_checking.set(true)
                                })
                                .child(SwapLabel::new().text(check_label_of(is_checking()))),
                        ),
                )
            })
    }
}

pub struct DomainsPage {
    key: Key,
    console: Console,
}

roots!(DomainsPage);

#[allow(dead_code)]
impl DomainsPage {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderRoots for DomainsPage {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { console, .. } = self;

        let domains = console.domains.cloned();
        Roots::new()
            .child(AddDomainForm::new(console))
            .map(|parent| {
                if domains.is_empty() {
                    return parent.child(
                        EmptyState::new()
                            .title("No domains yet")
                            .description("Add the domain in your work email to use single sign-on.")
                            .icon(GlobeIcon::new().into_any_element()),
                    );
                }
                parent.child(
                    RowPanel::new().label("Domains").children(
                        domains
                            .into_iter()
                            .map(|domain| DomainRow::new(console, domain.clone()).key(domain.id)),
                    ),
                )
            })
    }
}
