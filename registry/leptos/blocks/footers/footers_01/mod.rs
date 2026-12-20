pub mod brand_mark;
pub mod data;
pub mod newsletter_form;

use leptos::prelude::*;
use ndekoui_leptos::icons::IconProps;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::brand_mark::LoomboardMark;
use self::data::{BRAND, CATEGORIES, FooterCategory, FooterLink, SOCIAL_LINKS, SocialLink};
use self::newsletter_form::NewsletterForm;

fn link_of(link: &FooterLink) -> impl IntoView + use<> {
    let label = link.label;
    let href = link.href;
    view! {
        <li>
            <a
                href=href
                class="text-foreground/80 hover:text-foreground focus-visible:ring-ring/25 rounded-sm text-[13px] transition-colors outline-none focus-visible:ring-[3px]"
            >
                {label}
            </a>
        </li>
    }
}

fn category_of(category: &FooterCategory) -> impl IntoView + use<> {
    let title = category.title;
    let links = category.links.iter().map(link_of);
    let links = links.collect_view();
    view! {
        <div class="flex flex-col gap-3">
            <h2 class="text-muted-foreground text-xs font-medium">{title}</h2>
            <ul class="flex flex-col gap-2">{links}</ul>
        </div>
    }
}

fn social_link_of(link: &SocialLink) -> impl IntoView + use<> {
    let aria_label = link.label;
    let href = link.href;
    let glyph = (link.icon)(IconProps::builder().build());
    view! {
        <li>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                class="text-muted-foreground"
                attr:aria-label=aria_label
                href=href
            >
                {glyph}
            </Button>
        </li>
    }
}

/// The brand with its tagline and a newsletter form that confirms in
/// place, four columns of links, then the copyright and the social links.
#[component]
pub fn Footers01() -> impl IntoView {
    let categories = CATEGORIES.iter().map(category_of);
    let categories = categories.collect_view();
    let social_links = SOCIAL_LINKS.iter().map(social_link_of);
    let social_links = social_links.collect_view();
    view! {
        <footer class="px-4 pt-16 pb-10 sm:px-6 lg:px-8">
            <div class="mx-auto flex max-w-6xl flex-col gap-14">
                <div class="grid gap-12 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.4fr)] lg:gap-16">
                    <div class="flex flex-col items-start gap-6">
                        <div class="flex flex-col gap-3">
                            <a
                                href="#"
                                class="focus-visible:ring-ring/25 flex items-center gap-2 self-start rounded-md text-sm font-semibold outline-none focus-visible:ring-[3px]"
                            >
                                <LoomboardMark />
                                {BRAND.name}
                            </a>
                            <p class="text-muted-foreground max-w-xs text-[13px] text-pretty">
                                {BRAND.tagline}
                            </p>
                        </div>
                        <NewsletterForm />
                    </div>
                    <nav aria-label="Footer" class="grid grid-cols-2 gap-x-6 gap-y-10 sm:grid-cols-4">
                        {categories}
                    </nav>
                </div>
                <div class="flex flex-col-reverse gap-4 sm:flex-row sm:items-center sm:justify-between">
                    <p class="text-muted-foreground text-xs">{BRAND.copyright}</p>
                    <ul class="-ms-2 flex items-center gap-1 sm:ms-0">{social_links}</ul>
                </div>
            </div>
        </footer>
    }
}
