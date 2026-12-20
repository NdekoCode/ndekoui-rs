pub mod cover;
pub mod data;
pub mod post_card;
pub mod session;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::SearchIcon;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

/// Puts the focus, on the next frame, on the element `selector` finds in the block.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || {
        let Some(root) = root.get_untracked() else {
            return;
        };
        let found = root.query_selector(&selector).ok().flatten();
        let target = found.and_then(|found| found.dyn_into::<HtmlElement>().ok());
        if let Some(target) = target {
            let _ = target.focus();
        }
    });
}

fn filter_item_of(
    filter: TopicFilter,
    pressed: Signal<Option<&'static str>>,
) -> impl IntoView + use<> {
    let key = filter_key_of(filter);
    let label = filter_label_of(filter);
    let count = count_of_topic(filter);
    let class = Signal::derive(move || {
        let is_pressed = is_topic_pressed(pressed.get(), key);
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[FILTER_ITEM, pressed_look])
    });
    view! {
        <ToggleGroupItem value=key class=class>
            {label}
            <span class="text-muted-foreground tabular-nums">{count}</span>
        </ToggleGroupItem>
    }
}

/// One post of the grid, rising in and fading out as the topic, the search and the page change.
#[component]
fn PostRow(
    post: &'static Post,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <li data-post=post.id style=move || presence.style() node_ref=presence.node()>
            <PostCard post=post />
        </li>
    }
}

/// The grid of the shown posts. It is mounted while any post matches, so a grid that comes back
/// starts at rest, and the posts that stay slide to their new places.
#[component]
fn PostGrid(#[prop(into)] shown: Signal<Vec<&'static Post>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || card_motion_of(should_reduce_motion.get()));
    let slide = use_layout_slide();
    let drawn = RwSignal::new(shown.get_untracked());
    // Effects run after mount, and never on the server. The posts are measured before the page
    // shows the new grid, then slide there.
    Effect::new(move |_| {
        let next = shown.get();
        let is_drawn = drawn.with_untracked(|current| *current == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(SLOW_SPRING, reduce);
        drawn.set(next);
    });
    let rows = use_presence_list(
        drawn,
        |post: &&'static Post| post.id,
        PresenceMode::PopLayout,
    );
    view! {
        <ul
            class="relative grid gap-x-3 gap-y-5 @lg:grid-cols-2 @3xl:grid-cols-3"
            node_ref=slide.node()
        >
            <For each=move || rows.rows() key=|row| row.key let:row>
                <PostRow post=row.item presence=row.presence motion=motion />
            </For>
        </ul>
    }
}

/// A blog index: the newest post set apart, topics that travel with a count each, a search, and a
/// grid that loads more posts a row at a time and says what it shows.
#[component]
pub fn Blog01() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let pressed = session.pressed;
    let act = session.act;
    let root = session.node_ref;
    let should_reduce_motion = use_prefers_reduced_motion();
    let posts = Memo::new(move |_| state.with(posts_in));
    let visible = Memo::new(move |_| state.with(|state| state.visible));
    let shown_posts = Memo::new(move |_| {
        let count = visible.get();
        posts.with(|posts| shown_of(posts, count))
    });
    let shown_count = Memo::new(move |_| shown_posts.with(Vec::len));
    let total = Memo::new(move |_| posts.with(Vec::len));
    let has_more = move || total.get() > shown_count.get();
    let is_empty = Memo::new(move |_| total.get() == 0);
    let shows_featured = Memo::new(move |_| state.with(is_browsing));
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        spoken_unless(is_autoplaying.get(), &spoken).to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let shown_line = Signal::derive(move || shown_line_of(shown_count.get(), total.get()));
    let shown_value = Signal::derive(move || shown_count.get() as f64);
    let filter_values = Signal::derive(move || {
        let topic = state.with(|state| state.topic);
        let key = filter_key_of(topic);
        vec![key.to_string()]
    });
    let query = Signal::derive(move || state.with(|state| state.query.clone()));
    let empty_line = move || state.with(|state| empty_line_of(&state.query, state.topic));
    let load_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("load-more");
        pressed_quiet_of(is_pressed).to_string()
    });
    let featured_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let featured_presence = use_presence(shows_featured, featured_motion);
    use_kept_height(root);
    let pick_topic = move |values: Vec<String>| {
        let Some(value) = values.first() else {
            return;
        };
        let Some(topic) = filter_of(value) else {
            return;
        };
        act.run(BlogAction::TopicPicked { topic });
    };
    let search = move |query: String| act.run(BlogAction::Searched { query });
    // The button leaves with the empty state, so the focus goes to the search it emptied.
    let show_all = move |_: ev::MouseEvent| {
        act.run(BlogAction::Cleared);
        focus_later(root, SEARCH.to_string());
    };
    // The first card that arrives takes the focus, so the keyboard carries on where the reading
    // does.
    let load_more = move |_: ev::MouseEvent| {
        let index = shown_count.get_untracked();
        let first_new = posts.with_untracked(|posts| posts.get(index).copied());
        act.run(BlogAction::LoadedMore);
        let Some(first_new) = first_new else {
            return;
        };
        let selector = format!("[data-post=\"{}\"] a", first_new.id);
        focus_later(root, selector);
    };
    let filter_items = move || {
        let items = FILTERS
            .into_iter()
            .map(|filter| filter_item_of(filter, pressed));
        items.collect_view()
    };
    // Parts as `AnyView`, so the page's view type stays shallow enough to compile.
    let header = view! {
        <header class="flex flex-col gap-4 pb-8">
            <div class="flex min-h-7 items-center gap-2 text-[13px]">
                <CompanyMark seed=BLOG.company.to_string() />
                <span class="font-medium">{BLOG.company}</span>
                <span class="text-muted-foreground">"/ Blog"</span>
                <span class="flex-1"></span>
                <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay" />
            </div>
            <div class="flex flex-col gap-2">
                <h1 class="text-2xl font-semibold text-balance @sm:text-3xl">{BLOG.name}</h1>
                <p class="text-muted-foreground max-w-xl text-sm text-pretty">{BLOG.lead}</p>
            </div>
        </header>
    }
    .into_any();
    let featured_post = view! {
        <Show when=move || featured_presence.is_mounted()>
            <div
                class="-mx-1 -mt-1 overflow-hidden px-1 pt-1"
                style=move || featured_presence.style()
                node_ref=featured_presence.node()
            >
                <div class="pb-8">
                    <FeaturedPost post=featured() />
                </div>
            </div>
        </Show>
    }
    .into_any();
    let controls = view! {
        <div class="flex flex-col gap-3 @2xl:flex-row @2xl:items-center">
            <ToggleGroup
                attr:aria-label="Topics"
                value=filter_values
                on_value_change=pick_topic
                travel=true
                indicator_class=THUMB
                class="bg-foreground/[0.04] flex-wrap rounded-xl p-1"
            >
                {filter_items}
            </ToggleGroup>
            <div class="relative w-full @2xl:ms-auto @2xl:w-60">
                <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" />
                <Input
                    attr:r#type="search"
                    attr:data-search="true"
                    attr:aria-label="Search posts"
                    attr:placeholder="Search posts"
                    attr:autocomplete="off"
                    value=query
                    on_value_change=search
                    class="ps-8"
                />
            </div>
        </div>
    }
    .into_any();
    let empty = view! {
        <Show when=move || is_empty.get()>
            <div class=EMPTY>
                <span class="keycap-3d flex size-10 items-center justify-center rounded-xl">
                    <SearchIcon class="text-muted-foreground size-5" />
                </span>
                <p class="text-sm font-medium text-balance">{empty_line}</p>
                <p class="text-muted-foreground max-w-sm text-[13px] text-pretty">
                    "Try a shorter word, or look through every topic."
                </p>
                <Button r#type="button" variant=ButtonVariant::Outline on_click=show_all>
                    "Show all posts"
                </Button>
            </div>
        </Show>
    }
    .into_any();
    let grid = view! {
        <Show when=move || !is_empty.get()>
            <PostGrid shown=shown_posts />
        </Show>
    }
    .into_any();
    let footer = view! {
        <Show when=move || !is_empty.get()>
            <div class="flex flex-col items-center gap-3">
                <p class="text-muted-foreground text-xs tabular-nums">
                    <WordRoll text=shown_line value=shown_value />
                </p>
                <Show when=has_more>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        on_click=load_more
                        class=load_class
                    >
                        "Load more posts"
                    </Button>
                </Show>
            </div>
        </Show>
    }
    .into_any();
    view! {
        <ClockGate is_active=session.is_in_view>
            <div node_ref=root class="bg-background text-foreground @container min-h-dvh w-full">
                <div class="mx-auto flex max-w-6xl flex-col px-4 py-8 @2xl:px-8 @2xl:py-12">
                    {header}
                    {featured_post}
                    <div class="flex flex-col gap-8">
                        {controls}
                        {empty}
                        {grid}
                        {footer}
                    </div>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
