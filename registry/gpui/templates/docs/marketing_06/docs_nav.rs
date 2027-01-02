use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;

use super::pages::{DocPage, PAGES, PageId};
use super::search::{SearchResult, words_of};
use super::search_field::SearchField;
use super::search_results::SearchResults;

fn link_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .block()
        .rounded(theme().radius_md)
        .px_2()
        .py_1p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 100, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .text_color(theme().foreground)
        })
}

fn current_link_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .text_color(theme().foreground)
}

fn current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

fn current_look_of(is_current: bool) -> Look {
    if is_current {
        return current_link_look();
    }
    Look::new()
}

fn page_link_of(
    page: &'static DocPage,
    page_id: PageId,
    on_open_page: EventHandler<PageId>,
) -> AnyElement {
    let is_current = page.id == page_id;
    let current_look = current_look_of(is_current);
    let look = cn([link_look(), current_look, focus_ring()]);
    let href = format!("#{}", page.id.id());
    let open = {
        let page = page;
        move |_: ClickEvent| {
            prevent_default();
            on_open_page.call(page.id);
        }
    };
    div()
        .id(href.clone())
        .look(Look::new().flex().flex_col().gap_1())
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .px_2()
                        .text_xs()
                        .line_height(rems(1.0))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(page.category),
        )
        .child(
            html::anchor()
                .look(look)
                .href(href.clone())
                .when_some(current_of(is_current), |parent, text| {
                    parent.aria_current(text)
                })
                .on_click(open)
                .child(page.title),
        )
        .into_any_element()
}

pub struct DocsNav {
    key: Key,
    search_id: String,
    query: String,
    page_id: PageId,
    pressed: Option<&'static str>,
    on_search: EventHandler<String>,
    on_enter: EventHandler<()>,
    on_open_result: EventHandler<SearchResult>,
    on_open_page: EventHandler<PageId>,
}

component!(DocsNav);

#[allow(dead_code)]
impl DocsNav {
    #[track_caller]
    pub fn new(page_id: PageId) -> Self {
        Self {
            key: Key::here(),
            search_id: String::new(),
            query: String::new(),
            page_id,
            pressed: None,
            on_search: Callback::new(|_| {}),
            on_enter: Callback::new(|_| {}),
            on_open_result: Callback::new(|_| {}),
            on_open_page: Callback::new(|_| {}),
        }
    }

    pub fn search_id(mut self, search_id: impl Into<String>) -> Self {
        self.search_id = search_id.into();
        self
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_search(mut self, on_search: impl Fn(String) + 'static) -> Self {
        self.on_search = Callback::new(on_search);
        self
    }

    pub fn on_enter(mut self, on_enter: impl Fn(()) + 'static) -> Self {
        self.on_enter = Callback::new(on_enter);
        self
    }

    pub fn on_open_result(mut self, on_open_result: impl Fn(SearchResult) + 'static) -> Self {
        self.on_open_result = Callback::new(on_open_result);
        self
    }

    pub fn on_open_page(mut self, on_open_page: impl Fn(PageId) + 'static) -> Self {
        self.on_open_page = Callback::new(on_open_page);
        self
    }
}

impl RenderOnce for DocsNav {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            search_id,
            query,
            page_id,
            pressed,
            on_search,
            on_enter,
            on_open_result,
            on_open_page,
            ..
        } = self;

        let words = words_of(&query);
        let is_searching = !words.is_empty();
        div()
            .look(Look::new().flex().flex_col().gap_5())
            .role(Role::Navigation)
            .aria_label("Documentation")
            .child(
                SearchField::new()
                    .id(search_id)
                    .value(query.clone())
                    .label("Search the docs")
                    .placeholder("Search the docs")
                    .on_change({
                        let on_search = on_search.clone();
                        move |event| on_search.call(event)
                    })
                    .on_enter(move |event| on_enter.call(event)),
            )
            .when(is_searching, |parent| {
                parent.child(
                    SearchResults::new()
                        .query(query.clone())
                        .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                        .on_open(move |event| on_open_result.call(event))
                        .on_clear(move |()| on_search.call(String::new())),
                )
            })
            .when(!is_searching, |parent| {
                parent.children(
                    PAGES
                        .iter()
                        .map(|page| page_link_of(page, page_id, on_open_page.clone())),
                )
            })
    }
}
