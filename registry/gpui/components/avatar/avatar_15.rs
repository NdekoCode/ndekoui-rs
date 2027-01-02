use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

#[derive(Clone)]
struct Member {
    name: &'static str,
}

const MEMBERS: [Member; 4] = [
    Member {
        name: "Jordan Hayes",
    },
    Member { name: "Anna Novak" },
    Member {
        name: "Lina Haddad",
    },
    Member { name: "Ama Mensah" },
];

const VISIBLE: i32 = 4;

pub struct Avatar15 {
    key: Key,
}

component!(Avatar15);
ndekoui_gpui::default_new!(Avatar15);

#[allow(dead_code)]
impl Avatar15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Avatar15 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let hidden = MEMBERS.len() as i32 - VISIBLE;
        div()
            .look(
                Look::new()
                    .flex()
                    .children_look(|look| look.not_first(|look| look.ml(rems(-0.675))))
                    .from_child(5, |look| look.not_last(|look| look.hidden())),
            )
            .children(MEMBERS.iter().map(|member| {
                Avatar::new()
                    .key(member.name)
                    .look(Look::new().ring(px(2.0), theme().card).size_9())
                    .seed(member.name)
                    .role(Role::Image)
                    .aria_label(member.name)
            }))
            .when(hidden > 0, |parent| {
                parent.child(
                    Avatar::new()
                        .look(
                            Look::new()
                                .ring(px(2.0), theme().card)
                                .h_9()
                                .w_auto()
                                .min_w_9()
                                .px_1()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .role(Role::Image)
                        .aria_label(format!("{hidden} more members"))
                        .child(format!("+{hidden}")),
                )
            })
    }
}
