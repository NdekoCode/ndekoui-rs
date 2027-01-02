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
        .using(|look, vars| look.gap(vars.cqw(3.0)).pt(vars.cqw(8.0)))
        .transition(Moves::COLORS, 200, Curve::Default)
        .select_none()
}

pub struct AndroidLockScreen {
    key: Key,
    tone: LockScreenTone,
}

component!(AndroidLockScreen);

#[allow(dead_code)]
impl AndroidLockScreen {
    #[track_caller]
    pub fn new(tone: LockScreenTone) -> Self {
        Self {
            key: Key::here(),
            tone,
        }
    }
}

impl RenderOnce for AndroidLockScreen {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tone, .. } = self;

        let looks = cn([screen_look(), tone.look()]);

        div()
            .look(looks)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .items_center()
                            .using(|look, vars| look.text_size(vars.cqw(27.0)))
                            .line_height(relative(0.92))
                            .font_weight(FontWeight::SEMIBOLD)
                            .tabular(),
                    )
                    .child(div().child("09"))
                    .child(div().child("41")),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .using(|look, vars| look.text_size(vars.cqw(4.0)))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Thu 5 Nov"),
            )
    }
}
