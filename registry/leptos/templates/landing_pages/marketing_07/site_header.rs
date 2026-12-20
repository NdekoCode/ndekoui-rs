use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::brand_mark::TallypotMark;
use super::data::{BRAND, HEADER, NAV_LINKS};
use super::mobile_sheet::MobileSheet;
use super::nav_links::NavLinks;

/// A floating pill navbar: a soft highlight glides between its links under
/// the pointer, and on narrow screens the links move into a sheet from the
/// right.
#[component]
pub fn SiteHeader() -> impl IntoView {
    view! {
        <header class="px-4 pt-4 @sm:px-6">
            <div
                class="bg-card hairline-ring ring-border dark:bg-foreground/[0.04] mx-auto flex h-14 max-w-6xl items-center gap-3 rounded-full ps-4 pe-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            >
                <a
                    href="#"
                    aria-current="page"
                    class="focus-visible:ring-ring/25 flex items-center gap-2 rounded-full text-sm font-semibold outline-none focus-visible:ring-[3px]"
                >
                    <TallypotMark />
                    {BRAND.name}
                </a>
                <div class="hidden flex-1 justify-center @3xl:flex">
                    <NavLinks links=NAV_LINKS />
                </div>
                <div class="ms-auto flex items-center gap-1 @3xl:ms-0">
                    <Button variant=ButtonVariant::Outline href=HEADER.action_href>
                        <span class="@sm:hidden">{HEADER.short_action}</span>
                        <span class="hidden @sm:inline">{HEADER.action}</span>
                    </Button>
                    <MobileSheet links=NAV_LINKS />
                </div>
            </div>
        </header>
    }
}
