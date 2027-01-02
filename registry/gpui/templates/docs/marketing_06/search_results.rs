use gpui::{ClickEvent, Empty, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::focus_ring;
use crate::components::lib::words::noun_of;

use super::search::{MarkedPart, SearchResult, marked_parts_of, search_of, words_of};

fn mark_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.15))
        .text_color(theme().foreground)
        .rounded(px(3.0))
}

fn clear_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .rounded(theme().radius_sm)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
}

fn result_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 100, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn part_of(part: MarkedPart) -> AnyElement {
    if part.is_match {
        return div()
            .look(mark_look())
            .child(part.text.clone())
            .into_any_element();
    }
    SharedString::from(part.text.clone()).into_any_element()
}

struct Marked {
    key: Key,
    text: String,
    words: Vec<String>,
}

roots!(Marked);

impl Marked {
    #[track_caller]
    pub fn new(words: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            words,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderRoots for Marked {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { text, words, .. } = self;

        let parts = marked_parts_of(&text, &words);
        Roots::new().children(parts.into_iter().map(|part| part_of(part)))
    }
}

fn href_of(result: &SearchResult) -> String {
    let entry = &result.entry;
    let page_id = entry.page_id.id();
    let Some(heading_id) = entry.heading_id else {
        return format!("#{page_id}");
    };
    format!("#{page_id}-{heading_id}")
}

fn result_row_of(
    window: &mut Window,
    cx: &mut App,
    index: usize,
    result: SearchResult,
    words: &[String],
    pressed: Option<&'static str>,
    on_open: EventHandler<SearchResult>,
) -> AnyElement {
    let href = href_of(&result);
    let control = format!("result-{index}");
    let is_pressed = pressed == Some(control.as_str());
    let pressed_look = pressed_quiet_of(is_pressed);
    let look = cn([result_look(), focus_ring(), pressed_look]);
    let title = result.entry.title.to_string();
    let crumb = result.entry.crumb.clone();
    let snippet = result.snippet.clone();
    let title_words = words.to_vec();
    let snippet_words = words.to_vec();
    let open = move |_: ClickEvent| {
        prevent_default();
        on_open.call(result.clone());
    };
    div()
        .id(href.clone())
        .child(
            html::anchor()
                .look(look)
                .href(href.clone())
                .on_click(open)
                .child(
                    html::sentence()
                        .look(
                            Look::new()
                                .text_size(px(13.0))
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .children(Marked::new(title_words).text(title).roots(window, cx)),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(crumb),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.25)),
                        )
                        .children(Marked::new(snippet_words).text(snippet).roots(window, cx)),
                ),
        )
        .into_any_element()
}

pub struct SearchResults {
    key: Key,
    query: String,
    pressed: Option<&'static str>,
    on_open: EventHandler<SearchResult>,
    on_clear: EventHandler<()>,
}

component!(SearchResults);
ndekoui_gpui::default_new!(SearchResults);

#[allow(dead_code)]
impl SearchResults {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            query: String::new(),
            pressed: None,
            on_open: Callback::new(|_| {}),
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(SearchResult) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for SearchResults {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            query,
            pressed,
            on_open,
            on_clear,
            ..
        } = self;

        let words = words_of(&query);
        let results = search_of(&query);
        let has_results = !results.is_empty();
        let has_words = !words.is_empty();
        let count = results.len();
        let noun = noun_of(count, "result", None);
        if !has_words {
            return Empty.into_any_element();
        }
        if !has_results {
            let typed = query.trim();
            let look = cn([clear_look(), focus_ring()]);
            return div()
                .look(Look::new().flex().flex_col().items_start().gap_2())
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(13.0)),
                        )
                        .child(format!("No page holds “{typed}”.")),
                )
                .child(
                    html::button()
                        .look(look)
                        .on_click(move |_| on_clear.call(()))
                        .child("Clear the search"),
                )
                .into_any_element();
        }
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_baseline()
                            .gap_1()
                            .px_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(MotionNumber::new().value(count as f64))
                    .child(noun),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Search results")
                    .children(results.into_iter().enumerate().map(|(index, result)| {
                        result_row_of(window, cx, index, result, &words, pressed, on_open.clone())
                    })),
            )
            .into_any_element()
    }
}
