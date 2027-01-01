use ndekoui_gpui::prelude::*;

pub struct TodayMark {
    key: Key,
    ratio: f64,
    top: f64,
}

component!(TodayMark);
ndekoui_gpui::default_new!(TodayMark);

#[allow(dead_code)]
impl TodayMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            ratio: 0.0,
            top: 0.0,
        }
    }

    pub fn ratio(mut self, ratio: f64) -> Self {
        self.ratio = ratio;
        self
    }

    pub fn top(mut self, top: f64) -> Self {
        self.top = top;
        self
    }
}

impl RenderOnce for TodayMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { ratio, top, .. } = self;

        let left = relative(ratio as f32);
        let dot_top = px(top as f32);
        div()
            .look(cn([
                Look::new()
                    .pointer_events_none()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .w_0(),
                Look::new().left(left),
            ]))
            .data("aria-hidden", true)
            .child(
                div().look(
                    Look::new()
                        .hairline_l()
                        .border_color(theme().foreground.opacity(0.25))
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left_0(),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .absolute()
                            .top_0()
                            .right_1p5()
                            .text_size(px(11.0))
                            .whitespace_nowrap(),
                    )
                    .child("Today"),
            )
            .child(
                div().look(cn([
                    Look::new()
                        .bg(theme().primary)
                        .ring(px(2.0), theme().card)
                        .absolute()
                        .left_0()
                        .size_2()
                        .translate(relative(-0.5), relative(-0.5))
                        .rounded_full(),
                    Look::new().top(dot_top),
                ])),
            )
    }
}
