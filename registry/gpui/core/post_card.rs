use std::ops::Range;

use gpui::{ClickEvent, HighlightStyle, Role, StyledText};
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::icons::{
    BadgeCheckIcon, BookmarkIcon, HeartIcon, Icon, MessageCircleIcon, RepeatIcon,
};
use ndekoui_gpui::number_format::{Notation, NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::{Avatar, AvatarImage};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PostAuthor {
    pub name: String,
    pub handle: String,
    pub avatar: Option<String>,
    pub verified: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostMedia {
    pub src: String,
    pub alt: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PostCounts {
    pub replies: Option<u32>,
    pub reposts: Option<u32>,
    pub likes: Option<u32>,
    pub bookmarks: Option<u32>,
    pub views: Option<u32>,
}

#[derive(Clone, Copy)]
struct Stat {
    icon: Icon,
    count: u32,
    singular: &'static str,
    plural: &'static str,
}

const MAX_MEDIA: usize = 4;

const COMPACT: NumberFormatOptions = NumberFormatOptions {
    notation: Notation::Compact,
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn stat_of(
    icon: Icon,
    count: Option<u32>,
    singular: &'static str,
    plural: &'static str,
) -> Option<Stat> {
    let count = count?;
    Some(Stat {
        icon,
        count,
        singular,
        plural,
    })
}

fn stats_of(counts: PostCounts) -> Vec<Stat> {
    let stats = [
        stat_of(MessageCircleIcon, counts.replies, "reply", "replies"),
        stat_of(RepeatIcon, counts.reposts, "repost", "reposts"),
        stat_of(HeartIcon, counts.likes, "like", "likes"),
        stat_of(BookmarkIcon, counts.bookmarks, "bookmark", "bookmarks"),
    ];
    stats.into_iter().flatten().collect()
}

fn compact_of(count: u32) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &COMPACT);
    let Ok(format) = format else {
        return count.to_string();
    };
    format.format(f64::from(count))
}

fn spoken_count_of(stat: &Stat) -> String {
    let count = stat.count;
    if count == 1 {
        let singular = stat.singular;
        return format!("1 {singular}");
    }
    let plural = stat.plural;
    format!("{count} {plural}")
}

fn spoken_views_of(views: u32) -> &'static str {
    if views == 1 {
        return "view";
    }
    "views"
}

fn is_word_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

fn is_link_character(character: char) -> bool {
    !character.is_whitespace()
}

fn leading_length(text: &str, is_kept: fn(char) -> bool) -> usize {
    let end = text.find(|character| !is_kept(character));
    end.unwrap_or(text.len())
}

fn marked_length(text: &str, marker: &str, is_kept: fn(char) -> bool) -> Option<usize> {
    let rest = text.strip_prefix(marker)?;
    let length = leading_length(rest, is_kept);
    if length == 0 {
        return None;
    }
    Some(marker.len() + length)
}

fn highlight_length(text: &str) -> Option<usize> {
    let mention = marked_length(text, "@", is_word_character);
    let tag = marked_length(text, "#", is_word_character);
    let link = marked_length(text, "http://", is_link_character);
    let secure_link = marked_length(text, "https://", is_link_character);
    mention.or(tag).or(link).or(secure_link)
}

/// Where the mentions, the tags and the links are in the text.
fn highlights_of(text: &str) -> Vec<Range<usize>> {
    let mut highlights = Vec::new();
    let mut position = 0;
    while let Some(character) = text[position..].chars().next() {
        let Some(length) = highlight_length(&text[position..]) else {
            position += character.len_utf8();
            continue;
        };
        let end = position + length;
        highlights.push(position..end);
        position = end;
    }
    highlights
}

fn is_time_of_day(hour: u32, minute: u32, second: u32) -> bool {
    let has_hour = hour < 24;
    let has_minute = minute < 60;
    let has_second = second < 60;
    has_hour && has_minute && has_second
}

fn clock_of(text: &str) -> Option<(u32, u32)> {
    let mut pieces = text.splitn(3, ':');
    let hour = pieces.next()?.parse().ok()?;
    let minute = pieces.next()?.parse().ok()?;
    let seconds = pieces.next().unwrap_or("0");
    let (second_text, _) = seconds.split_once('.').unwrap_or((seconds, "0"));
    let second = second_text.parse().ok()?;
    if !is_time_of_day(hour, minute, second) {
        return None;
    }
    Some((hour, minute))
}

fn twelve_hour_of(hour: u32) -> (u32, &'static str) {
    let shown = match hour % 12 {
        0 => 12,
        other => other,
    };
    if hour < 12 {
        return (shown, "AM");
    }
    (shown, "PM")
}

fn short_day_of(date: CalendarDate) -> String {
    let month_index = date.month().saturating_sub(1) as usize;
    let month = MONTHS.get(month_index).copied().unwrap_or_default();
    let day = date.day();
    let year = date.year();
    format!("{month} {day}, {year}")
}

fn moment_in_utc(text: &str) -> Option<String> {
    let (day_text, clock_text) = text.split_once('T').unwrap_or((text, "00:00Z"));
    let date = CalendarDate::parse_iso(day_text)?;
    let (hour, minute) = clock_of(clock_text.strip_suffix('Z')?)?;
    let short_day = short_day_of(date);
    let (shown_hour, half) = twelve_hour_of(hour);
    Some(format!("{shown_hour}:{minute:02} {half} · {short_day}"))
}

fn root_look() -> Look {
    let theme = theme();
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0));
    Look::new()
        .w_full()
        .max_w(rems(32.0))
        .rounded(theme.radius_xl)
        .bg(theme.card)
        .p_4()
        .text_color(theme.card_foreground)
        .hairline_ring()
        .ring_color(theme.border)
        .shadow_css(&[shade])
}

fn link_look() -> Look {
    let theme = theme();
    Look::new()
        .rounded(px(4.0))
        .cursor_pointer()
        .hover(|look| look.text_color(theme.foreground).underline())
        .focus_visible(|look| look.ring(px(3.0), theme.ring.opacity(0.25)))
}

fn post_header(author: PostAuthor) -> impl IntoElement {
    let theme = theme();
    let PostAuthor {
        name,
        handle,
        avatar,
        verified,
    } = author;
    let image = avatar.map(|src| AvatarImage::new().src(src).alt(""));
    let portrait = Avatar::new()
        .look(Look::new().size_10())
        .seed(name.clone())
        .children(image);
    let name = div()
        .truncate()
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .child(name);
    let name = div()
        .flex()
        .min_w_0()
        .items_center()
        .gap_1()
        .child(name)
        .when(verified, |name| {
            let badge = Look::new()
                .size_4()
                .flex_shrink_0()
                .text_color(theme.primary_ink);
            let spoken = div().look(Look::new().sr_only()).child("Verified account");
            name.child(BadgeCheckIcon::new().look(badge)).child(spoken)
        });
    let handle = div()
        .truncate()
        .text_size(px(13.0))
        .text_color(theme.muted_foreground)
        .child(format!("@{handle}"));
    let names = div().flex().min_w_0().flex_col().child(name).child(handle);
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(portrait)
        .child(names)
}

fn post_text(text: SharedString) -> impl IntoElement {
    let ink = HighlightStyle {
        color: Some(theme().primary_ink),
        ..HighlightStyle::default()
    };
    let highlights = highlights_of(&text);
    let highlights = highlights.into_iter().map(move |range| (range, ink));
    div()
        .mt_3()
        .text_sm()
        .line_height(relative(1.625))
        .child(breaking(
            text.clone(),
            StyledText::new(text).with_highlights(highlights),
        ))
}

fn picture(media: PostMedia) -> impl IntoElement {
    let cover = Look::new()
        .w_full()
        .flex_1()
        .min_h_0()
        .bg(theme().muted)
        .object_fit(ObjectFit::Cover);
    img(SharedString::from(media.src))
        .look(cover)
        .id(SharedString::from(media.alt.clone()))
        .role(Role::Image)
        .aria_label(media.alt)
}

/// One picture fills the frame, two share it, and the next ones stack up on the right.
fn post_media(media: Vec<PostMedia>) -> impl IntoElement {
    let mut left = Vec::new();
    let mut right = Vec::new();
    let count = media.len().min(MAX_MEDIA);
    for (index, item) in media.into_iter().take(MAX_MEDIA).enumerate() {
        let is_third_of_four = count == MAX_MEDIA && index == 2;
        let is_on_left = index == 0 || is_third_of_four;
        let picture = picture(item);
        if is_on_left {
            left.push(picture);
        } else {
            right.push(picture);
        }
    }
    let has_right = !right.is_empty();
    let column = Look::new()
        .flex()
        .flex_1()
        .flex_basis(px(0.0))
        .flex_col()
        .min_w_0()
        .gap_0p5();
    let frame = Look::new()
        .mt_3()
        .flex()
        .w_full()
        .aspect_ratio(16.0 / 9.0)
        .gap_0p5()
        .overflow_hidden()
        .rounded(theme().radius_lg);
    div()
        .look(frame)
        .child(div().look(column.clone()).children(left))
        .when(has_right, |frame| {
            frame.child(div().look(column).children(right))
        })
}

fn stat_item(stat: Stat) -> impl IntoElement {
    let spoken = spoken_count_of(&stat);
    let icon = stat.icon.draw().look(Look::new().size_4());
    let count = div()
        .look(Look::new().tabular())
        .child(compact_of(stat.count));
    div()
        .id(stat.plural)
        .role(Role::ListItem)
        .aria_label(spoken)
        .flex()
        .items_center()
        .gap_1p5()
        .text_size(px(13.0))
        .text_color(theme().muted_foreground)
        .child(icon)
        .child(count)
}

struct PostTime {
    key: Key,
    date: SharedString,
    href: Option<SharedString>,
}

component!(PostTime);

impl RenderOnce for PostTime {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = use_focus_handle(window, cx);
        let shown = moment_in_utc(&self.date);
        let shown = shown.map_or(self.date, SharedString::from);
        let Some(href) = self.href else {
            return div().child(shown).into_any_element();
        };
        let leads_out = href.contains(':');
        div()
            .id("time")
            .role(Role::Link)
            .track_focus(&focus.tab_stop(true))
            .look(link_look())
            .on_click(move |_: &ClickEvent, _, cx| {
                if leads_out {
                    cx.open_url(&href);
                }
            })
            .child(shown)
            .into_any_element()
    }
}

pub struct PostCard {
    key: Key,
    author: PostAuthor,
    text: SharedString,
    date: SharedString,
    media: Vec<PostMedia>,
    counts: PostCounts,
    href: Option<SharedString>,
    look: Look,
}

component!(PostCard);
ndekoui_gpui::default_new!(PostCard);

impl PostCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            author: PostAuthor::default(),
            text: SharedString::default(),
            date: SharedString::default(),
            media: Vec::new(),
            counts: PostCounts::default(),
            href: None,
            look: Look::new(),
        }
    }

    pub fn author(mut self, author: PostAuthor) -> Self {
        self.author = author;
        self
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn date(mut self, date: impl Into<SharedString>) -> Self {
        self.date = date.into();
        self
    }

    pub fn media(mut self, media: Vec<PostMedia>) -> Self {
        self.media = media;
        self
    }

    pub fn counts(mut self, counts: PostCounts) -> Self {
        self.counts = counts;
        self
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PostCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let theme = theme();
        let has_media = !self.media.is_empty();
        let stats = stats_of(self.counts);
        let has_stats = !stats.is_empty();
        let time = PostTime {
            key: Key::here(),
            date: self.date,
            href: self.href,
        };
        let views = self.counts.views.map(|views| {
            let count = Look::new()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.foreground)
                .tabular();
            div()
                .flex()
                .gap_1()
                .child("·")
                .child(div().look(count).child(compact_of(views)))
                .child(spoken_views_of(views))
        });
        let facts = div()
            .mt_3()
            .flex()
            .flex_wrap()
            .gap_1()
            .text_size(px(13.0))
            .text_color(theme.muted_foreground)
            .child(time)
            .children(views);
        div()
            .id("post")
            .role(Role::Article)
            .look(cn([root_look(), self.look]))
            .child(post_header(self.author))
            .child(post_text(self.text))
            .when(has_media, |post| post.child(post_media(self.media)))
            .child(facts)
            .when(has_stats, |post| {
                let stats = stats.into_iter().map(stat_item);
                let list = div()
                    .id("stats")
                    .role(Role::List)
                    .mt_3()
                    .flex()
                    .items_center()
                    .gap_6()
                    .children(stats);
                post.child(list)
            })
    }
}
