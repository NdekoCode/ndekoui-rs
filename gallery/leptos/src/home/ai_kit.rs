//! The AI kit, as `app/_home/ai-kit/ai-kit-section.tsx` and `ai-pieces.tsx`
//! draw it: six AI components as they install, in the tiles of the
//! catalogue, playing their demos in turn, and the kit's categories.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::BotIcon;

use super::pieces::piece_of;
use super::reveal::Reveal;
use super::section_heading::SectionHeading;
use super::turns::{Turn, TurnTaking};
use crate::component_pages::COMPONENT_PAGES;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::kit::PreviewWidth;
use crate::kit::page::count_label_of;
use crate::site::preview_stage::PreviewStage;
use crate::site::tile_header::{TileHeader, TitleTag};

/// The categories of the AI family, in the order of
/// `app/components/_catalog/families.ts`.
const AI_CATEGORIES: [&str; 6] = ["prompt", "answer", "agent", "run", "review", "voice"];

const CATEGORY_PILL: &str = "bg-card hairline-ring ring-border text-foreground hover:bg-foreground/[0.03] focus-visible:ring-ring/25 inline-flex h-8 items-center gap-2 rounded-full px-3 text-[13px] shadow-[0_1px_2px_rgb(0_0_0/0.04)] outline-none transition-colors focus-visible:ring-[3px]";

const TILE: &str = "bg-foreground/[0.025] flex min-w-0 scroll-mt-20 flex-col rounded-2xl p-1.5";

const STAGE: &str = "bg-card hairline-ring ring-border min-h-48 flex-1 rounded-[calc(var(--radius-2xl)-0.375rem)] shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The pieces that play a demonstration take turns, in reading order; the
/// grounded answer waits for a person.
const TURN_ORDER: &[&str] = &[
    "prompt-02",
    "review-02",
    "voice-02",
    "agent-01",
    "prompt-03",
];

const TURN_MS: u64 = 9000;

struct Piece {
    name: &'static str,
    /// The last tile of a column takes what is left, so the three columns
    /// end on the same line.
    placement: &'static str,
}

struct Column {
    visibility: &'static str,
    pieces: [Piece; 2],
}

/// Each column pairs a short piece with a tall one, so the columns come out
/// close in height. A phone shows the first piece of the second column after
/// the first column, a tablet or a laptop the first two columns, a wide
/// screen all three.
const COLUMNS: [Column; 3] = [
    Column {
        visibility: "",
        pieces: [
            Piece {
                name: "prompt-02",
                placement: "",
            },
            Piece {
                name: "agent-01",
                placement: "flex-1",
            },
        ],
    },
    Column {
        visibility: "",
        pieces: [
            Piece {
                name: "review-02",
                placement: "",
            },
            Piece {
                name: "prompt-03",
                placement: "hidden flex-1 md:flex",
            },
        ],
    },
    Column {
        visibility: "hidden xl:flex",
        pieces: [
            Piece {
                name: "voice-02",
                placement: "",
            },
            Piece {
                name: "answer-02",
                placement: "flex-1",
            },
        ],
    },
];

struct AiCategory {
    slug: &'static str,
    name: &'static str,
    count: usize,
}

/// A category of the kit and how many components the gallery has in it.
fn ai_category_of(slug: &'static str) -> Option<AiCategory> {
    let pages = COMPONENT_PAGES.iter();
    let mut in_category = pages.filter(|page| page.category == slug);
    let first = in_category.next()?;
    let others = in_category.count();
    Some(AiCategory {
        slug,
        name: first.category_name,
        count: others + 1,
    })
}

/// The room around a component on its stage, as `STAGE_CLASSES` of
/// `component-tile.tsx` gives it.
fn stage_padding_of(width: PreviewWidth) -> &'static str {
    match width {
        PreviewWidth::Compact => "px-4 py-10",
        PreviewWidth::Wide => "px-3 py-8 sm:p-8",
        PreviewWidth::Full => "px-3 py-6 sm:p-6",
    }
}

fn piece_tile_of(piece: &'static Piece) -> Option<impl IntoView> {
    let page = piece_of(piece.name)?;
    let demo = page.demo;
    let full_page_path = format!("/view/components/{}/{}", page.category, page.name);
    let tile_class = cn(&[TILE, piece.placement]);
    let stage_class = cn(&[STAGE, stage_padding_of(page.width)]);
    Some(view! {
        <article id=page.name class=tile_class>
            <TileHeader
                title=page.title
                title_as=TitleTag::H3
                name=page.name
                full_page_href=full_page_path
            />
            <PreviewStage class=stage_class>
                <Turn name=page.name>{demo()}</Turn>
            </PreviewStage>
        </article>
    })
}

fn column_view_of(column: &'static Column) -> impl IntoView {
    let classes = cn(&["flex min-w-0 flex-col gap-4", column.visibility]);
    let tiles = column.pieces.iter().filter_map(piece_tile_of);
    view! { <div class=classes>{tiles.collect_view()}</div> }
}

#[component]
fn AiPieces() -> impl IntoView {
    let columns = || COLUMNS.iter().map(column_view_of).collect_view();
    view! {
        <TurnTaking
            order=TURN_ORDER
            turn_ms=TURN_MS
            class="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3"
        >
            {columns()}
        </TurnTaking>
    }
}

fn category_view_of(category: AiCategory) -> impl IntoView {
    let href = format!("/components/{}", category.slug);
    view! {
        <a href=href class=CATEGORY_PILL>
            {category.name}
            <span class="text-muted-foreground tabular-nums">{category.count}</span>
        </a>
    }
}

#[component]
pub fn AiKitSection(class: &'static str) -> impl IntoView {
    let categories = AI_CATEGORIES.into_iter().filter_map(ai_category_of);
    let categories: Vec<AiCategory> = categories.collect();
    let total = categories.iter().map(|category| category.count).sum();
    let count = count_label_of(total, "AI component", "AI components");
    let pills = categories.into_iter().map(category_view_of).collect_view();
    let browse = || {
        view! {
            <Button variant=ButtonVariant::Outline class="rounded-full" href="/components#ai">
                "Browse the AI kit"
            </Button>
        }
    };
    view! {
        <section aria-labelledby="ai-kit-title" class=class>
            <SectionHeading
                id="ai-kit-title"
                icon=BotIcon
                eyebrow=count
                lead="For AI products,"
                title="the parts your users touch"
                description="A composer with its files and its model, answers that show their sources, a plan the agent waits on, the permission it asks before a command, a reply to listen to. These are the components you install, each playing its own demo."
                action=browse
            />
            <Reveal is_large=true>
                <AiPieces />
            </Reveal>
            <Reveal>
                <nav aria-label="AI categories" class="flex flex-wrap gap-2">
                    {pills}
                </nav>
            </Reveal>
        </section>
    }
}
