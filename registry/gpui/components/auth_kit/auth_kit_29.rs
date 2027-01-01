use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{EllipsisIcon, LinkIcon, SearchIcon, SendIcon, UserMinusIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::auth_kit::parts::account_kit::{AccountPanel, OrgRole, RoleSelect};
use crate::components::lib::words::count_of;
use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

const ALL: &str = "all";

const ACTIVE: &str = "active";

const PENDING: &str = "pending";

fn person_cell_look() -> Look {
    Look::new()
        .w_full()
        .max_w_0()
        .py_2p5()
        .pl_4()
        .sm(|look| look.pl_5())
}

fn seen_cell_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .hidden()
        .text_xs()
        .line_height(rems(1.0))
        .whitespace_nowrap()
        .sm(|look| look.block())
}

#[derive(Clone, PartialEq)]
struct Member {
    name: &'static str,
    email: &'static str,
    role: OrgRole,
    seen: &'static str,
    is_pending: bool,
}

fn members() -> Vec<Member> {
    vec![
        Member {
            name: "Ines Valcourt",
            email: "ines@fernhollow.example",
            role: OrgRole::Owner,
            seen: "Now",
            is_pending: false,
        },
        Member {
            name: "Oskar Lindqvist-Moreau",
            email: "oskar.lindqvist-moreau@fernhollow.example",
            role: OrgRole::Admin,
            seen: "2 hours ago",
            is_pending: false,
        },
        Member {
            name: "Priya Sandhill",
            email: "priya@fernhollow.example",
            role: OrgRole::Member,
            seen: "Yesterday",
            is_pending: false,
        },
        Member {
            name: "Tomas Reyle",
            email: "tomas@fernhollow.example",
            role: OrgRole::Viewer,
            seen: "12 December",
            is_pending: false,
        },
        Member {
            name: "Amara Dunfield",
            email: "amara@fernhollow.example",
            role: OrgRole::Member,
            seen: "Invited 3 days ago",
            is_pending: true,
        },
        Member {
            name: "Juno Hask",
            email: "juno.hask@quillmoor.example",
            role: OrgRole::Viewer,
            seen: "Invited today",
            is_pending: true,
        },
    ]
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new(ALL, "Everyone"),
        Segment::new(ACTIVE, "Active"),
        Segment::new(PENDING, "Pending"),
    ]
}

fn is_in_group(member: &Member, group: &str) -> bool {
    match group {
        ACTIVE => !member.is_pending,
        PENDING => member.is_pending,
        _ => true,
    }
}

fn is_named(member: &Member, search: &str) -> bool {
    let query = search.trim().to_lowercase();
    let name = member.name.to_lowercase();
    name.contains(&query) || member.email.contains(&query)
}

fn shown_of(members: &[Member], search: &str, group: &str) -> Vec<Member> {
    let mut shown = members.to_vec();
    shown.retain(|member| is_in_group(member, group));
    shown.retain(|member| is_named(member, search));
    shown
}

fn summary_of(members: &[Member]) -> String {
    let pending = members.iter().filter(|member| member.is_pending).count();
    let active = members.len() - pending;
    let people = count_of(active, "member", None);
    let invitations = count_of(pending, "pending invitation", None);
    format!("{people}, {invitations}")
}

fn removal_title_of(member: &Member) -> String {
    if member.is_pending {
        return format!("Withdraw the invitation of {}", member.name);
    }
    format!("Remove {}", member.name)
}

fn removal_line_of(member: &Member) -> &'static str {
    if member.is_pending {
        return "The link in their email stops working. You can invite them again later.";
    }
    "They lose access right away. Their projects stay with the organisation."
}

fn removal_action_of(member: &Member) -> &'static str {
    if member.is_pending {
        return "Withdraw invitation";
    }
    "Remove member"
}

fn removed_line_of(member: &Member) -> String {
    if member.is_pending {
        return format!("Invitation of {} withdrawn", member.name);
    }
    format!("{} removed", member.name)
}

struct MemberRow {
    key: Key,
    member: Member,
    on_role: EventHandler<OrgRole>,
    on_remove: EventHandler<Member>,
}

component!(MemberRow);

impl MemberRow {
    #[track_caller]
    pub fn new(member: Member) -> Self {
        Self {
            key: Key::here(),
            member,
            on_role: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_role(mut self, on_role: impl Fn(OrgRole) + 'static) -> Self {
        self.on_role = Callback::new(on_role);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(Member) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for MemberRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            member,
            on_role,
            on_remove,
            ..
        } = self;

        let is_owner = member.role == OrgRole::Owner;
        let is_pending = member.is_pending;
        let name = member.name;
        let action = removal_action_of(&member);
        TableRow::new()
            .child(
                TableCell::new().look(person_cell_look()).child(
                    div()
                        .look(Look::new().flex().min_w_0().items_center().gap_3())
                        .child(
                            Avatar::new()
                                .look(Look::new().size_8().flex_shrink_0())
                                .seed(name),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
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
                                                .child(name),
                                        )
                                        .when(is_pending, |parent| {
                                            parent.child(
                                                Badge::new()
                                                    .variant(BadgeVariant::Warning)
                                                    .child("Pending"),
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
                                        .child(member.email),
                                ),
                        ),
                ),
            )
            .child(TableCell::new().look(seen_cell_look()).child(member.seen))
            .child(
                TableCell::new()
                    .look(Look::new().text_right())
                    .map(|parent| {
                        if is_owner {
                            return parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_2()
                                            .text_size(px(13.0)),
                                    )
                                    .child("Owner"),
                            );
                        }
                        parent.child(
                            RoleSelect::new(member.role)
                                .label(format!("Role of {name}"))
                                .on_value_change(move |role: OrgRole| on_role.call(role)),
                        )
                    }),
            )
            .child(
                TableCell::new()
                    .look(Look::new().pr_3().text_right().sm(|look| look.pr_4()))
                    .child(
                        DropdownMenu::new()
                            .disabled(is_owner)
                            .child(
                                DropdownMenuTrigger::new()
                                    .look(button_variants(ButtonVariant::Ghost, ButtonSize::IconSm))
                                    .disabled(is_owner)
                                    .aria_label(format!("Actions for {name}"))
                                    .child(EllipsisIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                DropdownMenuContent::new()
                                    .look(Look::new().w_48())
                                    .align(Align::End)
                                    .when(is_pending, |parent| {
                                        parent.child(
                                            DropdownMenuItem::new()
                                                .on_click(move |_| {
                                                    let line =
                                                        format!("Invitation sent again to {name}");
                                                    toast::success(line, ToastOptions::new());
                                                })
                                                .child(SendIcon::new())
                                                .child("Send again"),
                                        )
                                    })
                                    .child(
                                        DropdownMenuItem::new()
                                            .on_click(move |_| {
                                                toast::message(
                                                    "The profile link would be copied",
                                                    ToastOptions::new(),
                                                );
                                            })
                                            .child(LinkIcon::new())
                                            .child("Copy profile link"),
                                    )
                                    .child(DropdownMenuSeparator::new())
                                    .child(
                                        DropdownMenuItem::new()
                                            .variant(DropdownMenuItemVariant::Destructive)
                                            .on_click(move |_| on_remove.call(member.clone()))
                                            .child(UserMinusIcon::new())
                                            .child(action),
                                    ),
                            ),
                    ),
            )
    }
}

pub struct AuthKit29 {
    key: Key,
}

component!(AuthKit29);
ndekoui_gpui::default_new!(AuthKit29);

#[allow(dead_code)]
impl AuthKit29 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit29 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let people = use_signal(window, cx, members);
        let search = use_signal(window, cx, String::new);
        let group = use_signal(window, cx, || ALL.to_string());
        let target = use_signal(window, cx, || None::<Member>);
        let is_asking = use_signal(window, cx, || false);
        let shown = shown_of(&people.read(), &search.read(), &group.read());
        let is_empty = shown.is_empty();
        let line = summary_of(&people.read());
        let removal = target();

        let ask = {
            let is_asking = is_asking.clone();
            let target = target.clone();
            move |member: Member| {
                target.set(Some(member));
                is_asking.set(true);
            }
        };
        let remove = {
            let is_asking = is_asking.clone();
            let people = people.clone();
            move |_: ClickEvent| {
                let Some(member) = target.peek().clone() else {
                    return;
                };
                people.write().retain(|person| person.email != member.email);
                is_asking.set(false);
                toast::success(removed_line_of(&member), ToastOptions::new());
            }
        };
        let change_role = move |email: &'static str, role: OrgRole| {
            for person in people.write().iter_mut() {
                if person.email == email {
                    person.role = role;
                }
            }
        };
        let clear = {
            let group = group.clone();
            let search = search.clone();
            move |_: ClickEvent| {
                search.set(String::new());
                group.set(ALL.to_string());
            }
        };

        AccountPanel::new()
            .look(Look::new().max_w(rems(48.0)))
            .title("Members")
            .line(line)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .px_4()
                            .pb_3()
                            .sm(|look| look.px_5()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_basis(rems(13.0)),
                            )
                            .child(
                                SearchIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .top_0()
                                        .bottom_0()
                                        .left_2p5()
                                        .my_auto()
                                        .size_4(),
                                ),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().pl_8())
                                    .r#type("search")
                                    .aria_label("Search members")
                                    .placeholder("Search by name or email")
                                    .value(search())
                                    .on_value_change(move |value: String| search.set(value)),
                            ),
                    )
                    .child(
                        Segments::new()
                            .value(group())
                            .segments(segments())
                            .label("Show")
                            .on_value_change(move |value: String| group.set(value)),
                    ),
            )
            .map(|parent| {
                if is_empty {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .mx_4()
                                    .mb_4()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_3()
                                    .rounded(theme().radius_lg)
                                    .px_4()
                                    .py_10()
                                    .text_center()
                                    .sm(|look| look.mx_5()),
                            )
                            .role(Role::Status)
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Nobody matches this search."),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(clear)
                                    .child("Show everyone"),
                            ),
                    );
                }
                parent.child(
                    Table::new()
                        .child(
                            TableHeader::new().child(
                                TableRow::new()
                                    .child(
                                        TableHead::new()
                                            .look(Look::new().pl_4().sm(|look| look.pl_5()))
                                            .child("Person"),
                                    )
                                    .child(
                                        TableHead::new()
                                            .look(Look::new().hidden().sm(|look| look.block()))
                                            .child("Last seen"),
                                    )
                                    .child(
                                        TableHead::new()
                                            .look(Look::new().pr_4().text_right())
                                            .child("Role"),
                                    )
                                    .child(
                                        TableHead::new().child(
                                            div().look(Look::new().sr_only()).child("Actions"),
                                        ),
                                    ),
                            ),
                        )
                        .child(TableBody::new().children(shown.into_iter().map(|member| {
                            MemberRow::new(member.clone())
                                .key(member.email)
                                .on_role({
                                    let change_role = change_role.clone();
                                    move |role: OrgRole| change_role(member.email, role)
                                })
                                .on_remove(ask)
                        }))),
                )
            })
            .child(
                AlertDialog::new()
                    .open(is_asking())
                    .on_open_change(move |is_open: bool| is_asking.set(is_open))
                    .child(
                        AlertDialogContent::new().when_some(removal, |parent, member| {
                            parent
                                .child(
                                    AlertDialogHeader::new()
                                        .child(
                                            AlertDialogTitle::new()
                                                .child(removal_title_of(&member)),
                                        )
                                        .child(
                                            AlertDialogDescription::new()
                                                .child(removal_line_of(&member)),
                                        ),
                                )
                                .child(
                                    AlertDialogFooter::new()
                                        .child(AlertDialogCancel::new().child("Keep"))
                                        .child(
                                            AlertDialogAction::new()
                                                .variant(ButtonVariant::Destructive)
                                                .on_click(remove)
                                                .child(removal_action_of(&member)),
                                        ),
                                )
                        }),
                    ),
            )
    }
}
