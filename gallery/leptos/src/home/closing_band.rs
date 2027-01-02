use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowRightIcon, ArrowUpRightIcon, GithubIcon};

use super::reveal::Reveal;
use super::section_heading::{SECTION_TITLE, STAGGER_MS, TwoTone};
use super::tile_field::TileField;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::mcp::content::MCP_PAGE_PATH;
use crate::site::navigation::REPOSITORY_URL;

const BAND_WASH: &str = "grain-wash pointer-events-none absolute inset-0 -z-10 [--wash-a:50%_100%] [--wash-b:50%_100%] [--wash-fade:to_top] [--wash-strength:0.5]";

#[component]
pub fn ClosingBand() -> impl IntoView {
    view! {
        <section
            aria-labelledby="closing-title"
            class="relative isolate overflow-hidden px-4 py-20 sm:py-28"
        >
            <span
                aria-hidden="true"
                class="pointer-events-none absolute inset-0 -z-10 mask-b-from-75%"
            >
                <span class=BAND_WASH></span>
            </span>
            <TileField class="top-6 opacity-80" />
            <div class="relative mx-auto flex max-w-2xl flex-col items-center gap-6 text-center">
                <Reveal>
                    <h2 id="closing-title" class=SECTION_TITLE>
                        "Start your next screen from pieces that already move"
                    </h2>
                </Reveal>
                <Reveal delay=STAGGER_MS>
                    <TwoTone
                        lead="Free, for Leptos, Dioxus and GPUI."
                        text="Star the repository to follow what lands next."
                        class="max-w-lg"
                    />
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
