use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

fn chip_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .py_2()
        .pr_2()
        .pl_3()
}

pub struct AccountChip {
    key: Key,
    name: String,
    email: String,
    children: Vec<AnyElement>,
}

component!(AccountChip);
ndekoui_gpui::default_new!(AccountChip);

#[allow(dead_code)]
impl AccountChip {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            email: String::new(),
            children: Vec::new(),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = email.into();
        self
    }
}

impl ParentElement for AccountChip {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AccountChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            email,
            children,
            ..
        } = self;

        div()
            .look(chip_look())
            .child(Avatar::new().seed(email.clone()))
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
                            .child(name),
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
                            .child(email),
                    ),
            )
            .children(children)
    }
}
