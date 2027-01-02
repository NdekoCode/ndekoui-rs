use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowUpIcon, BookmarkIcon, InboxIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sparkline::TrendText;

use super::parts::panel::{ILLUSTRATIVE, Panel};

const ARRIVAL_MS: u64 = 6000;

fn story_look() -> Look {
    Look::new()
        .group("story")
        .flex()
        .gap_2()
        .px_2()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.translate_y(px(0.0)))
        .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0))
}

fn story_button_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .flex_col()
        .gap_1()
        .rounded(theme().radius_md)
        .px_2()
        .py_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn headline_look() -> Look {
    Look::new()
        .text_size(px(13.0))
        .line_height(rems(1.25))
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn empty_look() -> Look {
    Look::new()
        .flex()
        .h_48()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .px_6()
        .text_center()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Story {
    id: u32,
    symbol: &'static str,
    headline: &'static str,
    summary: &'static str,
    source: &'static str,
    age: &'static str,
    since: f64,
}

const LATE_STORY: Story = Story {
    id: 6,
    symbol: "HLDN",
    headline: "Halden Works raises its full year outlook after a strong autumn",
    summary: "Orders for the first three weeks of December already match the whole of last December.",
    source: "Marlow Wire",
    age: "Just now",
    since: 0.12,
};

const STORIES: [Story; 5] = [
    Story {
        id: 5,
        symbol: "KAIO",
        headline: "Kaio Robotics wins a ten year contract with three ports",
        summary: "The first forty cranes start in March. The company keeps its margin forecast.",
        source: "Marlow Wire",
        age: "18 min ago",
        since: 3.84,
    },
    Story {
        id: 4,
        symbol: "NVRA",
        headline: "Novera Grid delays its second wind farm by six months",
        summary: "A supplier missed two deliveries of cable. The budget does not change.",
        source: "The Ledgerman",
        age: "42 min ago",
        since: -2.31,
    },
    Story {
        id: 3,
        symbol: "HLDN",
        headline: "Halden Works names a new head of its rail division",
        summary: "Odile Marchetti ran the northern plants for seven years.",
        source: "The Ledgerman",
        age: "2 h ago",
        since: 0.44,
    },
    Story {
        id: 2,
        symbol: "KAIO",
        headline: "Two analysts lift their price target for Kaio Robotics",
        summary: "Both point to service income, which now makes a third of sales.",
        source: "Quayside Research",
        age: "3 h ago",
        since: 1.27,
    },
    Story {
        id: 1,
        symbol: "NVRA",
        headline: "Regulator opens a review of grid fees",
        summary: "The answer is due in spring. Four operators are concerned.",
        source: "Marlow Wire",
        age: "5 h ago",
        since: -0.9,
    },
];

fn filter_segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "All"),
        Segment::new("HLDN", "HLDN"),
        Segment::new("KAIO", "KAIO"),
        Segment::new("NVRA", "NVRA"),
        Segment::new("saved", "Saved"),
    ]
}

fn shown_stories_of(stories: &[Story], saved: &[u32], filter: &str) -> Vec<Story> {
    stories
        .iter()
        .filter(|story| match filter {
            "all" => true,
            "saved" => saved.contains(&story.id),
            symbol => story.symbol == symbol,
        })
        .copied()
        .collect()
}

fn toggled(known: &[u32], id: u32) -> Vec<u32> {
    let mut next = known.to_vec();
    if next.contains(&id) {
        next.retain(|other| *other != id);
    } else {
        next.push(id);
    }
    next
}

fn headline_look_of(is_read: bool) -> Look {
    if is_read {
        return cn([
            headline_look(),
            Look::new().text_color(theme().muted_foreground),
        ]);
    }
    cn([headline_look(), Look::new().font_weight(FontWeight::MEDIUM)])
}

fn bookmark_look_of(is_saved: bool) -> Look {
    if is_saved {
        return Look::new()
            .text_color(theme().primary)
            .size_3p5()
            .using(|look, vars| look.fill(vars.current()));
    }
    Look::new().text_color(theme().muted_foreground).size_3p5()
}

fn save_label_of(is_saved: bool, story: &Story) -> String {
    let headline = story.headline;
    if is_saved {
        return format!("Remove from saved: {headline}");
    }
    format!("Save for later: {headline}")
}

fn unread_words_of(count: usize) -> String {
    if count == 0 {
        return "All read".to_string();
    }
    format!("{count} unread")
}

fn unread_count_of(stories: &[Story], read: &[u32]) -> usize {
    stories
        .iter()
        .filter(|story| !read.contains(&story.id))
        .count()
}

struct StoryRow {
    key: Key,
    story: Story,
    is_open: bool,
    is_read: bool,
    is_saved: bool,
    on_open: EventHandler<u32>,
    on_save: EventHandler<u32>,
}

component!(StoryRow);

impl StoryRow {
    #[track_caller]
    pub fn new(story: Story) -> Self {
        Self {
            key: Key::here(),
            story,
            is_open: false,
            is_read: false,
            is_saved: false,
            on_open: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn is_read(mut self, is_read: bool) -> Self {
        self.is_read = is_read;
        self
    }

    pub fn is_saved(mut self, is_saved: bool) -> Self {
        self.is_saved = is_saved;
        self
    }

    pub fn on_open(mut self, on_open: impl Fn(u32) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(u32) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }
}

impl RenderOnce for StoryRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            story,
            is_open,
            is_read,
            is_saved,
            on_open,
            on_save,
            ..
        } = self;

        div()
            .look(story_look())
            .child(
                html::button()
                    .look(story_button_look())
                    .aria_expanded(is_open)
                    .on_click({
                        let story = story.clone();
                        move |_| on_open.call(story.id)
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_2()
                                    .gap_y_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                Badge::new()
                                    .variant(BadgeVariant::Outline)
                                    .child(story.symbol),
                            )
                            .child(div().child(story.source))
                            .child(div().child(story.age)),
                    )
                    .child(
                        div()
                            .look(headline_look_of(is_read))
                            .when(!is_read, |parent| {
                                parent.child(div().look(Look::new().sr_only()).child("Unread. "))
                            })
                            .child(story.headline),
                    )
                    .child(
                        AnimatedSize::new()
                            .r#as(AnimatedSizeAs::Span)
                            .when(is_open, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .block()
                                                .pb_1()
                                                .text_size(px(13.0)),
                                        )
                                        .child(story.summary),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                TrendText::new()
                                    .look(Look::new().text_xs().line_height(rems(1.0)))
                                    .value(story.since),
                            )
                            .child("since this story"),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().mt_2().flex_shrink_0())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_pressed(is_saved)
                    .aria_label(save_label_of(is_saved, &story))
                    .on_click(move |_| on_save.call(story.id))
                    .child(BookmarkIcon::new().look(bookmark_look_of(is_saved))),
            )
    }
}

pub struct Trading20 {
    key: Key,
}

component!(Trading20);
ndekoui_gpui::default_new!(Trading20);

#[allow(dead_code)]
impl Trading20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading20 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stories = use_signal(window, cx, || STORIES.to_vec());
        let waiting = use_signal(window, cx, || None::<Story>);
        let filter = use_signal(window, cx, || "all".to_string());
        let read = use_signal(window, cx, || vec![1_u32, 2]);
        let saved = use_signal(window, cx, || vec![3_u32]);
        let open = use_signal(window, cx, || None::<u32>);
        use_cleanup_effect(window, cx, {
            let waiting = waiting.clone();
            move || {
                let timer = start_timeout(
                    {
                        let waiting = waiting.clone();
                        move || waiting.set(Some(LATE_STORY))
                    },
                    ARRIVAL_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let shown = shown_stories_of(&stories.read(), &saved.read(), &filter.read());
        let unread = unread_count_of(&stories.read(), &read.read());
        let open_story = {
            let open = open.clone();
            let read = read.clone();
            move |id: u32| {
                let is_same = open() == Some(id);
                if is_same {
                    open.set(None);
                    return;
                }
                open.set(Some(id));
                let is_new = !read.peek().contains(&id);
                if is_new {
                    read.write().push(id);
                }
            }
        };
        let save_story = {
            let saved = saved.clone();
            move |id: u32| {
                let next = toggled(&saved.peek(), id);
                saved.set(next);
            }
        };
        Panel::new()
            .look(Look::new().max_w(rems(28.0)))
            .title("News on your symbols")
            .note(ILLUSTRATIVE)
            .actions(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(unread_words_of(unread))
                    .into_any_element(),
            )
            .child(
                div().look(Look::new().px_4().pb_2()).child(
                    Segments::new()
                        .look(Look::new().w_full())
                        .value(filter())
                        .segments(filter_segments())
                        .label("Stories shown")
                        .on_value_change({
                            let filter = filter.clone();
                            move |id: String| filter.set(id)
                        }),
                ),
            )
            .child(
                div()
                    .look(Look::new())
                    .role(Role::Status)
                    .child(AnimatedSize::new().when_some(waiting(), |parent, story| {
                        parent.child(
                            div()
                                .look(Look::new().flex().justify_center().px_4().py_1())
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .on_click({
                                            let filter = filter.clone();
                                            move |_| {
                                                waiting.set(None);
                                                filter.set("all".to_string());
                                                stories.write().insert(0, story);
                                            }
                                        })
                                        .child(ArrowUpIcon::new().look(Look::new().size_3p5()))
                                        .child("Show 1 new story"),
                                ),
                        )
                    })),
            )
            .map(|parent| {
                if shown.is_empty() {
                    return parent.child(
                        div()
                            .look(empty_look())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .size_9()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_lg),
                                    )
                                    .child(InboxIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Nothing saved yet"),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| filter.set("all".to_string()))
                                    .child("Back to all stories"),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().pb_2())
                        .role(Role::List)
                        .children(shown.into_iter().map(|story| {
                            StoryRow::new(story)
                                .key(story.id.to_string())
                                .is_open(open() == Some(story.id))
                                .is_read(read.read().contains(&story.id))
                                .is_saved(saved.read().contains(&story.id))
                                .on_open(open_story)
                                .on_save(save_story)
                        })),
                )
            })
    }
}
