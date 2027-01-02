pub mod data;
pub mod results;
pub mod search;
pub mod session;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon, SearchIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::data::{IndexedPage, POPULAR_SEARCHES, PageType, SITE};
use self::results::{ResultList, option_id_of};
use self::search::{TypeFilter, correction_of, count_of_type, matches_of, words_of};
use self::session::{
    LOOP_AFTER_MS, SearchAction, filter_press_of, initial, page_count_of, page_of_results, reducer,
    resting, results_in, script,
};

#[derive(Clone)]
struct FilterOption {
    filter: TypeFilter,
    value: &'static str,
    label: &'static str,
}

const FILTERS: &[FilterOption] = &[
    FilterOption {
        filter: TypeFilter::All,
        value: "all",
        label: "All",
    },
    FilterOption {
        filter: TypeFilter::Of(PageType::Guide),
        value: "guide",
        label: "Guides",
    },
    FilterOption {
        filter: TypeFilter::Of(PageType::Api),
        value: "api",
        label: "API reference",
    },
    FilterOption {
        filter: TypeFilter::Of(PageType::Changelog),
        value: "changelog",
        label: "Changelog",
    },
    FilterOption {
        filter: TypeFilter::Of(PageType::Community),
        value: "community",
        label: "Community",
    },
];

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn key_motion_look() -> Look {
    Look::new().transition(Moves::MOVE, 150, Curve::Default)
}

fn home_link_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::SEMIBOLD)
}

fn filter_item_look() -> Look {
    Look::new()
        .h_7()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn correction_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .rounded(theme().radius_sm)
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.underline())
}

fn nothing_found_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .rounded(theme().radius_2xl)
        .px_6()
        .py_10()
        .text_center()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn hidden_by_type_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .rounded(theme().radius_2xl)
        .px_6()
        .py_10()
        .text_center()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn field_glyph_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .left_4()
        .top_1_2()
        .size(px(18.0))
        .translate_y(relative(-0.5))
}

fn filter_of(values: &[String]) -> Option<TypeFilter> {
    let value = values.first()?;
    let filter = FILTERS.iter().find(|candidate| candidate.value == value);
    filter.map(|filter| filter.filter)
}

fn value_of(filter: TypeFilter) -> &'static str {
    let found = FILTERS.iter().find(|candidate| candidate.filter == filter);
    found.map(|option| option.value).unwrap_or_default()
}

fn results_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "result";
    }
    "results"
}

fn timing_of(search_ms: f64) -> String {
    if search_ms < 1.0 {
        return "in under 1 ms".to_string();
    }
    let rounded = search_ms.round();
    format!("in {rounded} ms")
}

fn spoken_of(count: usize, has_words: bool) -> String {
    if !has_words {
        return String::new();
    }
    if count == 0 {
        return "No results".to_string();
    }
    let word = results_word_of(count);
    format!("{count} {word}")
}

fn current_page_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

fn page_variant_of(is_current: bool) -> ButtonVariant {
    if is_current {
        return ButtonVariant::Outline;
    }
    ButtonVariant::Ghost
}

fn type_noun_of(filter: TypeFilter) -> &'static str {
    match filter {
        TypeFilter::All => "page",
        TypeFilter::Of(PageType::Guide) => "guide",
        TypeFilter::Of(PageType::Api) => "API reference page",
        TypeFilter::Of(PageType::Changelog) => "changelog entry",
        TypeFilter::Of(PageType::Community) => "community thread",
    }
}

fn hidden_line_of(filter: TypeFilter, query: &str) -> String {
    let noun = type_noun_of(filter);
    let trimmed = query.trim();
    format!("No {noun} matches “{trimmed}”")
}

fn key_look_of(is_pressed: bool) -> Look {
    let pressed_look = pressed_quiet_of(is_pressed);
    cn([key_motion_look(), pressed_look])
}

fn filter_look_of(filter: TypeFilter, pressed: Option<&str>) -> Look {
    let press = filter_press_of(filter);
    let is_pressed = pressed == Some(press);
    let pressed_look = pressed_quiet_of(is_pressed);
    cn([filter_item_look(), pressed_look])
}

fn filter_count_of(matches: &[&'static IndexedPage], filter: TypeFilter) -> f64 {
    let count = count_of_type(matches, filter);
    count as f64
}

fn page_look_of(page: usize, pressed: Option<&str>) -> Look {
    let press = format!("page-{page}");
    let is_pressed = pressed == Some(press.as_str());
    let pressed_look = pressed_quiet_of(is_pressed);
    cn([Look::new().tabular(), pressed_look])
}

fn return_keyboard_to_field(field_id: &str) {
    return_to_field_script(field_id);
}

fn open_active(list_id: &str, active_index: i32) {
    let index = active_index.max(0);
    let option_id = option_id_of(list_id, index);
    page::click_id(&option_id);
}

struct PopularSearches {
    key: Key,
    on_pick: EventHandler<String>,
    look: Look,
}

component!(PopularSearches);

impl PopularSearches {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_pick: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(String) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PopularSearches {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { on_pick, look, .. } = self;

        let list_look = cn([Look::new().flex().flex_wrap().gap_2(), look]);
        div()
            .look(list_look)
            .role(Role::List)
            .children(POPULAR_SEARCHES.iter().map(|query| {
                div().id(*query).child(
                    Button::new()
                        .r#type("button")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click({
                            let on_pick = on_pick.clone();
                            let query = *query;
                            move |_| on_pick.call(query.to_string())
                        })
                        .child(*query),
                )
            }))
    }
}

pub struct Search01 {
    key: Key,
}

component!(Search01);
ndekoui_gpui::default_new!(Search01);

#[allow(dead_code)]
impl Search01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Search01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let kept = use_kept_height(window, cx);
        let input_id = use_id(window, cx);
        let list_id = use_id(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let words = words_of(&state.query);
        let has_words = !words.is_empty();
        let matches = matches_of(&state.query);
        let results = results_in(&state);
        let shown_results = page_of_results(&state);
        let result_count = results.len();
        let match_count = matches.len();
        let page_count = page_count_of(result_count);
        let has_results = result_count > 0;
        let has_matches = match_count > 0;
        let is_nothing_found = has_words && !has_matches;
        let is_hidden_by_type = has_matches && !has_results;
        let mut correction = None;
        if is_nothing_found {
            correction = correction_of(&state.query);
        }
        let has_pages = page_count > 1;
        let pages = 1..=page_count;
        let result_line = spoken_of(result_count, has_words);
        let message = spoken_unless(is_autoplaying, &result_line).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let count_value = result_count as f64;
        let results_word = results_word_of(result_count);
        let timing = timing_of(state.search_ms);
        let pressed_values = vec![value_of(state.filter).to_string()];
        let down_look = key_look_of(pressed == Some("key-down"));
        let escape_look = key_look_of(pressed == Some("key-escape"));
        let is_correction_pressed = pressed == Some("correction");
        let own_correction_look = pressed_quiet_of(is_correction_pressed);
        let own_correction_look = cn([correction_look(), own_correction_look, focus_ring()]);
        let trimmed_query = state.query.trim().to_string();
        let hidden_line = hidden_line_of(state.filter, &state.query);
        let match_word = results_word_of(match_count);
        let current_page = state.page;
        let is_first_page = current_page == 1;
        let is_last_page = current_page == page_count;
        let previous_page = current_page.saturating_sub(1);
        let next_page = current_page + 1;
        let home_look = cn([home_link_look(), focus_ring()]);
        let field_id = input_id.clone();
        let pick_search = use_callback(window, cx, {
            let session = session.clone();
            move |value: String| {
                return_keyboard_to_field(&field_id);
                session.act(SearchAction::Typed { value });
            }
        });
        let shown_field_id = input_id.clone();
        let show_every_type = {
            let session = session.clone();
            move |_| {
                return_keyboard_to_field(&shown_field_id);
                session.act(SearchAction::TypePicked {
                    filter: TypeFilter::All,
                });
            }
        };
        let pick_filter = {
            let session = session.clone();
            move |values: Vec<String>| {
                let Some(filter) = filter_of(&values) else {
                    return;
                };
                session.act(SearchAction::TypePicked { filter });
            }
        };
        let opened_list = list_id.clone();
        let active_index = state.active_index;
        let handle_keys = {
            let has_results = has_results.clone();
            let session = session.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::ArrowDown {
                    prevent_default();
                    session.act(SearchAction::Moved { by: 1 });
                    return;
                }
                if key == WebKey::ArrowUp {
                    prevent_default();
                    session.act(SearchAction::Moved { by: -1 });
                    return;
                }
                if key == WebKey::Escape {
                    prevent_default();
                    session.act(SearchAction::Cleared);
                    return;
                }
                let is_enter = key == WebKey::Enter;
                let opens = is_enter && has_results;
                if opens {
                    prevent_default();
                    open_active(&opened_list, active_index);
                }
            }
        };
        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
                div()
                    .look(
                        cn([
                            Look::new().min_h(kept.min_height()),
                            Look::new()
                                .bg(theme().background)
                                .text_color(theme().foreground)
                                .container()
                                .min_h(vh(100.0))
                                .w_full(),
                        ]),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(48.0))
                                    .flex_col()
                                    .gap_5()
                                    .px_4()
                                    .py_6()
                                    .at_container(px(672.0), |look| look.px_8().py_10()),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_h_8().items_center().gap_2())
                                    .child(
                                        html::anchor()
                                            .look(home_look)
                                            .href(SITE.home_href)
                                            .child(
                                                CompanyMark::new().seed(SITE.name).size(CompanyMarkSize::Lg),
                                            )
                                            .child(SITE.name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_sm()
                                                    .line_height(rems(1.25)),
                                            )
                                            .child("Docs"),
                                    )
                                    .child(div().look(Look::new().flex_1()))
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay({
                                                let session = session.clone();
                                                move |_| session.restart()
                                            })
                                            .label("Replay"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_3())
                                    .child(
                                        div()
                                            .look(Look::new().relative())
                                            .child(
                                                html::label()
                                                    .look(Look::new().sr_only())
                                                    .r#for(input_id.clone())
                                                    .child("Search the docs"),
                                            )
                                            .child(SearchIcon::new().look(field_glyph_look()))
                                            .child(
                                                Input::new()
                                                    .look(
                                                        Look::new()
                                                            .h_12()
                                                            .rounded(theme().radius_xl)
                                                            .pl_11()
                                                            .pr_4()
                                                            .md(|look| look.text_sm().line_height(rems(1.25))),
                                                    )
                                                    .id(input_id.clone())
                                                    .r#type("search")
                                                    .role(Role::ComboBox)
                                                    .aria_expanded(has_results)
                                                    .placeholder("Search guides, endpoints and errors")
                                                    .value(state.query.clone())
                                                    .on_value_change({
                                                        let session = session.clone();
                                                        move |value: String| {
                                                            session.act(SearchAction::Typed { value })
                                                        }
                                                    })
                                                    .on_key_down(handle_keys),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_h_6()
                                                    .flex_wrap()
                                                    .items_center()
                                                    .gap_x_4()
                                                    .gap_y_2(),
                                            )
                                            .when(
                                                has_words,
                                                |parent| {
                                                    parent
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(theme().muted_foreground)
                                                                        .flex()
                                                                        .items_baseline()
                                                                        .gap_1()
                                                                        .text_xs()
                                                                        .line_height(rems(1.0))
                                                                        .tabular(),
                                                                )
                                                                .child(
                                                                    MotionNumber::new()
                                                                        .look(
                                                                            Look::new()
                                                                                .text_color(theme().foreground)
                                                                                .font_weight(FontWeight::MEDIUM),
                                                                        )
                                                                        .value(count_value),
                                                                )
                                                                .child(format!("{results_word} {timing}")),
                                                        )
                                                },
                                            )
                                            .when(
                                                !has_words,
                                                |parent| {
                                                    parent
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(theme().muted_foreground)
                                                                        .text_xs()
                                                                        .line_height(rems(1.0)),
                                                                )
                                                                .child("Search every guide, endpoint and changelog entry"),
                                                        )
                                                },
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .ml_auto()
                                                            .hidden()
                                                            .items_center()
                                                            .gap_1()
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .at_container(px(448.0), |look| look.flex()),
                                                    )
                                                    .data("aria-hidden", true)
                                                    .child(Kbd::new().look(down_look).child("↓"))
                                                    .child(Kbd::new().child("Enter"))
                                                    .child(Kbd::new().look(escape_look).child("Esc")),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .mx_neg_4()
                                            .overflow_x_scroll()
                                            .px_4()
                                            .at_container(px(672.0), |look| look.mx_0().px_0()),
                                    )
                                    .child(
                                        ToggleGroup::new()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.04))
                                                    .rounded(theme().radius_xl)
                                                    .p_1(),
                                            )
                                            .aria_label("Type of page")
                                            .value(pressed_values)
                                            .on_value_change(pick_filter)
                                            .travel(true)
                                            .indicator_look(thumb_look())
                                            .children(
                                                FILTERS
                                                    .iter()
                                                    .map(|option| {
                                                        ToggleGroupItem::new()
                                                            .key(option.value)
                                                            .look(filter_look_of(option.filter, pressed))
                                                            .value(option.value)
                                                            .child(option.label)
                                                            .child(
                                                                MotionNumber::new()
                                                                    .look(Look::new().text_color(theme().muted_foreground))
                                                                    .value(filter_count_of(&matches, option.filter)),
                                                            )
                                                    }),
                                            ),
                                    ),
                            )
                            .when(
                                has_results,
                                |parent| {
                                    parent
                                        .child(
                                            ResultList::new(shown_results, words.clone())
                                                .list_id(list_id.clone())
                                                .active_index(state.active_index),
                                        )
                                },
                            )
                            .when(
                                has_pages,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new().flex().items_center().justify_center().gap_1(),
                                                )
                                                .role(Role::Navigation)
                                                .aria_label("Pages of results")
                                                .child(
                                                    Button::new()
                                                        .r#type("button")
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Icon)
                                                        .aria_label("Previous page")
                                                        .disabled(is_first_page)
                                                        .focusable_when_disabled(true)
                                                        .on_click({
                                                            let session = session.clone();
                                                            move |_| {
                                                                session
                                                                    .act(SearchAction::Paged {
                                                                        page: previous_page,
                                                                    })
                                                            }
                                                        })
                                                        .child(ChevronLeftIcon::new()),
                                                )
                                                .children(
                                                    pages
                                                        .map(|page| {
                                                            Button::new()
                                                                .key(page)
                                                                .look(page_look_of(page, pressed))
                                                                .r#type("button")
                                                                .variant(page_variant_of(page == current_page))
                                                                .size(ButtonSize::Icon)
                                                                .aria_label(format!("Page {page}"))
                                                                .when_some(
                                                                    current_page_of(page == current_page),
                                                                    |parent, text| parent.aria_current(text),
                                                                )
                                                                .on_click({
                                                                    let page = page.clone();
                                                                    let session = session.clone();
                                                                    move |_| session.act(SearchAction::Paged { page })
                                                                })
                                                                .child(page.to_string())
                                                        }),
                                                )
                                                .child(
                                                    Button::new()
                                                        .r#type("button")
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Icon)
                                                        .aria_label("Next page")
                                                        .disabled(is_last_page)
                                                        .focusable_when_disabled(true)
                                                        .on_click({
                                                            let session = session.clone();
                                                            move |_| {
                                                                session
                                                                    .act(SearchAction::Paged {
                                                                        page: next_page,
                                                                    })
                                                            }
                                                        })
                                                        .child(ChevronRightIcon::new()),
                                                ),
                                        )
                                },
                            )
                            .when(
                                is_nothing_found,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(nothing_found_look())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .keycap_3d()
                                                                .flex()
                                                                .size_10()
                                                                .items_center()
                                                                .justify_center()
                                                                .rounded(theme().radius_xl),
                                                        )
                                                        .child(
                                                            SearchIcon::new()
                                                                .look(
                                                                    Look::new().text_color(theme().muted_foreground).size_5(),
                                                                ),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().flex().flex_col().gap_1())
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_sm()
                                                                        .line_height(rems(1.25))
                                                                        .font_weight(FontWeight::MEDIUM)
                                                                        .balance(),
                                                                )
                                                                .child(format!("Nothing matches “{trimmed_query}”")),
                                                        )
                                                        .when_some(
                                                            correction,
                                                            |parent, correction| {
                                                                parent
                                                                    .child(
                                                                        html::inline()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().muted_foreground)
                                                                                    .text_size(px(13.0)),
                                                                            )
                                                                            .child("Did you mean ")
                                                                            .child(
                                                                                html::button()
                                                                                    .look(own_correction_look)
                                                                                    .on_click({
                                                                                        let picked = correction.clone();
                                                                                        {
                                                                                            let pick_search = pick_search.clone();
                                                                                            move |_| pick_search.call(picked.clone())
                                                                                        }
                                                                                    })
                                                                                    .child(correction),
                                                                            )
                                                                            .child("?"),
                                                                    )
                                                            },
                                                        ),
                                                )
                                                .child(
                                                    PopularSearches::new()
                                                        .look(Look::new().justify_center())
                                                        .on_pick({
                                                            let pick_search = pick_search.clone();
                                                            move |event| pick_search.call(event)
                                                        }),
                                                ),
                                        )
                                },
                            )
                            .when(
                                is_hidden_by_type,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(hidden_by_type_look())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_sm()
                                                                .line_height(rems(1.25))
                                                                .font_weight(FontWeight::MEDIUM)
                                                                .balance(),
                                                        )
                                                        .child(hidden_line),
                                                )
                                                .child(
                                                    Button::new()
                                                        .r#type("button")
                                                        .variant(ButtonVariant::Outline)
                                                        .on_click(show_every_type)
                                                        .child(format!("Show all {match_count} {match_word}")),
                                                ),
                                        )
                                },
                            )
                            .when(
                                !has_words,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_col().gap_3().pt_2())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_size(px(13.0))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child("Popular searches"),
                                                )
                                                .child(
                                                    PopularSearches::new()
                                                        .on_pick(move |event| pick_search.call(event)),
                                                ),
                                        )
                                },
                            ),
                    )
                    .child(LiveRegion::new().message(message))
                    .child(session.probe())
                    .child(kept.probe()),
            )
    }
}

pub(super) fn return_to_field_script(field_id: &str) {
    if page::is_focus_visible() {
        page::focus_id(field_id);
    }
}
