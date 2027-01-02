use ndekoui_gpui::prelude::*;

use crate::components::ui::company_mark::CompanyMark;

pub fn switch_trigger_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .h_12()
        .w_full()
        .min_w_0()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .text_left()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.02)))
        .focus_visible(|look| look.ring(px(2.0), theme().ring))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.03))
        })
}

pub fn switch_chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .flex_shrink_0()
}

pub fn count_text(count: u32, one: &str, many: &str) -> String {
    if count == 1 {
        return format!("1 {one}");
    }
    format!("{count} {many}")
}

pub struct WorkspaceFace {
    key: Key,
    name: String,
    hint: String,
}

component!(WorkspaceFace);
ndekoui_gpui::default_new!(WorkspaceFace);

#[allow(dead_code)]
impl WorkspaceFace {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            hint: String::new(),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }
}

impl RenderOnce for WorkspaceFace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, hint, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .flex_1()
                    .items_center()
                    .gap_2p5(),
            )
            .child(
                CompanyMark::new()
                    .look(Look::new().size_7().rounded(theme().radius_md))
                    .seed(name.clone()),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(hint),
                    ),
            )
            .into_any_element()
    }
}
