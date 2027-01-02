use gpui::{Empty, Role};
use ndekoui_gpui::prelude::*;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub struct DashboardCard {
    key: Key,
    title: &'static str,
    meta: AnyElement,
    action: Option<AnyElement>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(DashboardCard);
ndekoui_gpui::default_new!(DashboardCard);

#[allow(dead_code)]
impl DashboardCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            meta: Empty.into_any_element(),
            action: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn meta(mut self, meta: impl IntoElement) -> Self {
        self.meta = meta.into_any_element();
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for DashboardCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DashboardCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            meta,
            action,
            look,
            children,
            ..
        } = self;

        let looks = cn([card_look(), look]);
        div()
            .look(looks)
            .role(Role::Region)
            .aria_label(title)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_7()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_baseline().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex_shrink_0()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(meta),
                            ),
                    )
                    .children(action),
            )
            .child(div().look(Look::new().mt_3()).children(children))
    }
}
