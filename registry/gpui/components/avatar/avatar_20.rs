use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

#[derive(Clone)]
struct Member {
    name: &'static str,
}

const MEMBERS: [Member; 7] = [
    Member {
        name: "Jordan Hayes",
    },
    Member { name: "Anna Novak" },
    Member {
        name: "Lina Haddad",
    },
    Member { name: "Ama Mensah" },
    Member {
        name: "Tomás Rivera",
    },
    Member { name: "Mei Lin" },
    Member {
        name: "Kofi Boateng",
    },
];

const VISIBLE: i32 = 4;

pub struct Avatar20 {
    key: Key,
}

component!(Avatar20);
ndekoui_gpui::default_new!(Avatar20);

#[allow(dead_code)]
impl Avatar20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Avatar20 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let hidden = MEMBERS.len() as i32 - VISIBLE;
        div()
            .look(
                Look::new()
                    .flex()
                    .children_look(|look| look.not_first(|look| look.ml_neg_3()))
                    .from_child(5, |look| look.not_last(|look| look.hidden())),
            )
            .children(MEMBERS.iter().map(|member| {
                Avatar::new()
                    .key(member.name)
                    .look(Look::new().ring(px(2.0), theme().card).size_10())
                    .seed(member.name)
                    .role(Role::Image)
                    .aria_label(member.name)
            }))
            .when(hidden > 0, |parent| {
                parent.child(
                    Button::new()
                        .look(
                            Look::new()
                                .bg(theme().muted)
                                .text_color(theme().muted_foreground)
                                .ring(px(2.0), theme().card)
                                .size_10()
                                .text_xs()
                                .line_height(rems(1.0))
                                .hover(|look| {
                                    look.bg(theme().muted).text_color(theme().foreground)
                                }),
                        )
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::IconLg)
                        .aria_label(format!("Show {hidden} more members"))
                        .child(format!("+{hidden}")),
                )
            })
    }
}
