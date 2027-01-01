use gpui::Empty;
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum BandAlign {
    #[default]
    Center,
    End,
}

fn alignment_of(align: BandAlign) -> Look {
    match align {
        BandAlign::Center => Look::new().justify_center(),
        BandAlign::End => Look::new().justify_end().pb_10(),
    }
}

pub struct DemoBand {
    key: Key,
    probes: Vec<AnyElement>,
    title: &'static str,
    background: AnyElement,
    align: BandAlign,
    children: Vec<AnyElement>,
}

component!(DemoBand);
ndekoui_gpui::default_new!(DemoBand);

impl DemoBand {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            probes: Vec::new(),
            title: "",
            background: Empty.into_any_element(),
            align: Default::default(),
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

    pub fn background(mut self, background: impl IntoElement) -> Self {
        self.background = background.into_any_element();
        self
    }

    pub fn align(mut self, align: BandAlign) -> Self {
        self.align = align;
        self
    }
}

impl ParentElement for DemoBand {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DemoBand {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            probes,
            title,
            background,
            align,
            children,
            ..
        } = self;

        let alignment = alignment_of(align);
        let look = cn([
            Look::new()
                .bg(theme().background)
                .container()
                .relative()
                .flex()
                .h(rems(22.5))
                .w_full()
                .flex_col()
                .items_center()
                .overflow_hidden()
                .rounded(theme().radius_xl),
            alignment,
        ]);
        div()
            .look(look)
            .child(background)
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .max_w(rems(32.0))
                            .flex_col()
                            .items_center()
                            .gap_5()
                            .px_6()
                            .text_center(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance()
                                    .at_container(px(512.0), |look| {
                                        look.text_3xl().line_height(rems(2.25))
                                    }),
                            )
                            .child(title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_center()
                                    .gap_2(),
                            )
                            .children(children),
                    ),
            )
            .children(probes)
    }
}
