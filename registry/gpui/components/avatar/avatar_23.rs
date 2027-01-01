use gpui::Role;
use ndekoui_gpui::html;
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

const NAMED: i32 = 2;

pub struct Avatar23 {
    key: Key,
}

component!(Avatar23);
ndekoui_gpui::default_new!(Avatar23);

#[allow(dead_code)]
impl Avatar23 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Avatar23 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let others = MEMBERS.len() as i32 - NAMED;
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
                            .children_look(|look| look.not_first(|look| look.ml_neg_1p5()))
                            .from_child(5, |look| look.hidden()),
                    )
                    .children(MEMBERS.iter().map(|member| {
                        Avatar::new()
                            .key(member.name)
                            .look(Look::new().ring(px(1.0), theme().card).size_5())
                            .seed(member.name)
                            .role(Role::Image)
                            .aria_label(member.name)
                    })),
            )
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Jordan, Anna"),
                    )
                    .child(" and")
                    .child(" ")
                    .child(format!("{others} others joined this week")),
            )
    }
}
