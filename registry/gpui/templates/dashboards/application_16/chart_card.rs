use gpui::Empty;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .container_named("card")
        .flex()
        .h_full()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

pub struct ChartCard {
    key: Key,
    title: &'static str,
    description: AnyElement,
    section: Option<&'static str>,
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
            title: "",
            description: Empty.into_any_element(),
            section: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = description.into_any_element();
        self
    }

    pub fn section(mut self, section: &'static str) -> Self {
        self.section = Some(section);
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
            description,
            section,
            children,
            ..
        } = self;

        html::tag()
            .look(card_look())
            .when_some(section, |card, section| {
                card.data(format!("section={section}"), true)
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col().line_height(relative(1.25)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title),
                    )
                    .child(description),
            )
            .children(children)
    }
}
