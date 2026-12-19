pub mod data;
pub mod fernhollow_mark;

use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowRightIcon;

use crate::components::core::infinite_slider::InfiniteSlider;
use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::button::{Button, ButtonSize};

use self::data::{LogoRow, ROWS, SECTION};
use self::fernhollow_mark::FernhollowMark;

const TILE_GAP: f64 = 16.0;

const HUB_STYLE: &str = "--gem:var(--primary)";

/// What screen readers hear in place of the rows of marks.
fn tool_list() -> String {
    let mut names = Vec::new();
    for row in ROWS {
        for brand in row.brands {
            let mark = brand.brand();
            names.push(mark.title);
        }
    }
    let joined = names.join(", ");
    format!("Works with {joined}")
}

fn logo_tile_of(brand: BrandSlug) -> impl IntoView {
    view! {
        <span class="keycap-3d flex size-14 shrink-0 items-center justify-center rounded-lg sm:size-16">
            <BrandLogo brand=brand class="size-7 sm:size-8" />
        </span>
    }
}

fn logo_row_of(row: &'static LogoRow) -> impl IntoView {
    let tiles = move || {
        let tiles = row.brands.iter().copied().map(logo_tile_of);
        tiles.collect_view()
    };

    view! {
        <InfiniteSlider gap=TILE_GAP speed=row.speed reverse=row.reverse>
            {tiles()}
        </InfiniteSlider>
    }
}

fn hub_tile() -> impl IntoView {
    view! {
        <div aria-hidden="true" class="absolute inset-0 m-auto size-fit">
            <div class="surface-raised rounded-2xl p-1.5">
                <span
                    style=HUB_STYLE
                    class="gem-plate flex size-16 items-center justify-center rounded-[calc(var(--radius-2xl)-0.375rem)] sm:size-18"
                >
                    <FernhollowMark class="size-8 sm:size-9" />
                </span>
            </div>
        </div>
    }
}

/// Three rows of tool marks that slide past each other at their own pace
/// around the product's mark, over a short line and a link to every
/// integration.
#[component]
pub fn Integrations02() -> impl IntoView {
    let rows = ROWS.iter().map(logo_row_of);
    let rows = rows.collect_view();
    let tools = tool_list();

    view! {
        <section class="px-4 py-16 sm:px-6 sm:py-24 lg:px-8">
            <div class="mx-auto flex max-w-5xl flex-col items-center">
                <div class="relative w-full max-w-3xl">
                    <div aria-hidden="true" class="flex flex-col gap-4 mask-x-from-80%">
                        {rows}
                    </div>
                    {hub_tile()}
                </div>
                <div class="mt-10 flex max-w-xl flex-col items-center gap-3 text-center sm:mt-14">
                    <h2 class="text-2xl font-semibold text-balance sm:text-3xl">
                        {SECTION.title}
                    </h2>
                    <p class="text-muted-foreground text-base text-pretty">
                        {SECTION.description}
                    </p>
                    <p class="sr-only">{tools}</p>
                    <Button size=ButtonSize::Lg class="mt-3" href="#">
                        {SECTION.action}
                        <ArrowRightIcon />
                    </Button>
                </div>
            </div>
        </section>
    }
}
