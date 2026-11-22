//! The breadcrumb's demo, as `app/kit/_demos/navigation-demos.tsx` draws it
//! in ndekoui.

use leptos::prelude::*;

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator,
};

/// A short trail, then a long one whose middle levels fold into an ellipsis.
#[component]
pub fn BreadcrumbDemo() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-5">
            <Breadcrumb>
                <BreadcrumbList>
                    <BreadcrumbItem>
                        <BreadcrumbLink href="#crumb-atlas">"Atlas"</BreadcrumbLink>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator />
                    <BreadcrumbItem>
                        <BreadcrumbLink href="#crumb-projects">"Projects"</BreadcrumbLink>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator />
                    <BreadcrumbItem>
                        <BreadcrumbPage>"Website redesign"</BreadcrumbPage>
                    </BreadcrumbItem>
                </BreadcrumbList>
            </Breadcrumb>
            <Breadcrumb aria_label="Breadcrumb with hidden levels">
                <BreadcrumbList>
                    <BreadcrumbItem>
                        <BreadcrumbLink href="#crumb-atlas-docs">"Atlas"</BreadcrumbLink>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator />
                    <BreadcrumbItem>
                        <BreadcrumbEllipsis />
                    </BreadcrumbItem>
                    <BreadcrumbSeparator />
                    <BreadcrumbItem>
                        <BreadcrumbLink href="#crumb-design">"Design"</BreadcrumbLink>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator />
                    <BreadcrumbItem>
                        <BreadcrumbPage>"Hero section"</BreadcrumbPage>
                    </BreadcrumbItem>
                </BreadcrumbList>
            </Breadcrumb>
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <BreadcrumbDemo /> }.into_any()
}
