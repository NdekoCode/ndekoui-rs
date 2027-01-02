use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .min_w_0()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

#[allow(dead_code)]
pub struct Panel {
    key: Key,
    panel: &'static str,
    title: &'static str,
    meta: Option<AnyElement>,
    wash: Option<AnyElement>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Panel);
ndekoui_gpui::default_new!(Panel);

#[allow(dead_code)]
impl Panel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            panel: "",
            title: "",
            meta: None,
            wash: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn panel(mut self, panel: &'static str) -> Self {
        self.panel = panel;
        self
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn meta(mut self, meta: impl IntoElement) -> Self {
        self.meta = Some(meta.into_any_element());
        self
    }

    pub fn wash(mut self, wash: impl IntoElement) -> Self {
        self.wash = Some(wash.into_any_element());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Panel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Panel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            panel,
            title,
            meta,
            wash,
            look,
            children,
            ..
        } = self;

        let section_look = cn([panel_look(), look]);
        html::tag()
            .look(section_look)
            .data(format!("panel={panel}"), true)
            .children(wash)
            .child(
                div()
                    .look(Look::new().flex().min_h_6().items_center().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title),
                    )
                    .children(meta),
            )
            .children(children)
    }
}
