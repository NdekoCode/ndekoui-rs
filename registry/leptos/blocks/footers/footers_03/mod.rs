pub mod back_to_top;
pub mod brand_mark;
pub mod data;

use leptos::prelude::*;

use self::back_to_top::BackToTop;
use self::brand_mark::FernwickMark;
use self::data::{BRAND, CATEGORIES, FooterCategory, FooterLink, LEGAL_LINKS};

const LINK: &str = "text-foreground/80 hover:text-foreground focus-visible:ring-ring/25 rounded-sm text-[13px] transition-colors outline-none focus-visible:ring-[3px]";

fn link_of(link: &'static FooterLink) -> impl IntoView + use<> {
    let href = link.href;
    view! {
        <li>
            <a href=href class=LINK>{link.label}</a>
        </li>
    }
}

fn category_of(category: &'static FooterCategory) -> impl IntoView + use<> {
    let links = category.links.iter().map(link_of);
    let links = links.collect_view();
    view! {
        <div class="flex flex-col gap-3">
            <h2 class="text-muted-foreground text-xs font-medium">{category.title}</h2>
            <ul class="flex flex-col gap-2">{links}</ul>
        </div>
    }
}

fn legal_link_of(link: &'static FooterLink) -> impl IntoView + use<> {
    let href = link.href;
    view! {
        <li>
            <a
                href=href
                class="text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 rounded-sm text-xs transition-colors outline-none focus-visible:ring-[3px]"
            >
                {link.label}
            </a>
        </li>
    }
}

/// Three lists of links beside the brand and a contact address, a back to top
/// button whose arrow travels on hover, and the product name set across the
/// full width at the bottom.
#[component]
pub fn Footers03() -> impl IntoView {
    let categories = CATEGORIES.iter().map(category_of);
    let categories = categories.collect_view();
    let legal_links = LEGAL_LINKS.iter().map(legal_link_of);
    let legal_links = legal_links.collect_view();
    let href = format!("mailto:{}", BRAND.email);
    view! {
        <footer class="overflow-hidden px-4 pt-16 sm:px-6 lg:px-8">
            <div class="@container mx-auto flex max-w-6xl flex-col">
                <div class="grid gap-12 md:grid-cols-[minmax(0,1fr)_minmax(0,1.5fr)] md:gap-16">
                    <div class="flex flex-col items-start gap-4">
                        <a
                            href="#"
                            class="focus-visible:ring-ring/25 flex items-center gap-2 rounded-md text-sm font-semibold outline-none focus-visible:ring-[3px]"
                        >
                            <FernwickMark />
                            {BRAND.name}
                        </a>
                        <p class="text-muted-foreground max-w-xs text-[13px] text-pretty">
                            {BRAND.tagline}
                        </p>
                        <a
                            href=href
                            class="text-primary-ink focus-visible:ring-ring/25 rounded-sm text-[13px] font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]"
                        >
                            {BRAND.email}
                        </a>
                    </div>
                    <nav
                        aria-label="Footer"
                        class="grid grid-cols-2 gap-x-6 gap-y-10 sm:grid-cols-3"
                    >
                        {categories}
                    </nav>
                </div>
                <div
                    class="mt-14 flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between"
                >
                    <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:gap-6">
                        <p class="text-muted-foreground text-xs">{BRAND.copyright}</p>
                        <ul class="flex flex-wrap gap-x-5 gap-y-2">{legal_links}</ul>
                    </div>
                    <div class="-ms-2.5 sm:ms-0 sm:-me-2.5">
                        <BackToTop />
                    </div>
                </div>
                <p
                    aria-hidden="true"
                    class="text-foreground/[0.07] pointer-events-none mt-6 -mb-[0.2em] text-center text-[length:20cqw] leading-none font-semibold whitespace-nowrap select-none"
                >
                    {BRAND.wordmark}
                </p>
            </div>
        </footer>
    }
}
