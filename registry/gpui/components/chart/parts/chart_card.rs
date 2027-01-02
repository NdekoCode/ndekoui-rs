use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .container()
        .relative()
        .flex()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub struct ChartCard {
    key: Key,
    title: String,
    note: Option<String>,
    summary: String,
    actions: Option<AnyElement>,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(ChartCard);
ndekoui_gpui::default_new!(ChartCard);

#[allow(dead_code)]
impl ChartCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            note: None,
            summary: String::new(),
            actions: None,
            look: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = summary.into();
        self
    }

    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for ChartCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ChartCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            note,
            summary,
            actions,
            look,
            children,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([card_look(), caller_looks]);
        div()
            .look(looks)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_7()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .balance(),
                                    )
                                    .child(title),
                            )
                            .when_some(note, |parent, note| {
                                parent.child(
                                    Badge::new().variant(BadgeVariant::Secondary).child(note),
                                )
                            }),
                    )
                    .children(actions),
            )
            .children(children)
            .child(div().look(Look::new().sr_only()).child(summary))
    }
}
