use leptos::prelude::*;
use ndekoui_leptos::icons::IconProps;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::brand_mark::TallyfoldMark;
use super::data::{BRAND, FOOTER_LINKS, FooterLink, SOCIAL_LINKS, SocialLink};

fn current_attribute_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

fn link_of(link: &'static FooterLink) -> impl IntoView + use<> {
    view! {
        <li>
            <a
                href=link.href
                aria-current=current_attribute_of(link.is_current)
                class="text-muted-foreground hover:text-foreground aria-[current=page]:text-foreground focus-visible:ring-ring/25 rounded-sm text-[13px] transition-colors outline-none focus-visible:ring-[3px] aria-[current=page]:font-medium"
            >
                {link.label}
            </a>
        </li>
    }
}

fn social_link_of(link: &'static SocialLink) -> impl IntoView + use<> {
    let glyph = (link.icon)(IconProps::builder().build());
    view! {
        <li>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                class="text-muted-foreground"
                attr:aria-label=link.label
                href=link.href
            >
                {glyph}
            </Button>
        </li>
    }
}

/// The mark and the copyright, one row of links with the current page's
/// in the strong ink, and the social links, stacked on phones.
#[component]
pub fn SiteFooter() -> impl IntoView {
    let links = FOOTER_LINKS.iter().map(link_of);
    let links = links.collect_view();
    let social_links = SOCIAL_LINKS.iter().map(social_link_of);
    let social_links = social_links.collect_view();
    view! {
        <footer class="px-4 py-8 sm:px-6 lg:px-8">
            <div
                class="mx-auto flex max-w-6xl flex-col items-center gap-6 md:flex-row md:justify-between md:gap-8"
            >
                <div class="flex items-center gap-3">
                    <a
                        href="#"
                        class="focus-visible:ring-ring/25 flex items-center gap-2 rounded-md text-sm font-semibold outline-none focus-visible:ring-[3px]"
                    >
                        <TallyfoldMark />
                        {BRAND.name}
                    </a>
                    <p class="text-muted-foreground text-xs">{BRAND.copyright}</p>
                </div>
                <nav aria-label="Footer">
                    <ul class="flex flex-wrap justify-center gap-x-5 gap-y-2">{links}</ul>
                </nav>
                <ul class="flex items-center gap-1">{social_links}</ul>
            </div>
        </footer>
    }
}
