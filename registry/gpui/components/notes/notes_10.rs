use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ChevronDownIcon, GlobeIcon, LinkIcon, LockIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};
use ndekoui_gpui::{control, html, toast};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::Button;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::switch::Switch;

use super::parts::library::{card_look, enter_look};

const SHARE_LINK: &str = "https://notes.example/s/garden-plan";

fn role_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_7()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_3p5())
}

fn glyph_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .text_color(theme().muted_foreground)
        .flex()
        .size_8()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .svg_look(|look| look.size_4())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RoleName {
    Edit,
    Comment,
    View,
}

impl RoleName {
    const ALL: [Self; 3] = [Self::Edit, Self::Comment, Self::View];

    fn label(self) -> &'static str {
        match self {
            Self::Edit => "Can edit",
            Self::Comment => "Can comment",
            Self::View => "Can view",
        }
    }

    fn of(label: &str) -> Self {
        let found = Self::ALL.into_iter().find(|role| role.label() == label);
        found.unwrap_or(Self::View)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Member {
    name: String,
    email: String,
    role: RoleName,
    is_pending: bool,
}

fn member_of(name: &str, email: &str, role: RoleName) -> Member {
    Member {
        name: name.to_string(),
        email: email.to_string(),
        role,
        is_pending: false,
    }
}

fn first_members() -> Vec<Member> {
    vec![
        member_of("Ilan Brandt", "ilan@garden.example", RoleName::Edit),
        member_of("Noor Haddad", "noor@garden.example", RoleName::Comment),
    ]
}

fn invite_problem_of(email: &str, members: &[Member]) -> Option<&'static str> {
    let Some((name, domain)) = email.split_once('@') else {
        return Some("Enter an email address, like mira@garden.example");
    };
    let has_dot = domain.contains('.') && !domain.ends_with('.');
    let is_complete = !name.is_empty() && has_dot;
    if !is_complete {
        return Some("The end of this address is missing");
    }
    let is_known = members.iter().any(|member| member.email == email);
    is_known.then_some("This person already has access")
}

fn invited(email: &str, role: RoleName) -> Member {
    Member {
        name: email.to_string(),
        email: email.to_string(),
        role,
        is_pending: true,
    }
}

fn set_role(members: &mut [Member], email: &str, role: RoleName) {
    let found = members.iter_mut().find(|member| member.email == email);
    if let Some(member) = found {
        member.role = role;
    }
}

fn access_hint_of(is_public: bool) -> &'static str {
    match is_public {
        true => "Anyone with the link can view",
        false => "Only the people above can open the note",
    }
}

struct RoleMenu {
    key: Key,
    role: RoleName,
    label: String,
    on_change: EventHandler<RoleName>,
    on_remove: Option<EventHandler<()>>,
}

component!(RoleMenu);

impl RoleMenu {
    #[track_caller]
    pub fn new(role: RoleName) -> Self {
        Self {
            key: Key::here(),
            role,
            label: String::new(),
            on_change: Callback::new(|_| {}),
            on_remove: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(RoleName) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Some(Callback::new(on_remove));
        self
    }
}

impl RenderOnce for RoleMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            role,
            label,
            on_change,
            on_remove,
            ..
        } = self;

        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(role_button_look())
                    .aria_label(label)
                    .child(role.label())
                    .child(ChevronDownIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(role.label())
                            .on_value_change(move |label: String| {
                                on_change.call(RoleName::of(&label))
                            })
                            .children(RoleName::ALL.into_iter().map(|choice| {
                                DropdownMenuRadioItem::new()
                                    .key(choice.label())
                                    .value(choice.label())
                                    .close_on_click(true)
                                    .child(choice.label())
                            })),
                    )
                    .when_some(on_remove, |parent, on_remove| {
                        parent.child(DropdownMenuSeparator::new()).child(
                            DropdownMenuItem::new()
                                .variant(DropdownMenuItemVariant::Destructive)
                                .on_click(move |_| on_remove.call(()))
                                .child("Remove access"),
                        )
                    }),
            )
    }
}

pub struct Notes10 {
    key: Key,
}

component!(Notes10);
ndekoui_gpui::default_new!(Notes10);

#[allow(dead_code)]
impl Notes10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notes10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let members = use_signal(window, cx, first_members);
        let email = use_signal(window, cx, String::new);
        let invite_role = use_signal(window, cx, || RoleName::View);
        let problem = use_signal(window, cx, || None::<&'static str>);
        let is_public = use_signal(window, cx, || false);
        let cannot_invite = email.read().trim().is_empty();
        let invite = {
            let email = email.clone();
            let invite_role = invite_role.clone();
            let members = members.clone();
            let problem = problem.clone();
            move |_: FormEvent| {
                prevent_default();
                let typed = email.peek().trim().to_lowercase();
                let found = invite_problem_of(&typed, &members.peek());
                problem.set(found);
                if found.is_some() {
                    return;
                }
                members.write().push(invited(&typed, *invite_role.peek()));
                email.set(String::new());
                toast::success("Invitation ready to send", ToastOptions::new());
            }
        };
        let remove = {
            let members = members.clone();
            move |member: Member| {
                members.write().retain(|kept| kept.email != member.email);
                let message = format!("{} no longer has access", member.name);
                let restore = {
                    let members = members.clone();
                    move |_: &ClickEvent| {
                        let members = members;
                        members.write().push(member.clone());
                    }
                };
                let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
                toast::message(message, options);
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .w_full()
                    .min_w_0()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_4()
                    .p_4(),
            ]))
            .role(Role::Region)
            .aria_label("Share the note")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Share \"Garden plan\""),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("People get the role you pick here."),
                    ),
            )
            .child(control::form(
                invite,
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(Look::new().flex().gap_2())
                            .child(
                                div()
                                    .look(Look::new().relative().min_w_0().flex_1())
                                    .child(
                                        Input::new()
                                            .look(Look::new().pr(rems(7.0)))
                                            .r#type("text")
                                            .placeholder("Email address")
                                            .aria_label("Email address")
                                            .aria_invalid(problem().is_some())
                                            .value(email())
                                            .on_value_change({
                                                let problem = problem.clone();
                                                move |text: String| {
                                                    email.set(text);
                                                    problem.set(None);
                                                }
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .absolute()
                                                    .top_1_2()
                                                    .right_1()
                                                    .translate_y(relative(-0.5)),
                                            )
                                            .child(
                                                RoleMenu::new(invite_role())
                                                    .label("Role of the new person")
                                                    .on_change(move |role| invite_role.set(role)),
                                            ),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .r#type("submit")
                                    .disabled(cannot_invite)
                                    .child("Invite"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().destructive_ink)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .empty(|look| look.hidden()),
                            )
                            .role(Role::Alert)
                            .child(problem().unwrap_or_default()),
                    ),
            ))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .role(Role::List)
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2p5().py_1())
                            .child(
                                Avatar::new()
                                    .look(Look::new().size_8())
                                    .seed("Mira Solberg"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Mira Solberg (you)"),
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
                                            .child("mira@garden.example"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Owner"),
                            ),
                    )
                    .children(members().into_iter().map(|member| {
                        div()
                            .id(member.email.clone())
                            .look(cn([
                                enter_look(),
                                Look::new().flex().items_center().gap_2p5().py_1(),
                            ]))
                            .child(
                                Avatar::new()
                                    .look(Look::new().size_8())
                                    .seed(member.name.clone()),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(member.name.clone()),
                                    )
                                    .map(|parent| {
                                        if member.is_pending {
                                            return parent.child(
                                                Badge::new()
                                                    .look(Look::new().w_fit())
                                                    .variant(BadgeVariant::Secondary)
                                                    .child("Invited"),
                                            );
                                        }
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .truncate()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(member.email.clone()),
                                        )
                                    }),
                            )
                            .child(
                                RoleMenu::new(member.role)
                                    .label(format!("Role of {}", member.name))
                                    .on_change({
                                        let email = member.email.clone();
                                        {
                                            let members = members.clone();
                                            move |role| set_role(&mut members.write(), &email, role)
                                        }
                                    })
                                    .on_remove({
                                        let member = member.clone();
                                        {
                                            let remove = remove.clone();
                                            move |_| remove(member.clone())
                                        }
                                    }),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(
                        html::label()
                            .look(Look::new().flex().cursor_pointer().items_center().gap_2p5())
                            .child(div().look(glyph_look()).map(|parent| {
                                if is_public() {
                                    return parent.child(GlobeIcon::new());
                                }
                                parent.child(LockIcon::new())
                            }))
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Share by link"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(access_hint_of(is_public())),
                                    ),
                            )
                            .child(Switch::new().checked(is_public()).on_checked_change({
                                let is_public = is_public.clone();
                                move |next| is_public.set(next)
                            })),
                    )
                    .when(is_public(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    enter_look(),
                                    Look::new()
                                        .bg(theme().card)
                                        .ring(theme().hairline, theme().border)
                                        .flex()
                                        .h_8()
                                        .items_center()
                                        .gap_2()
                                        .rounded(theme().radius_md)
                                        .pr_1()
                                        .pl_2p5(),
                                ]))
                                .child(
                                    LinkIcon::new().look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .size_3p5()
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
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(SHARE_LINK),
                                )
                                .child(CopyButton::new().text(SHARE_LINK).label("Copy the link")),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Fictional people and link."),
            )
    }
}
