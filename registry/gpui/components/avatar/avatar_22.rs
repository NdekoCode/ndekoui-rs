use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};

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

pub struct Avatar22 {
    key: Key,
}

component!(Avatar22);
ndekoui_gpui::default_new!(Avatar22);

#[allow(dead_code)]
impl Avatar22 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Avatar22 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let hidden = MEMBERS.len() as i32 - VISIBLE;
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .items_center()
                    .rounded_full()
                    .p_1()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .children_look(|look| look.not_first(|look| look.ml_neg_3()))
                            .from_child(5, |look| look.hidden()),
                    )
                    .children(MEMBERS.iter().map(|member| {
                        Avatar::new()
                            .key(member.name)
                            .look(Look::new().ring(px(2.0), theme().card).size_10())
                            .seed(member.name)
                            .role(Role::Image)
                            .aria_label(member.name)
                    })),
            )
            .when(hidden > 0, |parent| {
                parent.child(
                    Button::new()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .rounded_full()
                                .px_3()
                                .text_xs()
                                .line_height(rems(1.0))
                                .hover(|look| {
                                    look.text_color(theme().foreground).bg(transparent_black())
                                }),
                        )
                        .variant(ButtonVariant::Ghost)
                        .aria_label(format!("Show {hidden} more members"))
                        .child(format!("+{hidden}")),
                )
            })
    }
}
