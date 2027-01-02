use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::prelude::*;

fn code_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .rounded(px(5.0))
        .px_1p5()
        .py_0p5()
        .font_family(MONO)
        .using(|look, vars| look.text_size(vars.em(0.85)))
}

fn piece_of(index: usize, piece: &'static str) -> AnyElement {
    let is_code = index % 2 == 1;
    if is_code {
        return div()
            .id(index)
            .look(cn([Look::new().font_family(MONO), code_look()]))
            .child(piece)
            .into_any_element();
    }
    piece.into_any_element()
}

pub struct InlineText {
    key: Key,
    text: &'static str,
}

roots!(InlineText);
ndekoui_gpui::default_new!(InlineText);

#[allow(dead_code)]
impl InlineText {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: "",
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }
}

impl RenderRoots for InlineText {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { text, .. } = self;

        let pieces = text.split('`').enumerate();
        Roots::new().children(pieces.map(|(index, piece)| piece_of(index, piece)))
    }
}
