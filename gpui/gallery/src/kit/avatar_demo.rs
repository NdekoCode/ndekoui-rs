use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

const TEAM: [&str; 4] = ["Lena Fischer", "Omar Haddad", "Priya Nair", "Tomás Ortega"];

const LEAD: &str = TEAM[0];

pub struct AvatarDemo {
    key: Key,
}

component!(AvatarDemo);
ndekoui_gpui::default_new!(AvatarDemo);

#[allow(dead_code)]
impl AvatarDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AvatarDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().items_center().gap_5())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        Avatar::new()
                            .look(Look::new().size_10())
                            .seed(LEAD)
                            .role(Role::Image)
                            .aria_label(LEAD),
                    )
                    .child(Avatar::new().seed("Maya Chen"))
                    .child(Avatar::new().look(Look::new().size_6()).seed("Jonas Weber")),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .children_look(|look| look.not_first(|look| look.ml_neg_2())),
                    )
                    .children(TEAM.into_iter().map(|person| {
                        Avatar::new()
                            .key(person)
                            .look(Look::new().ring(px(2.0), theme().card))
                            .seed(person)
                            .role(Role::Image)
                            .aria_label(person)
                    })),
            )
    }
}
