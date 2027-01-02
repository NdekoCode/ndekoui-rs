use gpui::Empty;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{Trash2Icon, UsersIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;

use super::choice_select::ChoiceSelect;
use super::console::Console;
use super::data::{
    ALL_ROLES, Ask, Member, OWNER, ROLE_FILTERS, ROLES, invite_problem_of, shown_members,
};
use super::panel::{Panel, PanelRow, RowPanel, SearchBox};
use super::parts::{TextField, focus_problem, focus_title};
use super::rules::email_problem_of;

struct InviteForm {
    key: Key,
    console: Console,
}

component!(InviteForm);

impl InviteForm {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderOnce for InviteForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { console, .. } = self;

        let email = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let role = use_signal(window, cx, || ROLES[1].to_string());

        let invite = {
            let email = email.clone();
            let error = error.clone();
            let role = role.clone();
            move |_: FormEvent| {
                prevent_default();
                let address = email.peek().trim().to_string();
                let shape_problem = email_problem_of(&address);
                let known_problem = invite_problem_of(&console.members.peek(), &address);
                let problem = shape_problem.or(known_problem);
                let has_problem = problem.is_some();
                error.set(problem);
                if has_problem {
                    focus_problem();
                    return;
                }
                console.invite(&address, &role.peek());
                email.set(String::new());
                toast::success("Invitation sent", ToastOptions::new());
            }
        };

        Panel::new().child(control::form(
            invite,
            div()
                .look(Look::new().flex().flex_wrap().items_start().gap_3())
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1().flex_basis(rems(14.0)))
                        .child(
                            TextField::new(email, error)
                                .label("Invite by email")
                                .kind("email")
                                .placeholder("name@company.com"),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .gap_2()
                                .max_sm(|look| look.w_full())
                                .sm(|look| look.pt(rems(1.625))),
                        )
                        .child(
                            ChoiceSelect::new(&ROLES)
                                .look(Look::new().min_w(rems(7.0)))
                                .label("Role of the invited person")
                                .value(role())
                                .on_change(move |next: String| role.set(next)),
                        )
                        .child(Button::new().r#type("submit").child("Send invitation")),
                ),
        ))
    }
}

struct MemberRow {
    key: Key,
    console: Console,
    member: Member,
}

component!(MemberRow);

impl MemberRow {
    #[track_caller]
    pub fn new(console: Console, member: Member) -> Self {
        Self {
            key: Key::here(),
            console,
            member,
        }
    }
}

impl RenderOnce for MemberRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            console, member, ..
        } = self;

        let id = member.id;
        let is_owner = member.role == OWNER;
        PanelRow::new()
            .lead(
                Avatar::new()
                    .look(Look::new().size_9())
                    .seed(member.name.clone())
                    .into_any_element(),
            )
            .title(member.name.clone())
            .line(member.email.clone())
            .badge(if member.is_pending {
                Badge::new()
                    .variant(BadgeVariant::Info)
                    .child("Invited")
                    .into_any_element()
            } else {
                Empty.into_any_element()
            })
            .map(|parent| {
                if is_owner {
                    return parent
                        .child(Badge::new().variant(BadgeVariant::Secondary).child("Owner"));
                }
                parent.child(
                    div()
                        .look(Look::new().flex().items_center().gap_1())
                        .child(
                            ChoiceSelect::new(&ROLES)
                                .look(Look::new().min_w(rems(7.0)))
                                .label(format!("Role of {}", member.name))
                                .value(member.role.clone())
                                .on_change({
                                    let console = console.clone();
                                    let id = id.clone();
                                    move |next: String| console.change_role(id, &next)
                                }),
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Icon)
                                .aria_label(format!("Remove {}", member.name))
                                .on_click(move |_| console.ask_about(Ask::RemoveMember(id)))
                                .child(Trash2Icon::new()),
                        ),
                )
            })
    }
}

pub struct MembersPage {
    key: Key,
    console: Console,
}

roots!(MembersPage);

#[allow(dead_code)]
impl MembersPage {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderRoots for MembersPage {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { console, .. } = self;

        let text = use_signal(window, cx, String::new);
        let role = use_signal(window, cx, || ALL_ROLES.to_string());
        let shown = shown_members(&console.members.read(), &text.read(), &role.read());
        Roots::new()
            .child(InviteForm::new(console))
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_2())
                    .child(SearchBox::new(text).label("Search people"))
                    .child(
                        div().look(Look::new().w_32().flex_shrink_0()).child(
                            ChoiceSelect::new(&ROLE_FILTERS)
                                .label("Filter by role")
                                .value(role())
                                .on_change({
                                    let role = role.clone();
                                    move |next: String| role.set(next)
                                }),
                        ),
                    ),
            )
            .map(|parent| {
                if shown.is_empty() {
                    return parent.child(
                        EmptyState::new()
                            .title("Nobody matches")
                            .description("Try another name or role.")
                            .icon(UsersIcon::new().into_any_element())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| {
                                        text.set(String::new());
                                        role.set(ALL_ROLES.to_string());
                                        focus_title();
                                    })
                                    .child("Clear the filters"),
                            ),
                    );
                }
                parent.child(
                    RowPanel::new().label("Members").children(
                        shown
                            .into_iter()
                            .map(|member| MemberRow::new(console, member.clone()).key(member.id)),
                    ),
                )
            })
    }
}
