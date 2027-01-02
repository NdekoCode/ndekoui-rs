use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockScreenTone {
    Light,
    Dark,
}

impl LockScreenTone {
    fn look(self) -> Look {
        match self {
            Self::Light => Look::new().text_color(white()),
            Self::Dark => Look::new().text_color(black().opacity(0.75)),
        }
    }
}

fn screen_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .items_center()
        .using(|look, vars| look.pt(vars.cqw(3.0)))
        .transition(Moves::COLORS, 200, Curve::Default)
        .select_none()
}

pub struct IphoneLockScreen {
    key: Key,
    tone: LockScreenTone,
}

component!(IphoneLockScreen);

#[allow(dead_code)]
impl IphoneLockScreen {
    #[track_caller]
    pub fn new(tone: LockScreenTone) -> Self {
        Self {
            key: Key::here(),
            tone,
        }
    }
}

impl RenderOnce for IphoneLockScreen {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tone, .. } = self;

        let looks = cn([screen_look(), tone.look()]);

        div()
            .look(looks)
            .child(
                div()
                    .look(
                        Look::new()
                            .using(|look, vars| look.text_size(vars.cqw(4.6)))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child("Thursday 5 November"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .using(|look, vars| look.text_size(vars.cqw(22.0)))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .tabular(),
                    )
                    .child("9:41"),
            )
    }
}
