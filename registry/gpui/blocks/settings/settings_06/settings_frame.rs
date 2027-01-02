use gpui::Empty;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

pub fn surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

pub struct SettingsFrame {
    key: Key,
    probes: Vec<AnyElement>,
    title: &'static str,
    line: String,
    aside: AnyElement,
    children: Vec<AnyElement>,
}

component!(SettingsFrame);
ndekoui_gpui::default_new!(SettingsFrame);

#[allow(dead_code)]
impl SettingsFrame {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            probes: Vec::new(),
            title: "",
            line: String::new(),
            aside: Empty.into_any_element(),
            children: Vec::new(),
        }
    }

    /// What measures or watches the element for its caller.
    pub fn probe(mut self, probe: impl IntoElement) -> Self {
        self.probes.push(probe.into_any_element());
        self
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }

    pub fn aside(mut self, aside: impl IntoElement) -> Self {
        self.aside = aside.into_any_element();
        self
    }
}

impl ParentElement for SettingsFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsFrame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            probes,
            title,
            line,
            aside,
            children,
            ..
        } = self;

        html::tag()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(vh(100.0))
                    .w_full(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(48.0))
                            .flex_col()
                            .gap_8()
                            .px_4()
                            .py_8()
                            .at_container(px(672.0), |look| look.px_6().py_10()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_start()
                                    .gap_x_3()
                                    .gap_y_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_1()
                                            .flex_basis(rems(16.0))
                                            .flex_col()
                                            .gap_1(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance()
                                                    .at_container(px(576.0), |look| {
                                                        look.text_3xl().line_height(rems(2.25))
                                                    }),
                                            )
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(line),
                                    ),
                            )
                            .child(aside),
                    )
                    .children(children),
            )
            .children(probes)
    }
}

pub struct SettingsSection {
    key: Key,
    title: &'static str,
    line: AnyElement,
    children: Vec<AnyElement>,
}

component!(SettingsSection);
ndekoui_gpui::default_new!(SettingsSection);

#[allow(dead_code)]
impl SettingsSection {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            line: Empty.into_any_element(),
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: impl IntoElement) -> Self {
        self.line = line.into_any_element();
        self
    }
}

impl ParentElement for SettingsSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            line,
            children,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_end()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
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
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(line),
                            ),
                    ),
            )
            .children(children)
    }
}
