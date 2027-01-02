use ndekoui_gpui::prelude::*;

pub struct SampleNote {
    key: Key,
    text: String,
    look: Option<Look>,
}

component!(SampleNote);
ndekoui_gpui::default_new!(SampleNote);

#[allow(dead_code)]
impl SampleNote {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            look: None,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for SampleNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, look, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .text_xs()
                .line_height(rems(1.0)),
            caller_looks,
        ]);
        div().look(looks).child(text)
    }
}
