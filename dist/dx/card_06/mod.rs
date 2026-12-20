use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon};
use ndekoui_dioxus::visibility::use_document_visible;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::use_kept_height::use_kept_height;
use crate::components::brand_logos::BrandSlug;
use crate::components::brand_tile::BrandTile;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::card::Card;
use crate::components::chat_motion::Swap;

use self::parts::keys::{use_in_view, use_keyboard_arrival};

/// One tag of a row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowTag {
    pub id: &'static str,
    pub label: &'static str,
    /// A known product wears its own mark. Leave it out for a plain tag.
    pub brand: Option<BrandSlug>,
}

/// One full turn of a row, in seconds. Each row has its own, so two rows
/// never move as one.
const ROW_SECONDS: [u32; 3] = [52, 64, 58];

/// A row holds at least this many tags per half, so a short list still
/// fills the card from edge to edge.
const MIN_TAGS_PER_HALF: usize = 8;

/// The share of the card on screen that starts the rows.
const IN_VIEW_AMOUNT: f64 = 0.3;

const FADED_EDGES: &str = "[mask-image:linear-gradient(to_right,transparent,black_3rem,black_calc(100%_-_3rem),transparent)]";

const TRACK: &str = "flex w-max animate-marquee group-hover/tags:[animation-play-state:paused]";

const HALF: &str = "flex shrink-0 gap-2 pe-2";

const TAG: &str = "bg-foreground/[0.05] inline-flex h-7 shrink-0 items-center gap-1.5 rounded-full px-2.5 text-[13px] whitespace-nowrap";

const BRAND_TAG: &str = "ps-1";

fn duration_of(row_index: usize) -> String {
    let slot = row_index % ROW_SECONDS.len();
    let seconds = ROW_SECONDS[slot];
    format!("--marquee-duration:{seconds}s")
}

fn copies_of(tag_count: usize) -> usize {
    if tag_count == 0 {
        return 0;
    }
    MIN_TAGS_PER_HALF.div_ceil(tag_count)
}

fn direction_of(row_index: usize) -> &'static str {
    let remainder = row_index % 2;
    let is_odd_row = remainder == 1;
    if is_odd_row {
        return "[animation-direction:reverse]";
    }
    ""
}

fn play_state_of(is_playing: bool) -> &'static str {
    if is_playing {
        return "";
    }
    "[animation-play-state:paused]"
}

fn pause_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Play the tags";
    }
    "Pause the tags"
}

fn brand_class_of(has_brand: bool) -> &'static str {
    if has_brand {
        return BRAND_TAG;
    }
    ""
}

/// One tag. A tag drawn again to fill the row or to close the loop is not
/// read a second time.
#[component]
fn Tag(tag: RowTag, is_copy: bool) -> Element {
    let has_brand = tag.brand.is_some();
    let brand_class = brand_class_of(has_brand);
    let classes = cn(&[TAG, brand_class]);
    rsx! {
        li { "aria-hidden": "{is_copy}", class: classes,
            if let Some(brand) = tag.brand {
                BrandTile { brand, class: "rounded-full" }
            }
            "{tag.label}"
        }
    }
}

/// Half a track: the tags, drawn as many times as the row needs. The
/// second half only closes the loop: it repeats the first and stays out of
/// the reading order.
#[component]
fn TagHalf(tags: Vec<RowTag>, copies: usize, is_repeat: bool) -> Element {
    let mut drawn = Vec::new();
    for round in 0..copies {
        let is_later_round = round > 0;
        let is_copy = is_repeat || is_later_round;
        for tag in &tags {
            let key = format!("{round}-{}", tag.id);
            drawn.push((key, *tag, is_copy));
        }
    }
    rsx! {
        ul { "aria-hidden": "{is_repeat}", class: HALF,
            for (key, tag, is_copy) in drawn {
                Tag { key: "{key}", tag, is_copy }
            }
        }
    }
}

/// One row of tags drifting on its own clock.
#[component]
fn TagRow(tags: Vec<RowTag>, row_index: usize, is_playing: bool) -> Element {
    let copies = copies_of(tags.len());
    let row_style = duration_of(row_index);
    let direction = direction_of(row_index);
    let play_state = play_state_of(is_playing);
    let classes = cn(&[TRACK, direction, play_state]);
    let repeated = tags.clone();
    rsx! {
        div { class: "flex overflow-hidden",
            div { style: row_style, class: classes,
                TagHalf { tags, copies, is_repeat: false }
                TagHalf { tags: repeated, copies, is_repeat: true }
            }
        }
    }
}

/// A card with rows of tags that drift sideways, odd rows the other way,
/// over a title and a line of text. The rows hold while the pointer rests
/// on them, off screen, and once paused.
#[component]
fn TagRowsCard(
    #[props(into)] title: String,
    #[props(into)] description: String,
    /// Each list is one row. Odd rows drift the other way.
    rows: Vec<Vec<RowTag>>,
) -> Element {
    let title_id = use_id();
    let mut is_paused = use_signal(|| false);
    let card_selector = format!("[aria-labelledby=\"{title_id}\"]");
    let is_in_view = use_in_view(card_selector.clone(), IN_VIEW_AMOUNT);
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    // The rows hold still for someone who arrives with the keyboard, and
    // the button then offers to play them.
    let hold = use_callback(move |_: ()| is_paused.set(true));
    use_keyboard_arrival(card_selector, hold);
    let paused = is_paused();
    let is_on_screen = is_in_view() && is_visible();
    let is_playing = is_on_screen && !paused;
    let pause_label = pause_label_of(paused);
    let swap_key = paused.to_string();
    let rows_class = cn(&["flex flex-col gap-2 pt-5", FADED_EDGES]);
    let labelled_by = title_id.clone();
    rsx! {
        Card {
            role: "group",
            aria_labelledby: labelled_by,
            class: "group/tags w-full gap-5 overflow-hidden p-0",
            div { class: rows_class,
                for (row_index, tags) in rows.into_iter().enumerate() {
                    TagRow {
                        key: "{row_index}",
                        tags,
                        row_index,
                        is_playing,
                    }
                }
            }
            div { class: "flex items-end justify-between gap-3 px-5 pb-5",
                div { class: "min-w-0",
                    h3 {
                        id: title_id,
                        class: "text-sm font-medium text-balance",
                        "{title}"
                    }
                    p { class: "text-muted-foreground mt-1 text-[13px] leading-5",
                        "{description}"
                    }
                }
                if !should_reduce_motion() {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: pause_label,
                        onclick: move |_| is_paused.toggle(),
                        class: "text-muted-foreground -me-1.5 -mb-1",
                        Swap { swap_key,
                            if paused {
                                PlayIcon {}
                            }
                            if !paused {
                                PauseIcon {}
                            }
                        }
                    }
                }
            }
        }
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

/// Rows of tool tags drifting sideways over a title, with a button that
/// pauses them.
#[component]
pub fn Card06() -> Element {
    let kept = use_kept_height();
    rsx! {
        div {
            class: "min-h-[15.25rem] w-full max-w-[24rem]",
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| kept.on_mounted(event),
            TagRowsCard {
                title: "One timeline for the tools your team already uses",
                description: "Commits, issues, designs and payments land in the same place, in the order they happened.",
                rows: rows(),
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
