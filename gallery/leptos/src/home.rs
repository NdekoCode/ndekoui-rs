//! The home page, as `app/page.tsx` lays it out in ndekoui: the hero and its
//! showcase, a statement, the AI kit, components playing through their
//! states, the primitives to try, a replay of an install, the editors, the
//! questions and a closing band, then the site's footer.
//!
//! The page draws its own header and footer instead of taking the site's
//! frame, so its bands run across the window. The links to the repository
//! and to a hosted MCP server wait for both to exist.

mod ai_kit;
mod announcement_bar;
mod closing_band;
mod editor_grid;
mod editor_marquee;
mod faq;
mod frames;
mod hero;
mod hero_showcase;
mod pause_offscreen;
mod pieces;
mod primitives_showcase;
mod replay;
mod reveal;
mod section_heading;
mod statement;
mod states;
mod tile_field;
mod turns;

use std::collections::BTreeSet;

use leptos::prelude::*;
use ndekoui_leptos::icons::{CpuIcon, LayersIcon, PlayIcon};

use self::ai_kit::AiKitSection;
use self::announcement_bar::AnnouncementBar;
use self::closing_band::ClosingBand;
use self::editor_grid::EditorGrid;
use self::editor_marquee::EditorMarquee;
use self::faq::HomeFaq;
use self::hero::{HeroBackdrop, HomeHero};
use self::hero_showcase::HeroShowcase;
use self::pause_offscreen::PauseOffscreen;
use self::primitives_showcase::PrimitivesShowcase;
use self::replay::ProjectReplay;
use self::reveal::{Reveal, provide_reveal_watch};
use self::section_heading::SectionHeading;
use self::statement::Statement;
use self::states::StatesSection;
use crate::bundle_pages::BUNDLE_PAGES;
use crate::component_pages::COMPONENT_PAGES;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::kit::page::count_label_of;
use crate::registry::PRIMITIVE_COUNT;
use crate::site::site_footer::SiteFooter;
use crate::site::site_header::SiteHeader;

const PAGE_TITLE: &str = "ndekoui - Animated UI component library for Leptos and Dioxus";

/// One rhythm for the whole page: the same space between sections, the same
/// space under a heading.
const PAGE_RHYTHM: &str = "flex flex-col gap-24 lg:gap-32";

const SECTION: &str = "mx-auto w-full max-w-7xl px-4 md:px-8";

const SECTION_STACK: &str = "mx-auto w-full max-w-7xl px-4 md:px-8 flex flex-col gap-10 lg:gap-12";

const BLOCK_KIND: &str = "blocks";

const TEMPLATE_KIND: &str = "templates";

fn family_count() -> usize {
    let categories = COMPONENT_PAGES.iter().map(|page| page.category);
    let families: BTreeSet<&str> = categories.collect();
    families.len()
}

fn bundle_count_of(kind: &str) -> usize {
    let bundles = BUNDLE_PAGES.iter().filter(|page| page.kind == kind);
    bundles.count()
}

/// How the page gives the component count: numbered variants inside
/// families, as `componentCountPhraseOf` words it.
fn component_phrase() -> String {
    let variants = count_label_of(
        COMPONENT_PAGES.len(),
        "component variant",
        "component variants",
    );
    let families = count_label_of(family_count(), "family", "families");
    format!("{variants} across {families}")
}

#[component]
pub fn HomePage() -> impl IntoView {
    document().set_title(PAGE_TITLE);
    provide_reveal_watch();
    let phrase = component_phrase();
    let blocks = count_label_of(bundle_count_of(BLOCK_KIND), "block", "blocks");
    let templates = count_label_of(bundle_count_of(TEMPLATE_KIND), "template", "templates");
    let primitives = count_label_of(PRIMITIVE_COUNT, "primitive", "primitives");
    let every_primitive = || {
        view! {
            <Button variant=ButtonVariant::Outline class="rounded-full" href="/kit">
                "See every primitive"
            </Button>
        }
    };
    view! {
        <div class="relative isolate">
            <HeroBackdrop />
            <AnnouncementBar />
            <SiteHeader is_wide=true />
            <main class=PAGE_RHYTHM>
                <HomeHero component_phrase=phrase.clone()>
                    <PauseOffscreen>
                        <HeroShowcase />
                    </PauseOffscreen>
                </HomeHero>
                <div class=SECTION>
                    <Statement component_phrase=phrase blocks=blocks templates=templates />
                </div>
                <PauseOffscreen>
                    <AiKitSection class=SECTION_STACK />
                </PauseOffscreen>
                <PauseOffscreen>
                    <StatesSection class=SECTION_STACK />
                </PauseOffscreen>
                <section aria-labelledby="primitives-title" class=SECTION_STACK>
                    <SectionHeading
                        id="primitives-title"
                        icon=LayersIcon
                        eyebrow=primitives
                        lead="Try the pieces"
                        title="before you install them"
                        description="Every component is built from these primitives, which follow Base UI's behaviour. Press, slide and open them here: the motion you feel is the motion you install."
                        action=every_primitive
                    />
                    <Reveal is_large=true>
                        <PauseOffscreen>
                            <PrimitivesShowcase />
                        </PauseOffscreen>
                    </Reveal>
                </section>
                <section aria-labelledby="replay-title" class=SECTION_STACK>
                    <SectionHeading
                        id="replay-title"
                        icon=PlayIcon
                        eyebrow="From prompt to page"
                        lead="Ask in your editor"
                        title="and it lands in your project"
                        description="A replay of the whole path in Claude Code: the ndekoui server finds the component, cargo ndekoui installs it, and it shows up on the page. The tools, the command and the files it writes are the real ones."
                    />
                    <Reveal is_large=true>
                        <PauseOffscreen>
                            <ProjectReplay />
                        </PauseOffscreen>
                    </Reveal>
                </section>
                <section
                    aria-labelledby="editor-title"
                    class="dark bg-background text-foreground flex flex-col gap-12 overflow-hidden py-16 lg:gap-16 lg:py-24"
                >
                    <PauseOffscreen>
                        <EditorMarquee />
                    </PauseOffscreen>
                    <div class=SECTION_STACK>
                        <SectionHeading
                            id="editor-title"
                            icon=CpuIcon
                            eyebrow="MCP server"
                            lead="Connect Claude, Codex and Cursor"
                            title="to ndekoui with MCP"
                            description="The ndekoui server lets your editor search the catalogue, read the full source and install what a screen needs, with the theme it follows."
                        />
                        <Reveal is_large=true>
                            <EditorGrid />
                        </Reveal>
                    </div>
                </section>
                <div class=SECTION>
                    <HomeFaq />
                </div>
                <PauseOffscreen>
                    <ClosingBand />
                </PauseOffscreen>
            </main>
            <SiteFooter />
        </div>
    }
}
