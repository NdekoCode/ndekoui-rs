use ndekoui_gpui::css::css_color;
use ndekoui_gpui::prelude::*;

fn count_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .bg(theme().foreground.opacity(0.06))
        .flex()
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn count_full_look() -> Look {
    Look::new()
        .bg(theme().warning.opacity(0.1))
        .text_color(theme().warning_foreground)
}

fn count_text_of(count: usize, limit: Option<usize>) -> String {
    let Some(limit) = limit else {
        return count.to_string();
    };
    format!("{count} of {limit}")
}

fn fullness_of(count: usize, limit: Option<usize>) -> Look {
    let is_full = limit.is_some_and(|limit| count >= limit);
    if is_full {
        return count_full_look();
    }
    Look::new()
}

pub struct LaneHead {
    key: Key,
    title: String,
    color: String,
    count: usize,
    limit: Option<usize>,
    children: Vec<AnyElement>,
}

component!(LaneHead);
ndekoui_gpui::default_new!(LaneHead);

#[allow(dead_code)]
impl LaneHead {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            color: String::new(),
            count: 0,
            limit: None,
            children: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = color.into();
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }
}

impl ParentElement for LaneHead {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for LaneHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            color,
            count,
            limit,
            children,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .h_7()
                    .min_w_0()
                    .items_center()
                    .gap_2()
                    .pl_1(),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().bg(css_color(&color)),
                        Look::new().size_2().flex_shrink_0().rounded_full(),
                    ]))
                    .data("aria-hidden", true),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .truncate()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(cn([count_look(), fullness_of(count, limit)]))
                    .child(count_text_of(count, limit)),
            )
            .child(
                div()
                    .look(Look::new().ml_auto().flex().flex_shrink_0().items_center())
                    .children(children),
            )
    }
}
