use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chip::Chip;
use crate::components::ui::wash::Wash;

use super::cover::{Cover, CoverSize};
use super::data::{Post, topic_of};

const LINK: &str = "group flex h-full rounded-xl transition-[background-color,scale] duration-150 ease-(--ease-out-strong) active:scale-[0.97]";

const CARD_LINK: &str = "hover:bg-foreground/[0.03] flex-col gap-3 p-2";

const FEATURED_LINK: &str =
    "flex-col gap-4 p-2 active:scale-[0.99] @3xl:grid @3xl:grid-cols-[1.1fr_1fr] @3xl:gap-6";

const FEATURED: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] relative isolate rounded-2xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn topic_line_of(post: &'static Post) -> Element {
    let topic = topic_of(post.topic);
    let color = series_color_of(topic.series);
    rsx! {
        p { class: "flex items-center gap-2 text-xs",
            Chip { color, "{topic.label}" }
            span { class: "text-muted-foreground tabular-nums", "{post.minutes} min read" }
        }
    }
}

fn byline_of(post: &'static Post) -> Element {
    rsx! {
        p { class: "flex min-w-0 items-center gap-2 text-xs",
            Avatar { seed: post.author, class: "size-5" }
            span { class: "truncate", "{post.author}" }
            span { aria_hidden: "true", class: "text-muted-foreground", "·" }
            time {
                datetime: post.iso_date,
                class: "text-muted-foreground shrink-0",
                "{post.date}"
            }
        }
    }
}

/// A post of the grid: its cover, topic and reading time, title, excerpt and byline, all one link.
#[component]
pub fn PostCard(post: &'static Post) -> Element {
    let link_class = cn(&[LINK, CARD_LINK, FOCUS_RING]);
    rsx! {
        article { class: "h-full",
            a { href: post.href, class: link_class,
                Cover { topic: post.topic, seed: post.id }
                div { class: "flex flex-1 flex-col gap-2 px-1 pb-1",
                    {topic_line_of(post)}
                    h3 { class: "text-base font-semibold text-balance", "{post.title}" }
                    p { class: "text-muted-foreground line-clamp-3 text-[13px] text-pretty",
                        "{post.excerpt}"
                    }
                    div { class: "mt-auto pt-1", {byline_of(post)} }
                }
            }
        }
    }
}

/// The newest post, set apart on a washed card with a wider cover.
#[component]
pub fn FeaturedPost(post: &'static Post) -> Element {
    let link_class = cn(&[LINK, FEATURED_LINK, FOCUS_RING]);
    rsx! {
        article { class: FEATURED,
            Wash {}
            a { href: post.href, class: link_class,
                Cover {
                    topic: post.topic,
                    seed: post.id,
                    size: CoverSize::Featured,
                }
                div { class: "flex flex-col gap-3 px-2 pb-2 @3xl:py-6 @3xl:pe-6",
                    p { class: "text-primary-ink text-xs font-medium", "Latest post" }
                    {topic_line_of(post)}
                    h2 { class: "text-xl font-semibold text-balance @3xl:text-2xl",
                        "{post.title}"
                    }
                    p { class: "text-muted-foreground text-sm text-pretty", "{post.excerpt}" }
                    div { class: "mt-auto pt-2", {byline_of(post)} }
                }
            }
        }
    }
}
