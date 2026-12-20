use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::icons::{
    BadgeCheckIcon, BookmarkIcon, HeartIcon, Icon, IconProps, MessageCircleIcon, RepeatIcon,
};
use ndekoui_dioxus::number_format::{Notation, NumberFormat, NumberFormatOptions, NumberLocale};

use crate::components::ui::avatar::{Avatar, AvatarImage};

/// Who wrote the post.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PostAuthor {
    pub name: String,
    /// The account's name, without its `@`.
    pub handle: String,
    /// The address of the picture. A gradient drawn from the name stands in
    /// for a missing one.
    pub avatar: Option<String>,
    pub verified: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostMedia {
    pub src: String,
    pub alt: String,
}

/// The figures under the post. The ones left out are not drawn.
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

/// A piece of the post, coloured when it is a mention, a tag or a link.
#[derive(Clone, Debug, PartialEq, Eq)]
struct TextPart {
    text: String,
    is_highlight: bool,
}

/// The moment of the post, as the card and its `<time>` write it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PostMoment {
    machine: String,
    shown: String,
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

const ROOT_CLASS: &str = "bg-card text-card-foreground hairline-ring ring-border w-full max-w-lg rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const LINK_CLASS: &str = "hover:text-foreground focus-visible:ring-ring/25 rounded-sm underline-offset-4 outline-none hover:underline focus-visible:ring-3";

const MEDIA_CLASS: &str = "bg-muted size-full object-cover";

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

/// The cells each picture covers, out of two rows of two.
fn media_span_of(count: usize, index: usize) -> &'static str {
    match (count, index) {
        (1, _) => "col-span-2 row-span-2",
        (2, _) | (3, 0) => "row-span-2",
        _ => "",
    }
}

fn is_word_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

fn is_link_character(character: char) -> bool {
    !character.is_whitespace()
}

/// The start of `text` made of characters `is_kept` accepts.
fn leading_length(text: &str, is_kept: fn(char) -> bool) -> usize {
    let end = text.find(|character| !is_kept(character));
    end.unwrap_or(text.len())
}

/// How many bytes of `text` its opening `marker` and what follows it take,
/// or nothing without both.
fn marked_length(text: &str, marker: &str, is_kept: fn(char) -> bool) -> Option<usize> {
    let rest = text.strip_prefix(marker)?;
    let length = leading_length(rest, is_kept);
    if length == 0 {
        return None;
    }
    Some(marker.len() + length)
}

/// The length of the mention, the tag or the link `text` opens with.
fn highlight_length(text: &str) -> Option<usize> {
    let mention = marked_length(text, "@", is_word_character);
    let tag = marked_length(text, "#", is_word_character);
    let link = marked_length(text, "http://", is_link_character);
    let secure_link = marked_length(text, "https://", is_link_character);
    mention.or(tag).or(link).or(secure_link)
}

fn push_part(parts: &mut Vec<TextPart>, text: &str, is_highlight: bool) {
    if text.is_empty() {
        return;
    }
    parts.push(TextPart {
        text: text.to_string(),
        is_highlight,
    });
}

fn text_parts_of(text: &str) -> Vec<TextPart> {
    let mut parts = Vec::new();
    let mut plain_start = 0;
    let mut position = 0;
    while let Some(character) = text[position..].chars().next() {
        let Some(length) = highlight_length(&text[position..]) else {
            position += character.len_utf8();
            continue;
        };
        let end = position + length;
        push_part(&mut parts, &text[plain_start..position], false);
        push_part(&mut parts, &text[position..end], true);
        plain_start = end;
        position = end;
    }
    push_part(&mut parts, &text[plain_start..], false);
    parts
}

fn is_time_of_day(hour: u32, minute: u32, second: u32) -> bool {
    let has_hour = hour < 24;
    let has_minute = minute < 60;
    let has_second = second < 60;
    has_hour && has_minute && has_second
}

/// The hour, the minute, the second and the millisecond of `09:42`,
/// `09:42:00` or `09:42:00.000`.
fn clock_of(text: &str) -> Option<(u32, u32, u32, u32)> {
    let mut pieces = text.splitn(3, ':');
    let hour = pieces.next()?.parse().ok()?;
    let minute = pieces.next()?.parse().ok()?;
    let seconds = pieces.next().unwrap_or("0");
    let (second_text, fraction) = seconds.split_once('.').unwrap_or((seconds, "0"));
    let second = second_text.parse().ok()?;
    let padded: String = fraction.chars().chain("00".chars()).take(3).collect();
    let millisecond = padded.parse().ok()?;
    if !is_time_of_day(hour, minute, second) {
        return None;
    }
    Some((hour, minute, second, millisecond))
}

/// The hour on a twelve-hour clock, and its half of the day.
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

/// Reads `2026-10-14` or `2026-10-14T09:42:00Z`, a moment in UTC.
fn moment_in_utc(text: &str) -> Option<PostMoment> {
    let (day_text, clock_text) = text.split_once('T').unwrap_or((text, "00:00Z"));
    let date = CalendarDate::parse_iso(day_text)?;
    let (hour, minute, second, millisecond) = clock_of(clock_text.strip_suffix('Z')?)?;
    let iso_day = date.iso_string();
    let short_day = short_day_of(date);
    let (shown_hour, half) = twelve_hour_of(hour);
    Some(PostMoment {
        machine: format!("{iso_day}T{hour:02}:{minute:02}:{second:02}.{millisecond:03}Z"),
        shown: format!("{shown_hour}:{minute:02} {half} · {short_day}"),
    })
}

/// The moment of the post, or `text` as it is when it is not one in UTC.
fn moment_of(text: &str) -> PostMoment {
    let moment = moment_in_utc(text);
    moment.unwrap_or_else(|| PostMoment {
        machine: text.to_string(),
        shown: text.to_string(),
    })
}

/// A post from a social network, drawn as a card: its author, its text with
/// the mentions, the tags and the links coloured, up to four pictures, and
/// its figures.
#[component]
pub fn PostCard(
    /// Who wrote the post.
    author: PostAuthor,
    /// The post. Its line breaks are kept.
    #[props(into)]
    text: String,
    /// When it was posted, as an ISO moment in UTC: `2026-10-14T09:42:00Z`.
    #[props(into)]
    date: String,
    /// The pictures of the post. The first four are drawn.
    #[props(default)]
    media: Vec<PostMedia>,
    /// The figures under the post.
    #[props(default)]
    counts: PostCounts,
    /// Where the moment of the post links to.
    #[props(into)]
    href: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);
    let has_media = !media.is_empty();
    let stats = stats_of(counts);
    let has_stats = !stats.is_empty();

    rsx! {
        article { class: root_class, ..attributes,
            PostHeader { author }
            p { class: "mt-3 text-sm leading-relaxed text-pretty whitespace-pre-line",
                for part in text_parts_of(&text) {
                    if part.is_highlight {
                        span { class: "text-primary-ink", "{part.text}" }
                    } else {
                        "{part.text}"
                    }
                }
            }
            if has_media {
                PostMediaGrid { media }
            }
            footer {
                p { class: "text-muted-foreground mt-3 text-[13px]",
                    PostTime { date, href }
                    if let Some(views) = counts.views {
                        " · "
                        span { class: "text-foreground font-medium tabular-nums",
                            {compact_of(views)}
                        }
                        " {spoken_views_of(views)}"
                    }
                }
                if has_stats {
                    ul { class: "mt-3 flex items-center gap-6",
                        for stat in stats {
                            {stat_item(stat)}
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn PostHeader(author: PostAuthor) -> Element {
    let PostAuthor {
        name,
        handle,
        avatar,
        verified,
    } = author;

    rsx! {
        header { class: "flex items-center gap-3",
            Avatar { class: "size-10", seed: name.clone(),
                if let Some(src) = avatar {
                    AvatarImage { src, alt: "" }
                }
            }
            div { class: "flex min-w-0 flex-col",
                span { class: "flex min-w-0 items-center gap-1",
                    span { class: "truncate text-sm font-semibold", "{name}" }
                    if verified {
                        BadgeCheckIcon { class: "text-primary-ink size-4 shrink-0" }
                        span { class: "sr-only", "Verified account" }
                    }
                }
                span { class: "text-muted-foreground truncate text-[13px]", "@{handle}" }
            }
        }
    }
}

#[component]
fn PostMediaGrid(media: Vec<PostMedia>) -> Element {
    let count = media.len().min(MAX_MEDIA);
    let shown = media.into_iter().take(MAX_MEDIA).enumerate();

    rsx! {
        div { class: "mt-3 grid aspect-video grid-cols-2 grid-rows-2 gap-0.5 overflow-hidden rounded-lg",
            for (index , item) in shown {
                img {
                    key: "{item.src}",
                    src: item.src,
                    alt: item.alt,
                    loading: "lazy",
                    class: cn(&[MEDIA_CLASS, media_span_of(count, index)]),
                }
            }
        }
    }
}

#[component]
fn PostTime(date: String, href: Option<String>) -> Element {
    let PostMoment { machine, shown } = moment_of(&date);
    let timestamp = rsx! {
        time { datetime: machine, {shown} }
    };
    let Some(href) = href else {
        return timestamp;
    };

    rsx! {
        a { href, class: LINK_CLASS, {timestamp} }
    }
}

/// One figure, with its words for screen readers.
fn stat_item(stat: Stat) -> Element {
    let icon_props = IconProps {
        class: Some("size-4".to_string()),
        ..Default::default()
    };

    rsx! {
        li {
            key: "{stat.plural}",
            class: "text-muted-foreground flex items-center gap-1.5 text-[13px]",
            {(stat.icon)(icon_props)}
            span { aria_hidden: "true", class: "tabular-nums", {compact_of(stat.count)} }
            span { class: "sr-only", {spoken_count_of(&stat)} }
        }
    }
}
