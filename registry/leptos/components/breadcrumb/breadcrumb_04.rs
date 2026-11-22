use leptos::prelude::*;
use ndekoui_leptos::icons::{ComponentIcon, HomeIcon};

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};

/// Each parent page carries an icon before its name.
#[component]
pub fn Breadcrumb04() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink href="#" class="inline-flex items-center gap-1.5">
                        <HomeIcon class="size-4" />
                        "Home"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink href="#" class="inline-flex items-center gap-1.5">
                        <ComponentIcon class="size-4" />
                        "Components"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
