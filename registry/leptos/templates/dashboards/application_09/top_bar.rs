use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::{IconProps, MenuIcon};

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::NavItem;
use super::notification_menu::NotificationMenu;
use super::search_palette::SearchTrigger;
use super::session::NotificationEntry;

const PAGE_ICON: &str = "text-muted-foreground size-4 shrink-0";

/// The bar above every page: the way to the sidebar on narrow screens,
/// where the page sits, search and the notifications.
#[component]
pub fn TopBar(
    #[prop(into)] workspace_name: Signal<&'static str>,
    #[prop(into)] page: Signal<&'static NavItem>,
    #[prop(into)] notifications: Signal<Vec<NotificationEntry>>,
    on_open_navigation: Callback<()>,
    on_open_search: Callback<()>,
    on_read_notifications: Callback<()>,
) -> impl IntoView {
    let page_icon = move || {
        let current = page.get();
        let props = IconProps::builder().class(PAGE_ICON).build();
        (current.icon)(props)
    };
    let page_label = move || page.get().label;
    let workspace_label = move || workspace_name.get();
    let open_navigation = move |_: MouseEvent| on_open_navigation.run(());
    view! {
        <header class="hairline-b border-border flex h-11 shrink-0 items-center gap-2 px-3 @2xl/app:px-4">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Open navigation"
                attr:data-nav-open="true"
                on_click=open_navigation
                class="text-muted-foreground @3xl/app:hidden"
            >
                <MenuIcon />
            </Button>
            <Breadcrumb attr:class="min-w-0">
                <BreadcrumbList class="flex-nowrap">
                    <li aria-hidden="true" class="flex">
                        {page_icon}
                    </li>
                    <BreadcrumbItem class="hidden @xl/app:inline-flex">
                        {workspace_label}
                    </BreadcrumbItem>
                    <BreadcrumbSeparator class="hidden @xl/app:block" />
                    <BreadcrumbItem class="min-w-0">
                        <BreadcrumbPage class="truncate">{page_label}</BreadcrumbPage>
                    </BreadcrumbItem>
                </BreadcrumbList>
            </Breadcrumb>
            <div class="ms-auto flex items-center gap-1.5">
                <SearchTrigger on_open=on_open_search />
                <NotificationMenu notifications=notifications on_read_all=on_read_notifications />
            </div>
        </header>
    }
}
