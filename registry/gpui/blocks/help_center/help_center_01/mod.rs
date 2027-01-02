pub mod data;
pub mod help_search;
pub mod matching;
pub mod session;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CalendarCheckIcon, ChevronRightIcon, Icon, ReceiptIcon, RocketIcon, ShieldCheckIcon, UsersIcon,
    WalletIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::wash::Wash;

use self::data::{ARTICLES, Article, CATEGORIES, CONTACT, Category, CategoryId, POPULAR_IDS, SITE};
use self::help_search::{HelpSearch, category_title_of};
use self::matching::{count_in, matches_of, total_in, words_of};
use self::session::{
    HelpAction, HelpState, LOOP_AFTER_MS, initial, reducer, resting, script, suggestions_in,
};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn hero_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .z(10)
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .rounded(theme().radius_2xl)
        .px_5()
        .py_10()
        .text_center()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .at_container(px(672.0), |look| look.py(rems(3.5)))
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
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

fn category_link_look() -> Look {
    Look::new()
        .group("group")
        .flex()
        .h_full()
        .items_start()
        .gap_3()
        .p_4()
        .transition(Moves::OPACITY | Moves::COLORS, 200, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.02)))
}

fn popular_link_look() -> Look {
    Look::new()
        .group("group")
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .transition(Moves::COLORS, 100, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn glyph_look() -> Look {
    Look::new().text_color(theme().muted_foreground).size_4()
}

const UNIT_LABELS: [&str; 3] = ["articles", "article", "matching"];

fn glyph_of(category: CategoryId) -> Icon {
    match category {
        CategoryId::Start => RocketIcon,
        CategoryId::Payroll => CalendarCheckIcon,
        CategoryId::People => UsersIcon,
        CategoryId::Taxes => ReceiptIcon,
        CategoryId::Payments => WalletIcon,
        CategoryId::Account => ShieldCheckIcon,
    }
}

fn is_popular(article: &&'static Article) -> bool {
    POPULAR_IDS.contains(&article.id)
}

fn unit_of(count: usize, is_searching: bool) -> &'static str {
    if is_searching {
        return "matching";
    }
    if count == 1 {
        return "article";
    }
    "articles"
}

fn unit_labels() -> Vec<String> {
    let labels = UNIT_LABELS.map(str::to_string);
    labels.to_vec()
}

fn none_look_of(has_none: bool) -> Look {
    if has_none {
        return Look::new().opacity(0.45);
    }
    Look::new()
}

fn count_of(category: CategoryId, is_searching: bool, matches: &[&'static Article]) -> usize {
    if is_searching {
        return count_in(matches, category);
    }
    total_in(category)
}

fn match_line_of(state: &HelpState, count: usize) -> String {
    let words = words_of(&state.query);
    let has_words = !words.is_empty();
    let is_listed = state.is_open && has_words;
    if !is_listed {
        return String::new();
    }
    if count == 0 {
        return "No article matches".to_string();
    }
    if count == 1 {
        return "1 article matches".to_string();
    }
    format!("{count} articles match")
}

fn glyph_view_of(category: CategoryId) -> AnyElement {
    let icon = glyph_of(category);
    icon.draw().look(glyph_look()).into_any_element()
}

struct CategoryCard {
    key: Key,
    category: &'static Category,
    count: usize,
    is_searching: bool,
}

component!(CategoryCard);

impl CategoryCard {
    #[track_caller]
    pub fn new(category: &'static Category) -> Self {
        Self {
            key: Key::here(),
            category,
            count: 0,
            is_searching: false,
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn is_searching(mut self, is_searching: bool) -> Self {
        self.is_searching = is_searching;
        self
    }
}

impl RenderOnce for CategoryCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            category,
            count,
            is_searching,
            ..
        } = self;

        let has_none = is_searching && count == 0;
        let none_look = none_look_of(has_none);
        let look = cn([card_look(), category_link_look(), none_look, focus_ring()]);
        let value = count as f64;
        let unit = unit_of(count, is_searching);
        div().child(
            html::anchor()
                .look(look)
                .href(category.href)
                .child(
                    div()
                        .look(
                            Look::new()
                                .keycap_3d()
                                .flex()
                                .size_9()
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .rounded(theme().radius_lg),
                        )
                        .child(glyph_view_of(category.id)),
                )
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(category.title),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(category.lead),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .flex_shrink_0()
                                .items_baseline()
                                .gap_1()
                                .text_xs()
                                .line_height(rems(1.0))
                                .tabular(),
                        )
                        .child(MotionNumber::new().value(value))
                        .child(WordRoll::new().text(unit).labels(unit_labels())),
                ),
        )
    }
}

fn popular_row_of(article: &'static Article) -> AnyElement {
    let link_look = cn([popular_link_look(), focus_ring()]);
    let category_title = category_title_of(article);
    div()
        .id(article.id)
        .child(
            html::anchor()
                .look(link_look)
                .href(article.href)
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(article.title),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(category_title),
                        ),
                )
                .child(
                    ChevronRightIcon::new().look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .flex_shrink_0()
                            .transition(Moves::MOVE, 100, Curve::Default)
                            .group_hover("group", |look| look.translate_x(rems(0.125))),
                    ),
                ),
        )
        .into_any_element()
}

pub struct HelpCenter01 {
    key: Key,
}

component!(HelpCenter01);
ndekoui_gpui::default_new!(HelpCenter01);

#[allow(dead_code)]
impl HelpCenter01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HelpCenter01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let topics_id = use_id(window, cx);
        let popular_id = use_id(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let matches = matches_of(&state.query);
        let suggestions = suggestions_in(&state);
        let words = words_of(&state.query);
        let is_searching = !words.is_empty();
        let match_count = matches.len();
        let match_line = match_line_of(&state, match_count);
        let message = spoken_unless(is_autoplaying, &match_line).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let home_look = cn([home_link_look(), focus_ring()]);
        let popular_look = cn([card_look(), Look::new().flex().flex_col().p_1()]);
        let own_contact_look = cn([
            card_look(),
            Look::new().flex().flex_col().gap_4().self_start().p_5(),
        ]);
        let popular = ARTICLES.iter().filter(is_popular);
        ClockGate::new().is_active(session.is_in_view()).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().background)
                        .text_color(theme().foreground)
                        .container()
                        .min_h(vh(100.0))
                        .w_full(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .max_w(rems(64.0))
                                .flex_col()
                                .gap_10()
                                .px_4()
                                .py_6()
                                .at_container(px(672.0), |look| look.px_8().py_8()),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().min_h_8().items_center().gap_2())
                                .child(
                                    html::anchor()
                                        .look(home_look)
                                        .href(SITE.home_href)
                                        .child(
                                            CompanyMark::new()
                                                .seed(SITE.name)
                                                .size(CompanyMarkSize::Lg),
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
                                        .child("Help"),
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
                                .look(hero_look())
                                .child(Wash::new())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_2xl()
                                                .line_height(rems(2.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .balance()
                                                .at_container(px(384.0), |look| {
                                                    look.text_3xl().line_height(rems(2.25))
                                                }),
                                        )
                                        .child("How can we help?"),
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
                                        .child("Search the guides, or start from a topic below."),
                                )
                                .child(
                                    HelpSearch::new(suggestions)
                                        .query(state.query.clone())
                                        .is_open(state.is_open)
                                        .active_index(state.active_index)
                                        .match_count(match_count)
                                        .when_some(session.pressed(), |parent, pressed| {
                                            parent.pressed(pressed)
                                        })
                                        .is_demonstrating(is_autoplaying)
                                        .on_type({
                                            let session = session.clone();
                                            move |value: String| {
                                                session.act(HelpAction::Typed { value })
                                            }
                                        })
                                        .on_focus({
                                            let session = session.clone();
                                            move |_| session.act(HelpAction::Focused)
                                        })
                                        .on_move({
                                            let session = session.clone();
                                            move |by: i32| session.act(HelpAction::Moved { by })
                                        })
                                        .on_escape({
                                            let session = session.clone();
                                            move |_| session.act(HelpAction::Escaped)
                                        })
                                        .on_close({
                                            let session = session.clone();
                                            move |_| session.act(HelpAction::Closed)
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_3())
                                .child(
                                    html::tag()
                                        .look(
                                            Look::new()
                                                .px_1()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .id(topics_id.clone())
                                        .child("Topics"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .grid()
                                                .gap_3()
                                                .at_container(px(512.0), |look| look.grid_cols(2))
                                                .at_container(px(768.0), |look| look.grid_cols(3)),
                                        )
                                        .role(Role::List)
                                        .children(CATEGORIES.iter().map(|category| {
                                            CategoryCard::new(category)
                                                .key(category.title)
                                                .count(count_of(
                                                    category.id,
                                                    is_searching,
                                                    &matches,
                                                ))
                                                .is_searching(is_searching)
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().grid().gap_10().at_container(px(768.0), |look| {
                                    look.grid_columns(&[Track::Fr(1.0), Track::Rem(20.0)])
                                        .gap_8()
                                }))
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_3())
                                        .child(
                                            html::tag()
                                                .look(
                                                    Look::new()
                                                        .px_1()
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .id(popular_id.clone())
                                                .child("Popular articles"),
                                        )
                                        .child(div().look(popular_look).role(Role::List).children(
                                            popular.map(|article| popular_row_of(article)),
                                        )),
                                )
                                .child(
                                    div()
                                        .look(own_contact_look)
                                        .role(Role::Region)
                                        .aria_label("Contact support")
                                        .child(
                                            div()
                                                .look(Look::new().flex().items_center().gap_3())
                                                .child(
                                                    Avatar::new()
                                                        .look(Look::new().size_10())
                                                        .seed(CONTACT.person),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new().flex().min_w_0().flex_col(),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_sm()
                                                                        .line_height(rems(1.25))
                                                                        .font_weight(
                                                                            FontWeight::MEDIUM,
                                                                        ),
                                                                )
                                                                .child(CONTACT.person),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(
                                                                            theme()
                                                                                .muted_foreground,
                                                                        )
                                                                        .text_xs()
                                                                        .line_height(rems(1.0)),
                                                                )
                                                                .child(CONTACT.role),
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
                                                                .text_size(px(13.0))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child("Still stuck?"),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_size(px(13.0)),
                                                        )
                                                        .child(CONTACT.lead),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(CONTACT.hours),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_wrap().gap_2())
                                                .child(
                                                    Button::new()
                                                        .href(CONTACT.chat_href)
                                                        .child("Start a chat"),
                                                )
                                                .child(
                                                    Button::new()
                                                        .variant(ButtonVariant::Outline)
                                                        .href(CONTACT.email_href)
                                                        .child("Email us"),
                                                ),
                                        ),
                                ),
                        ),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe()),
        )
    }
}
