use leptos::prelude::*;
use ndekoui_leptos::icons::HomeIcon;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

/// The trail on a small card with a hairline ring.
#[component]
pub fn Breadcrumb07() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList
                class="bg-card hairline-ring ring-border rounded-lg px-3 py-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            >
                <BreadcrumbItem>
                    <BreadcrumbLink href="#" attr:aria-label="Home">
                        <HomeIcon class="size-4" />
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink href="#">"Components"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
