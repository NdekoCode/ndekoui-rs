use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

#[derive(Clone)]
struct Member {
    value: &'static str,
    name: &'static str,
    handle: &'static str,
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
        handle: "@jennycodes",
    },
    Member {
        value: "paul",
        name: "Paul Smith",
        handle: "@paulsmith",
    },
    Member {
        value: "luna",
        name: "Luna Wyen",
        handle: "@wyen.luna",
    },
];

fn draw_member_label(value: String) -> AnyElement {
    let found = MEMBERS.iter().find(|member| member.value == value);
    let Some(member) = found else {
        return value.into_any_element();
    };
    MemberPortrait::new(member).into_any_element()
}

struct MemberPortrait {
    key: Key,
    member: &'static Member,
}

component!(MemberPortrait);

impl MemberPortrait {
    #[track_caller]
    pub fn new(member: &'static Member) -> Self {
        Self {
            key: Key::here(),
            member,
        }
    }
}

impl RenderOnce for MemberPortrait {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { member, .. } = self;

        div()
            .look(Look::new().flex().min_w_0().items_center().gap_2p5())
            .child(Avatar::new().data("aria-hidden", true).seed(member.name))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                            .child(member.name),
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
                            .child(member.handle),
                    ),
            )
    }
}

pub struct Select40 {
    key: Key,
}

component!(Select40);
ndekoui_gpui::default_new!(Select40);

#[allow(dead_code)]
impl Select40 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select40 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Reviewer"))
            .child(
                Select::new()
                    .label_view(Callback::new(draw_member_label))
                    .default_value("jenny")
                    .child(
                        SelectTrigger::new()
                            .look(Look::new().h_auto().py_1p5().pl_1p5())
                            .child(SelectValue::new().placeholder("Pick a reviewer")),
                    )
                    .child(SelectContent::new().children(MEMBERS.iter().map(|member| {
                        SelectItem::new()
                            .key(member.value)
                            .look(Look::new().h_auto().py_1p5())
                            .value(member.value)
                            .label(member.name)
                            .child(MemberPortrait::new(member))
                    }))),
            )
    }
}
