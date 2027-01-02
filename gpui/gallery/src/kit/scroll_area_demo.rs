use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::scroll_area::ScrollArea;

const MEMBERS: [(&str, &str); 12] = [
    ("Lena Fischer", "Admin"),
    ("Omar Haddad", "Member"),
    ("Priya Nair", "Member"),
    ("Tomás Ortega", "Member"),
    ("Mei Chen", "Admin"),
    ("Jonas Weber", "Guest"),
    ("Amara Okafor", "Member"),
    ("Lucas Moreau", "Member"),
    ("Sofia Rossi", "Guest"),
    ("Daniel Kim", "Member"),
    ("Hana Sato", "Member"),
    ("Yusuf Demir", "Guest"),
];

pub struct ScrollAreaDemo {
    key: Key,
}

component!(ScrollAreaDemo);
ndekoui_gpui::default_new!(ScrollAreaDemo);

#[allow(dead_code)]
impl ScrollAreaDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ScrollAreaDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ScrollArea::new()
            .look(
                Look::new()
                    .ring(theme().hairline, theme().border)
                    .h_48()
                    .w_full()
                    .max_w_80()
                    .rounded(theme().radius_lg),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().p_2().text_size(px(13.0)))
                    .role(Role::List)
                    .children(MEMBERS.into_iter().map(|(name, role)| {
                        div()
                            .id(name)
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .px_1()
                                    .py_1p5(),
                            )
                            .child(name)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(role),
                            )
                    })),
            )
    }
}
