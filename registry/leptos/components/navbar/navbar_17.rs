use leptos::prelude::*;
use ndekoui_leptos::icons::{BookmarkIcon, HomeIcon};

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonVariant};

use super::parts::date_picker::DatePicker;
use super::parts::filters::Filters;

/// A report header: the trail home, a date range, filters and saved views.
#[component]
pub fn Navbar17() -> impl IntoView {
    view! {
        <header class="hairline-b border-border px-4 md:px-6">
            <div class="flex h-16 items-center justify-between gap-2 sm:gap-4">
                <Breadcrumb>
                    <BreadcrumbList>
                        <BreadcrumbItem>
                            <BreadcrumbLink href="#" attr:aria-label="Home">
                                <HomeIcon class="size-4" />
                            </BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>
                            <BreadcrumbPage>"Reports"</BreadcrumbPage>
                        </BreadcrumbItem>
                    </BreadcrumbList>
                </Breadcrumb>
                <div class="flex items-center gap-2">
                    <DatePicker />
                    <Filters />
                    <Button variant=ButtonVariant::Outline class="max-sm:aspect-square max-sm:px-0">
                        <BookmarkIcon class="text-muted-foreground" />
                        <span class="max-sm:sr-only">"Saved"</span>
                    </Button>
                </div>
            </div>
        </header>
    }
}
