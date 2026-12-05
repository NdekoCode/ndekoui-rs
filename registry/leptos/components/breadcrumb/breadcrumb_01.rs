use leptos::prelude::*;
use ndekoui_leptos::menu::MenuLinkItem;

use crate::components::lib::recipes::MENU_ITEM;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator,
};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuTrigger,
};

const HIDDEN_PAGES: [&str; 3] = ["Documentation", "Themes", "GitHub"];

const MENU_TRIGGER: &str = "hover:text-foreground focus-visible:ring-ring/50 data-popup-open:text-foreground flex rounded-sm outline-none transition-colors focus-visible:ring-[3px]";

fn page_of(page: &'static str) -> impl IntoView + use<> {
    view! { <MenuLinkItem href="#" close_on_click=true class=MENU_ITEM>{page}</MenuLinkItem> }
}

/// A trail whose middle pages fold into a menu behind an ellipsis.
#[component]
pub fn Breadcrumb01() -> impl IntoView {
    let hidden_pages = move || {
        let hidden_pages = HIDDEN_PAGES.into_iter().map(page_of);
        hidden_pages.collect_view()
    };
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink href="#">"Home"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <DropdownMenu>
                        <DropdownMenuTrigger attr:aria-label="Show hidden pages" class=MENU_TRIGGER>
                            <BreadcrumbEllipsis />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent>{hidden_pages}</DropdownMenuContent>
                    </DropdownMenu>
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
