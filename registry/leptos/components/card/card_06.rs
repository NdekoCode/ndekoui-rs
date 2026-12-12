use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::tachys::html::event::on;
use leptos::tachys::html::node_ref::node_ref;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon};
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::card::Card;
use crate::components::ui::chat_motion::Swap;

use super::parts::keys::is_keyboard_arrival;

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
fn Tag(tag: RowTag, is_copy: bool) -> impl IntoView {
    let has_brand = tag.brand.is_some();
    let brand_class = brand_class_of(has_brand);
    let classes = cn(&[TAG, brand_class]);
    let hidden = is_copy.to_string();
    view! {
        <li aria-hidden=hidden class=classes>
            {tag.brand.map(|brand| view! { <BrandTile brand=brand class="rounded-full" /> })}
            {tag.label}
        </li>
    }
}

/// Half a track: the tags, drawn as many times as the row needs. The
/// second half only closes the loop: it repeats the first and stays out of
/// the reading order.
#[component]
fn TagHalf(tags: Vec<RowTag>, copies: usize, is_repeat: bool) -> impl IntoView {
    let hidden = is_repeat.to_string();
    let mut drawn = Vec::new();
    for round in 0..copies {
        let is_later_round = round > 0;
        let is_copy = is_repeat || is_later_round;
        for tag in &tags {
            drawn.push(view! { <Tag tag=*tag is_copy=is_copy /> });
        }
    }
    view! {
        <ul aria-hidden=hidden class=HALF>
            {drawn}
        </ul>
    }
}

/// One row of tags drifting on its own clock.
#[component]
fn TagRow(tags: Vec<RowTag>, row_index: usize, is_playing: Signal<bool>) -> impl IntoView {
    let copies = copies_of(tags.len());
    let row_style = duration_of(row_index);
    let direction = direction_of(row_index);
    let classes = move || {
        let play_state = play_state_of(is_playing.get());
        cn(&[TRACK, direction, play_state])
    };
    let repeated = tags.clone();
    view! {
        <div class="flex overflow-hidden">
            <div style=row_style class=classes>
                <TagHalf tags=tags copies=copies is_repeat=false />
                <TagHalf tags=repeated copies=copies is_repeat=true />
            </div>
        </div>
    }
}

/// A card with rows of tags that drift sideways, odd rows the other way,
/// over a title and a line of text. The rows hold while the pointer rests
/// on them, off screen, and once paused.
#[component]
fn TagRowsCard(
    #[prop(into)] title: String,
    #[prop(into)] description: String,
    /// Each list is one row. Odd rows drift the other way.
    rows: Vec<Vec<RowTag>>,
) -> impl IntoView {
    let card_ref = NodeRef::<Div>::new();
    let title_id = use_id();
    let is_paused = RwSignal::new(false);
    let is_in_view = use_in_view(card_ref, IN_VIEW_AMOUNT);
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_playing = Signal::derive(move || {
        let is_on_screen = is_in_view.get() && is_visible.get();
        is_on_screen && !is_paused.get()
    });
    let toggle_pause =
        Callback::new(move |_: ev::MouseEvent| is_paused.update(|paused| *paused = !*paused));
    // The rows hold still for someone who arrives with the keyboard, and
    // the button then offers to play them.
    let hold_on_keyboard_focus = move |event: ev::FocusEvent| {
        if is_keyboard_arrival(&event) {
            is_paused.set(true);
        }
    };
    let pause_label = move || pause_label_of(is_paused.get());
    let swap_key = Signal::derive(move || is_paused.get().to_string());
    let row_views = rows
        .into_iter()
        .enumerate()
        .map(|(row_index, tags)| view! { <TagRow tags=tags row_index=row_index is_playing=is_playing /> })
        .collect_view();
    let rows_class = cn(&["flex flex-col gap-2 pt-5", FADED_EDGES]);
    let labelled_by = title_id.clone();
    let card = view! {
        <Card
            attr:role="group"
            attr:aria-labelledby=labelled_by
            class="group/tags w-full gap-5 overflow-hidden p-0"
        >
            <div class=rows_class>{row_views}</div>
            <div class="flex items-end justify-between gap-3 px-5 pb-5">
                <div class="min-w-0">
                    <h3 id=title_id class="text-sm font-medium text-balance">
                        {title}
                    </h3>
                    <p class="text-muted-foreground mt-1 text-[13px] leading-5">{description}</p>
                </div>
                <Show when=move || !should_reduce_motion.get()>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=pause_label
                        on_click=toggle_pause
                        class="text-muted-foreground -me-1.5 -mb-1"
                    >
                        <Swap swap_key=swap_key>
                            <Show when=move || is_paused.get()>
                                <PlayIcon />
                            </Show>
                            <Show when=move || !is_paused.get()>
                                <PauseIcon />
                            </Show>
                        </Swap>
                    </Button>
                </Show>
            </div>
        </Card>
    };
    card.add_any_attr((node_ref(card_ref), on(ev::focusin, hold_on_keyboard_focus)))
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
pub fn Card06() -> impl IntoView {
    let box_ref = NodeRef::<Div>::new();
    use_kept_height(box_ref);
    view! {
        <div node_ref=box_ref class="min-h-[15.25rem] w-full max-w-[24rem]">
            <TagRowsCard
                title="One timeline for the tools your team already uses"
                description="Commits, issues, designs and payments land in the same place, in the order they happened."
                rows=rows()
            />
        </div>
    }
}
