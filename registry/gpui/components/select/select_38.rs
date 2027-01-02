use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger, SelectValue,
};

#[derive(Clone)]
struct Member {
    value: &'static str,
    name: &'static str,
}

impl PartialEq for Member {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

const MEMBERS: &[Member] = &[
    Member {
        value: "jenny",
        name: "Jenny Hamilton",
    },
    Member {
        value: "paul",
        name: "Paul Smith",
    },
    Member {
        value: "luna",
        name: "Luna Wyen",
    },
];

fn draw_member_label(value: String) -> AnyElement {
    let found = MEMBERS.iter().find(|member| member.value == value);
    let Some(member) = found else {
        return value.into_any_element();
    };
    MemberName::new(member).into_any_element()
}

struct MemberName {
    key: Key,
    member: &'static Member,
}

component!(MemberName);

impl MemberName {
    #[track_caller]
    pub fn new(member: &'static Member) -> Self {
        Self {
            key: Key::here(),
            member,
        }
    }
}

impl RenderOnce for MemberName {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { member, .. } = self;

        div()
            .look(Look::new().flex().min_w_0().items_center().gap_2())
            .child(
                Avatar::new()
                    .look(Look::new().size_5())
                    .data("aria-hidden", true)
                    .seed(member.name),
            )
            .child(div().look(Look::new().truncate()).child(member.name))
    }
}

pub struct Select38 {
    key: Key,
}

component!(Select38);
ndekoui_gpui::default_new!(Select38);

#[allow(dead_code)]
impl Select38 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select38 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Assignee"))
            .child(
                Select::new()
                    .label_view(Callback::new(draw_member_label))
                    .default_value("jenny")
                    .child(
                        SelectTrigger::new()
                            .look(Look::new().pl_1p5())
                            .child(SelectValue::new().placeholder("Pick a team member")),
                    )
                    .child(
                        SelectContent::new().child(
                            SelectGroup::new()
                                .child(SelectLabel::new().child("Team members"))
                                .children(MEMBERS.iter().map(|member| {
                                    SelectItem::new()
                                        .key(member.value)
                                        .value(member.value)
                                        .label(member.name)
                                        .child(MemberName::new(member))
                                })),
                        ),
                    ),
            )
    }
}
