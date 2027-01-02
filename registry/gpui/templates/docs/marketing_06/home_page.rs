use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::fade_presence;
use crate::components::lib::recipes::{ControlSize, focus_ring};
use crate::components::ui::animated_size::AnimatedSize;

use super::data::{CATEGORIES, Category, PRODUCT, SAMPLE_NOTE, SUGGESTIONS};
use super::pages::{PageId, page_of};
use super::search::{SearchResult, words_of};
use super::search_field::SearchField;
use super::search_results::SearchResults;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .group("group")
        .flex()
        .h_full()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.02)))
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn suggestion_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .cursor_pointer()
        .rounded_full()
        .px_3()
        .py_1()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.08)))
        .active(|look| look.scale(0.97))
}

fn category_card_of(category: &'static Category, on_open_page: EventHandler<PageId>) -> AnyElement {
    let page = page_of(category.page_id);
    let href = format!("#{}", category.page_id.id());
    let look = cn([card_look(), focus_ring()]);
    let icon = category.icon;
    let open = {
        let category = category;
        move |_: ClickEvent| {
            prevent_default();
            on_open_page.call(category.page_id);
        }
    };
    div()
        .id(category.title)
        .child(
            html::anchor()
                .look(look)
                .href(href)
                .on_click(open)
                .child(
                    div()
                        .look(Look::new().flex().items_center().gap_2p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .keycap_3d()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .size_7()
                                        .flex_shrink_0()
                                        .items_center()
                                        .justify_center()
                                        .rounded(theme().radius_md),
                                )
                                .child(icon.draw().look(Look::new().size_4()).into_any_element()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(category.title),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(13.0))
                                .line_height(rems(1.25)),
                        )
                        .child(category.text),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().primary_ink)
                                .mt_auto()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .text_xs()
                                .line_height(rems(1.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(page.title)
                        .child(
                            ArrowRightIcon::new().look(
                                Look::new()
                                    .size_3p5()
                                    .transition(Moves::MOVE, 150, Curve::Default)
                                    .group_hover("group", |look| look.translate_x(rems(0.125))),
                            ),
                        ),
                ),
        )
        .into_any_element()
}

fn suggestion_of(suggestion: &'static str, on_pick: EventHandler<String>) -> AnyElement {
    let look = cn([suggestion_look(), focus_ring()]);
    let pick = {
        let suggestion = suggestion;
        move |_: ClickEvent| on_pick.call(suggestion.to_string())
    };
    html::button()
        .key(suggestion)
        .look(look)
        .on_click(pick)
        .child(suggestion)
        .into_any_element()
}

struct Suggestions {
    key: Key,
    on_pick: EventHandler<String>,
}

component!(Suggestions);

impl Suggestions {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(String) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for Suggestions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_pick, .. } = self;

        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Try"),
            )
            .children(
                SUGGESTIONS
                    .iter()
                    .map(|&suggestion| suggestion_of(suggestion, on_pick.clone())),
            )
    }
}

struct SearchSwap {
    key: Key,
    is_searching: bool,
    presence: PresenceRow,
    query: String,
    pressed: Option<&'static str>,
    on_search: EventHandler<String>,
    on_open_result: EventHandler<SearchResult>,
}

component!(SearchSwap);

impl SearchSwap {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            is_searching: false,
            presence,
            query: String::new(),
            pressed: None,
            on_search: Callback::new(|_| {}),
            on_open_result: Callback::new(|_| {}),
        }
    }

    pub fn is_searching(mut self, is_searching: bool) -> Self {
        self.is_searching = is_searching;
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

    pub fn on_open_result(mut self, on_open_result: impl Fn(SearchResult) + 'static) -> Self {
        self.on_open_result = Callback::new(on_open_result);
        self
    }
}

impl RenderOnce for SearchSwap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_searching,
            presence,
            query,
            pressed,
            on_search,
            on_open_result,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        div()
            .look(presence.look())
            .when(is_searching, |parent| {
                parent.child(
                    SearchResults::new()
                        .query(query)
                        .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                        .on_open(move |event| on_open_result.call(event))
                        .on_clear({
                            let on_search = on_search.clone();
                            move |()| on_search.call(String::new())
                        }),
                )
            })
            .when(!is_searching, |parent| {
                parent.child(Suggestions::new().on_pick(move |event| on_search.call(event)))
            })
            .carried(presence)
    }
}

pub struct HomePage {
    key: Key,
    search_id: String,
    query: String,
    pressed: Option<&'static str>,
    on_search: EventHandler<String>,
    on_enter: EventHandler<()>,
    on_open_result: EventHandler<SearchResult>,
    on_open_page: EventHandler<PageId>,
}

component!(HomePage);
ndekoui_gpui::default_new!(HomePage);

#[allow(dead_code)]
impl HomePage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            search_id: String::new(),
            query: String::new(),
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

impl RenderOnce for HomePage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            search_id,
            query,
            pressed,
            on_search,
            on_enter,
            on_open_result,
            on_open_page,
            ..
        } = self;

        let words = words_of(&query);
        let is_searching = !words.is_empty();
        let shown = (is_searching, query.clone());
        let swap = use_presence_list(
            window,
            cx,
            &[shown],
            |row: &(bool, String)| row.0,
            PresenceMode::Wait,
        );
        let rows = swap.rows();
        div()
            .look(
                Look::new()
                    .mx_auto()
                    .flex()
                    .w_full()
                    .max_w(rems(56.0))
                    .flex_col()
                    .gap_10()
                    .px_4()
                    .py_12()
                    .at_container(px(672.0), |look| look.px_8().py_16()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .text_center(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_3xl()
                                    .line_height(rems(2.25))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance()
                                    .at_container(px(672.0), |look| {
                                        look.text_size(rems(2.25)).line_height(rems(2.5))
                                    }),
                            )
                            .child(PRODUCT.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .max_w(rems(28.0))
                                    .text_base()
                                    .line_height(rems(1.5)),
                            )
                            .child(PRODUCT.lead),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(36.0))
                            .flex_col()
                            .gap_3(),
                    )
                    .child(
                        SearchField::new()
                            .id(search_id)
                            .value(query.clone())
                            .label("Search the docs")
                            .placeholder("Search every page")
                            .size(ControlSize::Lg)
                            .on_change({
                                let on_search = on_search.clone();
                                move |event| on_search.call(event)
                            })
                            .on_enter(move |event| on_enter.call(event)),
                    )
                    .child(AnimatedSize::new().children(rows.into_iter().map(|row| {
                        SearchSwap::new(row.presence)
                            .key(row.key.to_string())
                            .is_searching(row.item.0)
                            .query(row.item.1.clone())
                            .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                            .on_search({
                                let on_search = on_search.clone();
                                move |event| on_search.call(event)
                            })
                            .on_open_result({
                                let on_open_result = on_open_result.clone();
                                move |event| on_open_result.call(event)
                            })
                    }))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_3()
                            .at_container(px(672.0), |look| look.grid_cols(3)),
                    )
                    .role(Role::List)
                    .children(
                        CATEGORIES
                            .iter()
                            .map(|category| category_card_of(category, on_open_page.clone())),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_center()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(SAMPLE_NOTE),
            )
    }
}
