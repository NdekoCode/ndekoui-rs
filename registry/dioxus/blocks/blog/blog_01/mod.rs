pub mod cover;
pub mod data;
pub mod post_card;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::SearchIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const FILTER_ITEM: &str = "h-7 gap-1.5 rounded-lg px-2.5 text-xs";

const EMPTY: &str = "bg-foreground/[0.025] flex flex-col items-center gap-3 rounded-2xl px-6 py-14 text-center transition-opacity duration-200 starting:opacity-0";

const SEARCH: &str = "[data-search]";

/// Where `FOCUS_LATER` takes the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where `FOCUS_LATER` takes the selector of the element to focus.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Puts the focus, on the next frame, on the element the selector finds in the block. A script
/// moves the focus, since Dioxus desktop and mobile run Rust outside the webview.
const FOCUS_LATER: &str = r#"
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"] ${__SELECTOR__}`)?.focus();
});
"#;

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

/// Whether the demonstration presses the filter `key`.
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

/// The ids of the shown posts, which the slide follows.
fn layout_of(posts: &[&'static Post]) -> String {
    let ids: Vec<&str> = posts.iter().map(|post| post.id).collect();
    ids.join(" ")
}

/// Puts the focus, on the next frame, on the element `selector` finds in the block.
fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let mark = format!("{mark:?}");
    let selector = format!("{selector:?}");
    let with_mark = FOCUS_LATER.replace(MARK_SLOT, &mark);
    let source = with_mark.replace(SELECTOR_SLOT, &selector);
    let _ = document::eval(&source);
}

fn filter_item_of(filter: TopicFilter, pressed: Option<&'static str>) -> Element {
    let key = filter_key_of(filter);
    let label = filter_label_of(filter);
    let count = count_of_topic(filter);
    let is_pressed = is_topic_pressed(pressed, key);
    let pressed_look = pressed_quiet_of(is_pressed);
    let class = cn(&[FILTER_ITEM, pressed_look]);
    rsx! {
        ToggleGroupItem { key: "{key}", value: key, class,
            "{label}"
            span { class: "text-muted-foreground tabular-nums", "{count}" }
        }
    }
}

/// One post of the grid, rising in and fading out as the topic, the search and the page change.
#[component]
fn PostRow(post: &'static Post, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            "data-post": post.id,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            PostCard { post }
        }
    }
}

/// The grid of the shown posts. It is mounted while any post matches, so a grid that comes back
/// starts at rest, and the posts that stay slide to their new places.
#[component]
fn PostGrid(shown: Vec<&'static Post>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let motion = card_motion_of(reduce);
    let layout = layout_of(&shown);
    let slide = use_layout_slide();
    // Measures the posts before the grid below changes the page.
    slide.follow(&layout, &SLOW_SPRING, reduce);
    let list = use_presence_list(
        &shown,
        |post: &&'static Post| post.id,
        PresenceMode::PopLayout,
    );
    let rows = list.rows();
    rsx! {
        ul {
            class: "relative grid gap-x-3 gap-y-5 @lg:grid-cols-2 @3xl:grid-cols-3",
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for row in rows {
                PostRow {
                    key: "{row.key}",
                    post: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// A blog index: the newest post set apart, topics that travel with a count each, a search, and a
/// grid that loads more posts a row at a time and says what it shows.
#[component]
pub fn Blog01() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let kept = use_kept_height();
    let should_reduce_motion = use_prefers_reduced_motion();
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
    let load_class = pressed_quiet_of(is_load_pressed);
    let first_new = posts.get(shown_count).map(|post| post.id);
    let featured_motion = row_presence_of(should_reduce_motion());
    let featured_presence = use_presence(shows_featured, featured_motion);
    let pick_topic = move |values: Vec<String>| {
        let Some(value) = values.first() else {
            return;
        };
        let Some(topic) = filter_of(value) else {
            return;
        };
        session.act(BlogAction::TopicPicked { topic });
    };
    // The button leaves with the empty state, so the focus goes to the search it emptied.
    let show_all = move |_: MouseEvent| {
        session.act(BlogAction::Cleared);
        focus_later(session.mark(), SEARCH);
    };
    // The first card that arrives takes the focus, so the keyboard carries on where the reading
    // does.
    let load_more = move |_: MouseEvent| {
        session.act(BlogAction::LoadedMore);
        let Some(first_new) = first_new else {
            return;
        };
        let selector = format!("[data-post=\"{first_new}\"] a");
        focus_later(session.mark(), &selector);
    };
    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-kept-height": kept.mark(),
                onmounted: move |event| {
                    session.on_mounted(event.clone());
                    kept.on_mounted(event);
                },
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-6xl flex-col px-4 py-8 @2xl:px-8 @2xl:py-12",
                    header { class: "flex flex-col gap-4 pb-8",
                        div { class: "flex min-h-7 items-center gap-2 text-[13px]",
                            CompanyMark { seed: BLOG.company }
                            span { class: "font-medium", "{BLOG.company}" }
                            span { class: "text-muted-foreground", "/ Blog" }
                            span { class: "flex-1" }
                            ReplayButton {
                                is_shown: can_replay,
                                on_replay: move |_| session.restart(),
                                label: "Replay",
                            }
                        }
                        div { class: "flex flex-col gap-2",
                            h1 { class: "text-2xl font-semibold text-balance @sm:text-3xl",
                                "{BLOG.name}"
                            }
                            p { class: "text-muted-foreground max-w-xl text-sm text-pretty",
                                "{BLOG.lead}"
                            }
                        }
                    }
                    if featured_presence.is_mounted() {
                        div {
                            class: "-mx-1 -mt-1 overflow-hidden px-1 pt-1",
                            style: featured_presence.style(),
                            "data-ndekoui-presence": featured_presence.mark(),
                            onmounted: move |event| featured_presence.on_mounted(event),
                            div { class: "pb-8",
                                FeaturedPost { post: featured() }
                            }
                        }
                    }
                    div { class: "flex flex-col gap-8",
                        div { class: "flex flex-col gap-3 @2xl:flex-row @2xl:items-center",
                            ToggleGroup {
                                aria_label: "Topics",
                                value: filter_values,
                                on_value_change: pick_topic,
                                travel: true,
                                indicator_class: THUMB,
                                class: "bg-foreground/[0.04] flex-wrap rounded-xl p-1",
                                for filter in FILTERS {
                                    {filter_item_of(filter, pressed)}
                                }
                            }
                            div { class: "relative w-full @2xl:ms-auto @2xl:w-60",
                                SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" }
                                Input {
                                    r#type: "search",
                                    "data-search": "true",
                                    aria_label: "Search posts",
                                    placeholder: "Search posts",
                                    autocomplete: "off",
                                    value: state.query.clone(),
                                    on_value_change: move |query: String| session.act(BlogAction::Searched { query }),
                                    class: "ps-8",
                                }
                            }
                        }
                        if is_empty {
                            div { class: EMPTY,
                                span { class: "keycap-3d flex size-10 items-center justify-center rounded-xl",
                                    SearchIcon { class: "text-muted-foreground size-5" }
                                }
                                p { class: "text-sm font-medium text-balance", "{empty_line}" }
                                p { class: "text-muted-foreground max-w-sm text-[13px] text-pretty",
                                    "Try a shorter word, or look through every topic."
                                }
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Outline,
                                    onclick: show_all,
                                    "Show all posts"
                                }
                            }
                        }
                        if !is_empty {
                            PostGrid { shown: shown_posts }
                        }
                        if !is_empty {
                            div { class: "flex flex-col items-center gap-3",
                                p { class: "text-muted-foreground text-xs tabular-nums",
                                    WordRoll { text: shown_line, value: shown_value }
                                }
                                if has_more {
                                    Button {
                                        r#type: "button",
                                        variant: ButtonVariant::Outline,
                                        onclick: load_more,
                                        class: load_class,
                                        "Load more posts"
                                    }
                                }
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
