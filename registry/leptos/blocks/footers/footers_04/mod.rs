pub mod brand_mark;
pub mod copy_email;
pub mod data;
pub mod language_select;
pub mod sitemap;

use leptos::prelude::*;

use self::brand_mark::QuillmintMark;
use self::copy_email::CopyEmail;
use self::data::BRAND;
use self::language_select::LanguageSelect;
use self::sitemap::Sitemap;

/// Five link columns that fold into an accordion on phones, a support address
/// with a copy button that confirms with a check, and a language select.
#[component]
pub fn Footers04() -> impl IntoView {
    let email = BRAND.email;
    view! {
        <footer class="px-4 pt-14 pb-8 sm:px-6 sm:pt-16 lg:px-8">
            <div class="mx-auto flex max-w-6xl flex-col gap-10 sm:gap-14">
                <div class="grid gap-8 lg:grid-cols-[minmax(0,1fr)_minmax(0,2.4fr)] lg:gap-16">
                    <div class="flex flex-col items-start gap-6">
                        <div class="flex flex-col gap-3">
                            <a
                                href="#"
                                class="focus-visible:ring-ring/25 flex items-center gap-2 self-start rounded-md text-sm font-semibold outline-none focus-visible:ring-[3px]"
                            >
                                <QuillmintMark />
                                {BRAND.name}
                            </a>
                            <p class="text-muted-foreground max-w-xs text-[13px] text-pretty">
                                {BRAND.tagline}
                            </p>
                        </div>
                        <div class="flex flex-col gap-1">
                            <p class="text-muted-foreground text-xs font-medium">
                                {BRAND.contact_label}
                            </p>
                            <CopyEmail email=email />
                        </div>
                    </div>
                    <Sitemap />
                </div>
                <div
                    class="flex flex-col-reverse gap-4 sm:flex-row sm:items-center sm:justify-between"
                >
                    <p class="text-muted-foreground text-xs">{BRAND.copyright}</p>
                    <LanguageSelect />
                </div>
            </div>
        </footer>
    }
}
