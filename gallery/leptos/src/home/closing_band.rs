use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowRightIcon, ArrowUpRightIcon, GithubIcon, StarIcon};

use super::reveal::Reveal;
use super::section_heading::{Eyebrow, SECTION_LEAD, SECTION_TITLE, STAGGER_MS};
use super::tile_field::TileField;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::mcp::content::MCP_PAGE_PATH;
use crate::site::navigation::REPOSITORY_URL;

const BAND_WASH: &str = "grain-wash pointer-events-none absolute inset-0 -z-10 [--wash-a:50%_100%] [--wash-b:50%_100%] [--wash-fade:to_top] [--wash-strength:0.5]";

#[component]
pub fn ClosingBand() -> impl IntoView {
    let lead_class = cn(&[SECTION_LEAD, "max-w-lg"]);
    view! {
        <section
            aria-labelledby="closing-title"
            class="relative isolate overflow-hidden px-4 py-20 sm:py-28"
        >
            <span aria-hidden="true" class=BAND_WASH></span>
            <TileField class="top-6 opacity-80" />
            <div class="relative mx-auto flex max-w-2xl flex-col items-center gap-6 text-center">
                <Reveal>
                    <Eyebrow icon=StarIcon text="Free, for Leptos and Dioxus" />
                </Reveal>
                <Reveal delay=STAGGER_MS>
                    <h2 id="closing-title" class=SECTION_TITLE>
                        <span class="text-tint">"Start your next screen"</span>
                        " from pieces that already move"
                    </h2>
                </Reveal>
                <Reveal delay=STAGGER_MS * 2>
                    <p class=lead_class>
                        "Star the repository to follow new components, blocks and templates as they land, or connect your editor and ask it for the next one."
                    </p>
                </Reveal>
                <div class="flex flex-wrap items-center justify-center gap-3">
                    <Button size=ButtonSize::Lg class="rounded-full px-5" href=REPOSITORY_URL>
                        <GithubIcon />
                        "Star on GitHub"
                    </Button>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Lg
                        class="rounded-full px-5"
                        href="/components"
                    >
                        "Browse components"
                        <ArrowRightIcon />
                    </Button>
                </div>
                <a
                    href=MCP_PAGE_PATH
                    class="text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 inline-flex items-center gap-1 rounded-sm text-sm transition-colors outline-none focus-visible:ring-[3px]"
                >
                    "Connect your editor through MCP"
                    <ArrowUpRightIcon class="size-3.5" />
                </a>
            </div>
        </section>
    }
}
