pub mod data;
pub mod matching;
pub mod page_search;
pub mod session;
pub mod trail_map;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowRightIcon, Icon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{POPULAR, SITE};
use self::matching::words_of;
use self::page_search::PageSearch;
use self::session::{
    LOOP_AFTER_MS, SearchAction, SearchState, initial, reducer, resting, script, suggestions_in,
};
use self::trail_map::TrailMap;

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

fn popular_link_look() -> Look {
    Look::new()
        .group("group")
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_2()
        .transition(Moves::COLORS, 100, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn popular_glyph_look() -> Look {
    Look::new().text_color(theme().muted_foreground).size_4()
}

fn match_line_of(state: &SearchState, count: usize) -> String {
    let words = words_of(&state.query);
    let has_words = !words.is_empty();
    let is_listed = state.is_open && has_words;
    if !is_listed {
        return String::new();
    }
    if count == 0 {
        return "No page matches".to_string();
    }
    if count == 1 {
        return "1 suggestion".to_string();
    }
    format!("{count} suggestions")
}

fn popular_glyph_of(icon: Icon) -> AnyElement {
    icon.draw().look(popular_glyph_look()).into_any_element()
}

pub struct ErrorPages01 {
    key: Key,
}

component!(ErrorPages01);
ndekoui_gpui::default_new!(ErrorPages01);

#[allow(dead_code)]
impl ErrorPages01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ErrorPages01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let popular_id = use_id(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let suggestions = suggestions_in(&state);
        let is_found = !suggestions.is_empty();
        let match_line = match_line_of(&state, suggestions.len());
        let message = spoken_unless(is_autoplaying, &match_line).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let home_look = cn([home_link_look(), focus_ring()]);
        let own_popular_look = cn([popular_link_look(), focus_ring()]);
        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().foreground)
                            .container()
                            .flex()
                            .min_h(vh(100.0))
                            .w_full()
                            .flex_col(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_16()
                                    .items_center()
                                    .gap_3()
                                    .px_4()
                                    .at_container(px(672.0), |look| look.px_8()),
                            )
                            .child(
                                html::anchor()
                                    .look(home_look)
                                    .href(SITE.home_href)
                                    .child(
                                        CompanyMark::new().seed(SITE.name).size(CompanyMarkSize::Lg),
                                    )
                                    .child(SITE.name),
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
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_1()
                                    .flex_col()
                                    .items_center()
                                    .px_4()
                                    .pt_4()
                                    .pb_16()
                                    .at_container(px(672.0), |look| look.pt_8()),
                            )
                            .role(Role::Main)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .w_full()
                                            .max_w(rems(36.0))
                                            .flex_col()
                                            .items_center()
                                            .gap_8(),
                                    )
                                    .child(TrailMap::new().is_found(is_found))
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
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .tabular(),
                                                    )
                                                    .child("Error 404"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_2xl()
                                                            .line_height(rems(2.0))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .balance()
                                                            .at_container(
                                                                px(384.0),
                                                                |look| look.text_3xl().line_height(rems(2.25)),
                                                            ),
                                                    )
                                                    .child("Page not found"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .max_w(rems(28.0))
                                                            .text_sm()
                                                            .line_height(rems(1.25)),
                                                    )
                                                    .child(
                                                        "The link may be old, or the guide moved when we grouped the routes by region. Search for it, or start from a popular page.",
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .font_family(MONO)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(SITE.missing_address),
                                            ),
                                    )
                                    .child(
                                        PageSearch::new(suggestions)
                                            .query(state.query.clone())
                                            .is_open(state.is_open)
                                            .active_index(state.active_index)
                                            .when_some(
                                                session.pressed(),
                                                |parent, pressed| parent.pressed(pressed),
                                            )
                                            .is_demonstrating(is_autoplaying)
                                            .on_type({
                                                let session = session.clone();
                                                move |value: String| {
                                                    session.act(SearchAction::Typed { value })
                                                }
                                            })
                                            .on_focus({
                                                let session = session.clone();
                                                move |_| session.act(SearchAction::Focused)
                                            })
                                            .on_move({
                                                let session = session.clone();
                                                move |by: i32| session.act(SearchAction::Moved { by })
                                            })
                                            .on_escape({
                                                let session = session.clone();
                                                move |_| session.act(SearchAction::Escaped)
                                            })
                                            .on_close({
                                                let session = session.clone();
                                                move |_| session.act(SearchAction::Closed)
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().w_full().flex_col().gap_2())
                                            .child(
                                                html::tag()
                                                    .look(
                                                        Look::new()
                                                            .px_2()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .id(popular_id)
                                                    .child("Popular pages"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .bg(theme().foreground.opacity(0.025))
                                                            .grid()
                                                            .gap_1()
                                                            .rounded(theme().radius_2xl)
                                                            .p_1p5()
                                                            .at_container(px(448.0), |look| look.grid_cols(2)),
                                                    )
                                                    .role(Role::List)
                                                    .children(
                                                        POPULAR
                                                            .iter()
                                                            .map(|page| {
                                                                div()
                                                                    .id(page.href)
                                                                    .child(
                                                                        html::anchor()
                                                                            .look(own_popular_look.clone())
                                                                            .href(page.href)
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .keycap_3d()
                                                                                            .flex()
                                                                                            .size_8()
                                                                                            .flex_shrink_0()
                                                                                            .items_center()
                                                                                            .justify_center()
                                                                                            .rounded(theme().radius_lg),
                                                                                    )
                                                                                    .child(popular_glyph_of(page.icon)),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .look(Look::new().flex().min_w_0().flex_col())
                                                                                    .child(
                                                                                        div()
                                                                                            .look(
                                                                                                Look::new()
                                                                                                    .text_size(px(13.0))
                                                                                                    .font_weight(FontWeight::MEDIUM),
                                                                                            )
                                                                                            .child(page.title),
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
                                                                                            .child(page.lead),
                                                                                    ),
                                                                            )
                                                                            .child(
                                                                                ArrowRightIcon::new()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .text_color(theme().muted_foreground)
                                                                                            .ml_auto()
                                                                                            .size_4()
                                                                                            .flex_shrink_0()
                                                                                            .transition(Moves::MOVE, 100, Curve::Default)
                                                                                            .group_hover("group", |look| look.translate_x(rems(0.125))),
                                                                                    ),
                                                                            ),
                                                                    )
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::Lg)
                                            .href(SITE.home_href)
                                            .child("Go home"),
                                    ),
                            ),
                    )
                    .child(LiveRegion::new().message(message))
                    .child(session.probe()),
            )
    }
}
