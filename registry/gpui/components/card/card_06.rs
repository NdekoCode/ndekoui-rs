use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{PauseIcon, PlayIcon};
use ndekoui_gpui::motion::{InViewOptions, use_in_view_within};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::visibility::use_document_visible;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::card::Card;
use crate::components::ui::chat_motion::Swap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowTag {
    pub id: &'static str,
    pub label: &'static str,
    pub brand: Option<BrandSlug>,
}

const ROW_SECONDS: [u32; 3] = [52, 64, 58];

const MIN_TAGS_PER_HALF: usize = 8;

const IN_VIEW_AMOUNT: f64 = 0.3;

fn faded_edges_look() -> Look {
    Look::new()
        .mask_fade(Edge::Left, px(0.0), rems(3.0))
        .mask_fade(Edge::Right, px(0.0), rems(3.0))
}

fn track_look() -> Look {
    Look::new()
        .flex()
        .w_fit()
        .animate(Animation::Marquee)
        .group_hover("tags", |look| look.animation_paused())
}

fn half_look() -> Look {
    Look::new().flex().flex_shrink_0().gap_2().pr_2()
}

fn tag_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .flex()
        .h_7()
        .flex_shrink_0()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .px_2p5()
        .text_size(px(13.0))
        .whitespace_nowrap()
}

fn brand_tag_look() -> Look {
    Look::new().pl_1()
}

fn duration_of(row_index: usize) -> Look {
    let slot = row_index % ROW_SECONDS.len();
    let seconds = ROW_SECONDS[slot];
    Look::new().var("marquee-duration", seconds as f32 * 1000.0)
}

fn copies_of(tag_count: usize) -> usize {
    if tag_count == 0 {
        return 0;
    }
    MIN_TAGS_PER_HALF.div_ceil(tag_count)
}

fn direction_of(row_index: usize) -> Look {
    let remainder = row_index % 2;
    let is_odd_row = remainder == 1;
    if is_odd_row {
        return Look::new();
    }
    Look::new()
}

fn play_state_of(is_playing: bool) -> Look {
    if is_playing {
        return Look::new();
    }
    Look::new().animation_paused()
}

fn pause_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Play the tags";
    }
    "Pause the tags"
}

fn brand_look_of(has_brand: bool) -> Look {
    if has_brand {
        return brand_tag_look();
    }
    Look::new()
}

struct Tag {
    key: Key,
    tag: RowTag,
    is_copy: bool,
}

component!(Tag);

impl Tag {
    #[track_caller]
    pub fn new(tag: RowTag) -> Self {
        Self {
            key: Key::here(),
            tag,
            is_copy: false,
        }
    }

    pub fn is_copy(mut self, is_copy: bool) -> Self {
        self.is_copy = is_copy;
        self
    }
}

impl RenderOnce for Tag {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tag, is_copy, .. } = self;

        let has_brand = tag.brand.is_some();
        let brand_look = brand_look_of(has_brand);
        let looks = cn([tag_look(), brand_look]);
        div()
            .look(looks)
            .data("aria-hidden", is_copy)
            .when_some(tag.brand, |parent, brand| {
                parent.child(
                    BrandTile::new()
                        .look(Look::new().rounded_full())
                        .brand(brand),
                )
            })
            .child(tag.label)
    }
}

struct TagHalf {
    key: Key,
    tags: Vec<RowTag>,
    copies: usize,
    is_repeat: bool,
}

component!(TagHalf);

impl TagHalf {
    #[track_caller]
    pub fn new(tags: Vec<RowTag>) -> Self {
        Self {
            key: Key::here(),
            tags,
            copies: 0,
            is_repeat: false,
        }
    }

    pub fn copies(mut self, copies: usize) -> Self {
        self.copies = copies;
        self
    }

    pub fn is_repeat(mut self, is_repeat: bool) -> Self {
        self.is_repeat = is_repeat;
        self
    }
}

impl RenderOnce for TagHalf {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tags,
            copies,
            is_repeat,
            ..
        } = self;

        let mut drawn = Vec::new();
        for round in 0..copies {
            let is_later_round = round > 0;
            let is_copy = is_repeat || is_later_round;
            for tag in &tags {
                let key = format!("{round}-{}", tag.id);
                drawn.push((key, *tag, is_copy));
            }
        }
        div()
            .look(half_look())
            .role(Role::List)
            .data("aria-hidden", is_repeat)
            .children(
                drawn
                    .into_iter()
                    .map(|(key, tag, is_copy)| Tag::new(tag).key(key).is_copy(is_copy)),
            )
    }
}

struct TagRow {
    key: Key,
    tags: Vec<RowTag>,
    row_index: usize,
    is_playing: bool,
}

component!(TagRow);

impl TagRow {
    #[track_caller]
    pub fn new(tags: Vec<RowTag>) -> Self {
        Self {
            key: Key::here(),
            tags,
            row_index: 0,
            is_playing: false,
        }
    }

    pub fn row_index(mut self, row_index: usize) -> Self {
        self.row_index = row_index;
        self
    }

    pub fn is_playing(mut self, is_playing: bool) -> Self {
        self.is_playing = is_playing;
        self
    }
}

impl RenderOnce for TagRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tags,
            row_index,
            is_playing,
            ..
        } = self;

        let copies = copies_of(tags.len());
        let row_style = duration_of(row_index);
        let direction = direction_of(row_index);
        let play_state = play_state_of(is_playing);
        let looks = cn([track_look(), direction, play_state]);
        let repeated = tags.clone();
        div().look(Look::new().flex().overflow_hidden()).child(
            div()
                .look(cn([row_style, looks]))
                .child(TagHalf::new(tags).copies(copies).is_repeat(false))
                .child(TagHalf::new(repeated).copies(copies).is_repeat(true)),
        )
    }
}

struct TagRowsCard {
    key: Key,
    title: String,
    description: String,
    rows: Vec<Vec<RowTag>>,
}

component!(TagRowsCard);

impl TagRowsCard {
    #[track_caller]
    pub fn new(rows: Vec<Vec<RowTag>>) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            description: String::new(),
            rows,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }
}

impl RenderOnce for TagRowsCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            description,
            rows,
            ..
        } = self;

        let is_paused = use_signal(window, cx, || false);
        let view_options = InViewOptions {
            amount: IN_VIEW_AMOUNT,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, view_options);
        let is_visible = use_document_visible(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let paused = is_paused();
        let is_on_screen = view.is_in_view() && is_visible();
        let is_playing = is_on_screen && !paused;
        let pause_label = pause_label_of(paused);
        let swap_key = paused.to_string();
        let rows_look = cn([
            Look::new().flex().flex_col().gap_2().pt_5(),
            faded_edges_look(),
        ]);
        let card = Card::new()
            .look(
                Look::new()
                    .group("tags")
                    .w_full()
                    .gap_5()
                    .overflow_hidden()
                    .p_0(),
            )
            .role(Role::Group)
            .aria_label(title.clone())
            .child(
                div()
                    .look(rows_look)
                    .children(rows.into_iter().enumerate().map(|(row_index, tags)| {
                        TagRow::new(tags)
                            .key(row_index)
                            .row_index(row_index)
                            .is_playing(is_playing)
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_end()
                            .justify_between()
                            .gap_3()
                            .px_5()
                            .pb_5(),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .balance(),
                                    )
                                    .child(title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mt_1()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25)),
                                    )
                                    .child(description),
                            ),
                    )
                    .when(!should_reduce_motion(), |parent| {
                        parent.child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mr_neg_1p5()
                                        .mb_neg_1(),
                                )
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .aria_label(pause_label)
                                .on_click(move |_| is_paused.toggle())
                                .child(Swap::new().swap_key(swap_key).content(move || {
                                    Roots::new()
                                        .when(paused, |parent| parent.child(PlayIcon::new()))
                                        .when(!paused, |parent| parent.child(PauseIcon::new()))
                                })),
                        )
                    }),
            )
            .child(view.probe());
        html::tag()
            .look(Look::new().w_full())
            .on_focus_in(move |()| {
                if page::is_focus_visible() {
                    is_paused.set(true);
                }
            })
            .child(card)
    }
}

fn tag(id: &'static str, label: &'static str, brand: Option<BrandSlug>) -> RowTag {
    RowTag { id, label, brand }
}

fn rows() -> Vec<Vec<RowTag>> {
    vec![
        vec![
            tag("github", "GitHub", Some(BrandSlug::GitHub)),
            tag("linear", "Linear", Some(BrandSlug::Linear)),
            tag("notion", "Notion", Some(BrandSlug::Notion)),
            tag("figma", "Figma", Some(BrandSlug::Figma)),
            tag("sentry", "Sentry", Some(BrandSlug::Sentry)),
            tag("stripe", "Stripe", Some(BrandSlug::Stripe)),
            tag("vercel", "Vercel", Some(BrandSlug::Vercel)),
            tag("jira", "Jira", Some(BrandSlug::Jira)),
        ],
        vec![
            tag("commits", "Commits", None),
            tag("issues", "Issues", None),
            tag("designs", "Design files", None),
            tag("errors", "Errors", None),
            tag("payments", "Payments", None),
            tag("deploys", "Deploys", None),
            tag("meetings", "Meetings", None),
            tag("documents", "Documents", None),
        ],
        vec![
            tag(
                "calendar",
                "Google Calendar",
                Some(BrandSlug::GoogleCalendar),
            ),
            tag("zoom", "Zoom", Some(BrandSlug::Zoom)),
            tag("discord", "Discord", Some(BrandSlug::Discord)),
            tag("asana", "Asana", Some(BrandSlug::Asana)),
            tag("trello", "Trello", Some(BrandSlug::Trello)),
            tag("zapier", "Zapier", Some(BrandSlug::Zapier)),
            tag("gitlab", "GitLab", Some(BrandSlug::GitLab)),
            tag("hubspot", "HubSpot", Some(BrandSlug::HubSpot)),
        ],
    ]
}

pub struct Card06 {
    key: Key,
}

component!(Card06);
ndekoui_gpui::default_new!(Card06);

#[allow(dead_code)]
impl Card06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let kept = use_kept_height(window, cx);
        div()
            .look(
                cn([
                    Look::new().min_h(rems(15.25)).w_full().max_w_96(),
                    Look::new().min_h(kept.min_height()),
                ]),
            )
            .child(
                TagRowsCard::new(rows())
                    .title("One timeline for the tools your team already uses")
                    .description(
                        "Commits, issues, designs and payments land in the same place, in the order they happened.",
                    ),
            )
            .child(kept.probe())
    }
}
