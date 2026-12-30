use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowRightIcon;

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
use crate::site::tray::Tray;
use crate::site::tray_style::TRAY_CELL;

const AI_CATEGORIES: [&str; 6] = ["prompt", "answer", "agent", "run", "review", "voice"];

const CATEGORY_PILL: &str = "text-muted-foreground hover:bg-card hover:text-foreground focus-visible:ring-ring/25 inline-flex h-9 items-center gap-2 rounded-full px-3.5 text-[13px] font-medium outline-none transition-colors focus-visible:ring-[3px]";

const TILE: &str = "flex min-w-0 scroll-mt-20 flex-col";

const STAGE: &str = "min-h-48 flex-1";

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
    placement: &'static str,
}

struct Column {
    visibility: &'static str,
    pieces: [Piece; 2],
}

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
    let stage_class = cn(&[TRAY_CELL, STAGE, stage_padding_of(page.width)]);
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
    let classes = cn(&["flex min-w-0 flex-col gap-1.5", column.visibility]);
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
            class="grid grid-cols-1 gap-1.5 md:grid-cols-2 xl:grid-cols-3"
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
            <span class="tabular-nums opacity-70">{category.count}</span>
        </a>
    }
}

#[component]
pub fn AiKitSection(class: &'static str) -> impl IntoView {
    let categories = AI_CATEGORIES.into_iter().filter_map(ai_category_of);
    let categories: Vec<AiCategory> = categories.collect();
    let total = categories.iter().map(|category| category.count).sum();
    let count = count_label_of(total, "AI component", "AI components");
    let lead = format!("{count}, as you install them.");
    let pills = categories.into_iter().map(category_view_of).collect_view();
    let browse = || {
        view! {
            <Button variant=ButtonVariant::Outline class="rounded-full" href="/components#ai">
                "Browse the AI kit"
                <ArrowRightIcon />
            </Button>
        }
    };
    view! {
        <section aria-labelledby="ai-kit-title" class=class>
            <SectionHeading
                id="ai-kit-title"
                title="The parts of an AI product people touch"
                lead
                description="Each one plays its own demo."
                action=browse
            />
            <Reveal is_large=true>
                <Tray>
                    <nav aria-label="AI categories" class="flex flex-wrap p-0.5">
                        {pills}
                    </nav>
                    <AiPieces />
                </Tray>
            </Reveal>
        </section>
    }
}
