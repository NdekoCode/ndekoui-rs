pub mod cover;
pub mod data;
pub mod post_card;
pub mod session;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, SLOW_SPRING, row_presence_of};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::input::Input;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::data::{BLOG, Post, TopicId, topic_of};
use self::post_card::{FeaturedPost, PostCard};
use self::session::{
    BlogAction, LOOP_AFTER_MS, TopicFilter, count_of_topic, featured, filter_key_of, initial,
    is_browsing, posts_in, reducer, resting, script,
};

const FILTERS: [TopicFilter; 6] = [
    TopicFilter::All,
    TopicFilter::Topic(TopicId::Engineering),
    TopicFilter::Topic(TopicId::Product),
    TopicFilter::Topic(TopicId::Design),
    TopicFilter::Topic(TopicId::Field),
    TopicFilter::Topic(TopicId::Company),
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

fn filter_item_look() -> Look {
    Look::new()
        .h_7()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn empty_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .rounded(theme().radius_2xl)
        .px_6()
        .py(rems(3.5))
        .text_center()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

const SEARCH: &str = "[data-search]";

const ARRIVE: Transition = Transition::tween(0.25, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const ARRIVED: Target = Target {
    opacity: Some(1.0),
    y: Some(0.0),
    ..Target::NONE
};

const ARRIVING: Target = Target {
    opacity: Some(0.0),
    y: Some(8.0),
    ..Target::NONE
};

const FADED: Target = Target {
    opacity: Some(0.0),
    y: Some(0.0),
    ..Target::NONE
};

const LEFT: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

fn arriving_of(should_reduce_motion: bool) -> Target {
    if should_reduce_motion {
        return FADED;
    }
    ARRIVING
}

fn card_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    PresenceMotion {
        initial: arriving_of(should_reduce_motion),
        animate: ARRIVED,
        exit: LEFT,
        transition: ARRIVE,
        delay: 0.0,
        exit_transition: LEAVE,
        exit_delay: 0.0,
    }
}

fn filter_of(value: &str) -> Option<TopicFilter> {
    let filter = FILTERS
        .iter()
        .find(|candidate| filter_key_of(**candidate) == value);
    filter.copied()
}

fn filter_label_of(filter: TopicFilter) -> &'static str {
    let TopicFilter::Topic(id) = filter else {
        return "All";
    };
    topic_of(id).label
}

fn is_topic_pressed(pressed: Option<&'static str>, key: &str) -> bool {
    let control = pressed.and_then(|control| control.strip_prefix("topic-"));
    control == Some(key)
}

fn shown_line_of(shown: usize, total: usize) -> String {
    if total == 1 {
        return "Showing the only post".to_string();
    }
    format!("Showing {shown} of {total} posts")
}

fn empty_line_of(query: &str, topic: TopicFilter) -> String {
    let trimmed = query.trim();
    let topic_label = filter_label_of(topic);
    let has_topic = topic != TopicFilter::All;
    if trimmed.is_empty() {
        return format!("Nothing in {topic_label} yet");
    }
    if has_topic {
        return format!("No {topic_label} post mentions “{trimmed}”");
    }
    format!("No post mentions “{trimmed}”")
}

fn shown_of(posts: &[&'static Post], count: usize) -> Vec<&'static Post> {
    let shown = posts.iter().take(count).copied();
    shown.collect()
}

fn layout_of(posts: &[&'static Post]) -> String {
    let ids: Vec<&str> = posts.iter().map(|post| post.id).collect();
    ids.join(" ")
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

fn filter_item_of(filter: TopicFilter, pressed: Option<&'static str>) -> AnyElement {
    let key = filter_key_of(filter);
    let label = filter_label_of(filter);
    let count = count_of_topic(filter);
    let is_pressed = is_topic_pressed(pressed, key);
    let pressed_look = pressed_quiet_of(is_pressed);
    let look = cn([filter_item_look(), pressed_look]);
    ToggleGroupItem::new()
        .key(key)
        .look(look)
        .value(key)
        .child(label)
        .child(
            div()
                .look(Look::new().text_color(theme().muted_foreground).tabular())
                .child(count.to_string()),
        )
        .into_any_element()
}

struct PostRow {
    key: Key,
    post: &'static Post,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(PostRow);

impl PostRow {
    #[track_caller]
    pub fn new(post: &'static Post, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            post,
            presence,
            motion,
        }
    }
}

impl RenderOnce for PostRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            post,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        html::tag()
            .look(presence.look())
            .data(format!("post={}", post.id), true)
            .child(PostCard::new(post))
            .carried(presence)
    }
}

struct PostGrid {
    key: Key,
    shown: Vec<&'static Post>,
}

component!(PostGrid);

impl PostGrid {
    #[track_caller]
    pub fn new(shown: Vec<&'static Post>) -> Self {
        Self {
            key: Key::here(),
            shown,
        }
    }
}

impl RenderOnce for PostGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { shown, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let motion = card_motion_of(reduce);
        let layout = layout_of(&shown);
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout, &SLOW_SPRING, reduce);
        let list = use_presence_list(
            window,
            cx,
            &shown,
            |post: &&'static Post| post.id,
            PresenceMode::PopLayout,
        );
        let rows = list.rows();
        div()
            .look(
                Look::new()
                    .relative()
                    .grid()
                    .gap_x_3()
                    .gap_y_5()
                    .at_container(px(512.0), |look| look.grid_cols(2))
                    .at_container(px(768.0), |look| look.grid_cols(3)),
            )
            .role(Role::List)
            .children(
                rows.into_iter()
                    .map(|row| PostRow::new(row.item, row.presence, motion).key(row.key)),
            )
    }
}

pub struct Blog01 {
    key: Key,
}

component!(Blog01);
ndekoui_gpui::default_new!(Blog01);

#[allow(dead_code)]
impl Blog01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Blog01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let kept = use_kept_height(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let posts = posts_in(&state);
        let shown_posts = shown_of(&posts, state.visible);
        let shown_count = shown_posts.len();
        let total = posts.len();
        let has_more = total > shown_count;
        let is_empty = total == 0;
        let shows_featured = is_browsing(&state);
        let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let shown_line = shown_line_of(shown_count, total);
        let shown_value = shown_count as f64;
        let filter_key = filter_key_of(state.topic);
        let filter_values = vec![filter_key.to_string()];
        let empty_line = empty_line_of(&state.query, state.topic);
        let is_load_pressed = pressed == Some("load-more");
        let load_look = pressed_quiet_of(is_load_pressed);
        let first_new = posts.get(shown_count).map(|post| post.id);
        let featured_motion = row_presence_of(should_reduce_motion());
        let featured_presence = use_presence(window, cx, shows_featured, featured_motion);
        let pick_topic = {
            let session = session.clone();
            move |values: Vec<String>| {
                let Some(value) = values.first() else {
                    return;
                };
                let Some(topic) = filter_of(value) else {
                    return;
                };
                session.act(BlogAction::TopicPicked { topic });
            }
        };
        let show_all = {
            let session = session.clone();
            move |_: ClickEvent| {
                session.act(BlogAction::Cleared);
                focus_later(SEARCH);
            }
        };
        let load_more = {
            let session = session.clone();
            move |_: ClickEvent| {
                session.act(BlogAction::LoadedMore);
                let Some(first_new) = first_new else {
                    return;
                };
                let selector = format!("[data-post=\"{first_new}\"] a");
                focus_later(&selector);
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
                                    .max_w(rems(72.0))
                                    .flex_col()
                                    .px_4()
                                    .py_8()
                                    .at_container(px(672.0), |look| look.px_8().py_12()),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_4().pb_8())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_h_7()
                                                    .items_center()
                                                    .gap_2()
                                                    .text_size(px(13.0)),
                                            )
                                            .child(CompanyMark::new().seed(BLOG.company))
                                            .child(
                                                div()
                                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                    .child(BLOG.company),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().text_color(theme().muted_foreground))
                                                    .child("/ Blog"),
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
                                            .look(Look::new().flex().flex_col().gap_2())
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
                                                    .child(BLOG.name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .max_w(rems(36.0))
                                                            .text_sm()
                                                            .line_height(rems(1.25)),
                                                    )
                                                    .child(BLOG.lead),
                                            ),
                                    ),
                            )
                            .when(
                                featured_presence.is_mounted(),
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    cn([
                                                        Look::new()
                                                            .mx_neg_1()
                                                            .mt_neg_1()
                                                            .overflow_hidden()
                                                            .px_1()
                                                            .pt_1(),
                                                        featured_presence.look(),
                                                    ]),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().pb_8())
                                                        .child(FeaturedPost::new(featured())),
                                                )
                                                .carried(featured_presence),
                                        )
                                },
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_8())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_3()
                                                    .at_container(
                                                        px(672.0),
                                                        |look| look.flex_row().items_center(),
                                                    ),
                                            )
                                            .child(
                                                ToggleGroup::new()
                                                    .look(
                                                        Look::new()
                                                            .bg(theme().foreground.opacity(0.04))
                                                            .flex_wrap()
                                                            .rounded(theme().radius_xl)
                                                            .p_1(),
                                                    )
                                                    .aria_label("Topics")
                                                    .value(filter_values)
                                                    .on_value_change(pick_topic)
                                                    .travel(true)
                                                    .indicator_look(thumb_look())
                                                    .children(
                                                        FILTERS
                                                            .into_iter()
                                                            .map(|filter| filter_item_of(filter, pressed)),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .relative()
                                                            .w_full()
                                                            .at_container(
                                                                px(672.0),
                                                                |look| look.ml_auto().w(rems(15.0)),
                                                            ),
                                                    )
                                                    .child(
                                                        SearchIcon::new()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .pointer_events_none()
                                                                    .absolute()
                                                                    .left_2p5()
                                                                    .top_1_2()
                                                                    .size_4()
                                                                    .translate_y(relative(-0.5)),
                                                            ),
                                                    )
                                                    .child(
                                                        Input::new()
                                                            .look(Look::new().pl_8())
                                                            .r#type("search")
                                                            .data("search", true)
                                                            .aria_label("Search posts")
                                                            .placeholder("Search posts")
                                                            .value(state.query.clone())
                                                            .on_value_change({
                                                                let session = session.clone();
                                                                move |query: String| {
                                                                    session.act(BlogAction::Searched { query })
                                                                }
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .when(
                                        is_empty,
                                        |parent| {
                                            parent
                                                .child(
                                                    div()
                                                        .look(empty_look())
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
                                                                .look(
                                                                    Look::new()
                                                                        .text_sm()
                                                                        .line_height(rems(1.25))
                                                                        .font_weight(FontWeight::MEDIUM)
                                                                        .balance(),
                                                                )
                                                                .child(empty_line),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(theme().muted_foreground)
                                                                        .max_w_96()
                                                                        .text_size(px(13.0)),
                                                                )
                                                                .child("Try a shorter word, or look through every topic."),
                                                        )
                                                        .child(
                                                            Button::new()
                                                                .r#type("button")
                                                                .variant(ButtonVariant::Outline)
                                                                .on_click(show_all)
                                                                .child("Show all posts"),
                                                        ),
                                                )
                                        },
                                    )
                                    .when(
                                        !is_empty,
                                        |parent| parent.child(PostGrid::new(shown_posts)),
                                    )
                                    .when(
                                        !is_empty,
                                        |parent| {
                                            parent
                                                .child(
                                                    div()
                                                        .look(Look::new().flex().flex_col().items_center().gap_3())
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(theme().muted_foreground)
                                                                        .text_xs()
                                                                        .line_height(rems(1.0))
                                                                        .tabular(),
                                                                )
                                                                .child(WordRoll::new().text(shown_line).value(shown_value)),
                                                        )
                                                        .when(
                                                            has_more,
                                                            |parent| {
                                                                parent
                                                                    .child(
                                                                        Button::new()
                                                                            .look(load_look)
                                                                            .r#type("button")
                                                                            .variant(ButtonVariant::Outline)
                                                                            .on_click(load_more)
                                                                            .child("Load more posts"),
                                                                    )
                                                            },
                                                        ),
                                                )
                                        },
                                    ),
                            ),
                    )
                    .child(LiveRegion::new().message(message))
                    .child(session.probe())
                    .child(kept.probe()),
            )
    }
}
