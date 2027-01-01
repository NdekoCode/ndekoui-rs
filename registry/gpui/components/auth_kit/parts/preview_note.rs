use ndekoui_gpui::prelude::*;

fn note_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .text_color(theme().muted_foreground)
        .rounded(theme().radius_lg)
        .px_3()
        .py_2()
        .text_xs()
        .line_height(rems(1.0))
}

pub struct PreviewNote {
    key: Key,
    text: String,
    secret: Option<String>,
}

component!(PreviewNote);
ndekoui_gpui::default_new!(PreviewNote);

#[allow(dead_code)]
impl PreviewNote {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            secret: None,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn secret(mut self, secret: impl Into<String>) -> Self {
        self.secret = Some(secret.into());
        self
    }
}

impl RenderOnce for PreviewNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, secret, .. } = self;

        div()
            .look(note_look())
            .child(text)
            .when_some(secret, |parent, secret| {
                parent.child(" ").child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().foreground)
                                .font_weight(FontWeight::MEDIUM)
                                .whitespace_nowrap()
                                .tabular(),
                        )
                        .child(secret),
                )
            })
    }
}
