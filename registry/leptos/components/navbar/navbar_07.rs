use leptos::prelude::*;
use ndekoui_leptos::menu::MenuLinkItem;

use crate::components::lib::recipes::MENU_ITEM;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList,
    BreadcrumbSeparator,
};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuTrigger,
};

use super::parts::ghost_select::{GhostSelect, GhostSelectOption};
use super::parts::logo::Logo;
use super::parts::notification_menu::NotificationMenu;
use super::parts::user_menu::UserMenu;

const PARENT_PAGES: [&str; 2] = ["Personal account", "Projects"];

const PROJECTS: [GhostSelectOption; 2] = [
    GhostSelectOption {
        value: "main",
        label: "Main project",
    },
    GhostSelectOption {
        value: "side",
        label: "Side project",
    },
];

const MENU_TRIGGER: &str = "hover:text-foreground focus-visible:ring-ring/50 data-popup-open:text-foreground flex rounded-sm outline-none transition-colors focus-visible:ring-[3px]";

fn page_of(page: &'static str) -> impl IntoView + use<> {
    view! { <MenuLinkItem href="#" close_on_click=true class=MENU_ITEM>{page}</MenuLinkItem> }
}

/// A breadcrumb from the logo to a project picked in place, with
/// notifications and the account.
#[component]
pub fn Navbar07() -> impl IntoView {
    let parent_pages = move || {
        let parent_pages = PARENT_PAGES.into_iter().map(page_of);
        parent_pages.collect_view()
    };
    view! {
        <header class="hairline-b border-border px-4 md:px-6">
            <div class="flex h-16 items-center justify-between gap-4">
                <Breadcrumb>
                    <BreadcrumbList>
                        <BreadcrumbItem>
                            <BreadcrumbLink
                                href="#"
                                attr:aria-label="Home"
                                class="text-foreground flex rounded-[9px]"
                            >
                                <Logo />
                            </BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator>"/"</BreadcrumbSeparator>
                        <BreadcrumbItem class="md:hidden">
                            <DropdownMenu>
                                <DropdownMenuTrigger
                                    attr:aria-label="Show parent pages"
                                    class=MENU_TRIGGER
                                >
                                    <BreadcrumbEllipsis />
                                </DropdownMenuTrigger>
                                <DropdownMenuContent>{parent_pages}</DropdownMenuContent>
                            </DropdownMenu>
                        </BreadcrumbItem>
                        <BreadcrumbItem class="max-md:hidden">
                            <BreadcrumbLink href="#">"Personal account"</BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator class="max-md:hidden">"/"</BreadcrumbSeparator>
                        <BreadcrumbItem class="max-md:hidden">
                            <BreadcrumbLink href="#">"Projects"</BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator>"/"</BreadcrumbSeparator>
                        <BreadcrumbItem>
                            <GhostSelect
                                items=&PROJECTS
                                default_value="main"
                                label="Select project"
                                class="px-1.5"
                            />
                        </BreadcrumbItem>
                    </BreadcrumbList>
                </Breadcrumb>
                <div class="flex items-center gap-4">
                    <NotificationMenu />
                    <UserMenu />
                </div>
            </div>
        </header>
    }
}
