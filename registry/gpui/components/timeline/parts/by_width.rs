use gpui::Empty;
use ndekoui_gpui::prelude::*;

pub struct ByWidth {
    key: Key,
    narrow: AnyElement,
    wide: AnyElement,
}

component!(ByWidth);
ndekoui_gpui::default_new!(ByWidth);

#[allow(dead_code)]
impl ByWidth {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            narrow: Empty.into_any_element(),
            wide: Empty.into_any_element(),
        }
    }

    pub fn narrow(mut self, narrow: impl IntoElement) -> Self {
        self.narrow = narrow.into_any_element();
        self
    }

    pub fn wide(mut self, wide: impl IntoElement) -> Self {
        self.wide = wide.into_any_element();
        self
    }
}

impl RenderOnce for ByWidth {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { narrow, wide, .. } = self;

        div()
            .look(Look::new().container().w_full())
            .child(
                div()
                    .look(Look::new().at_container(px(576.0), |look| look.hidden()))
                    .child(narrow),
            )
            .child(
                div()
                    .look(Look::new().below_container(px(576.0), |look| look.hidden()))
                    .child(wide),
            )
    }
}
