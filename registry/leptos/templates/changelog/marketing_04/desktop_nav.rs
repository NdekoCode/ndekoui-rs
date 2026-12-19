use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowRightIcon, IconProps};

use crate::components::ui::navigation_menu::{
    NAVIGATION_MENU_TRIGGER_STYLE, NavigationMenu, NavigationMenuContent, NavigationMenuItem,
    NavigationMenuLink, NavigationMenuList, NavigationMenuTrigger,
};

use super::data::{
    FEATURED_GUIDE, LinkGroup, MenuLink, PRODUCT_LINKS, PlainLink, RESOURCE_LINKS, SOLUTION_GROUPS,
};

fn is_current_link(link: &MenuLink) -> bool {
    link.is_current
}

/// The Resources trigger reads as current when one of its links is the
/// page shown.
fn resources_trigger_class() -> &'static str {
    let holds_current_page = RESOURCE_LINKS.iter().any(is_current_link);
    if holds_current_page {
        return "text-foreground";
    }
    ""
}

fn link_of(link: &'static MenuLink) -> impl IntoView + use<> {
    view! {
        <li>
            <IconLink link=link />
        </li>
    }
}

fn link_of_2(link: &'static PlainLink) -> impl IntoView + use<> {
    let href = link.href;
    let text = link.title;
    view! {
        <li>
            <NavigationMenuLink attr:href=href class="text-foreground py-2">
                {text}
            </NavigationMenuLink>
        </li>
    }
}

fn group_of(group: &'static LinkGroup) -> impl IntoView + use<> {
    let links = group.links.iter().map(link_of_2);
    let links = links.collect_view();
    view! {
        <div class="flex flex-col gap-1">
            <p class="text-muted-foreground px-2.5 pt-1.5 text-xs font-medium">{group.label}</p>
            <ul class="flex flex-col">{links}</ul>
        </div>
    }
}

fn resource_link_of(link: &'static MenuLink) -> impl IntoView + use<> {
    view! {
        <li>
            <IconLink link=link />
        </li>
    }
}

#[component]
fn IconLink(link: &'static MenuLink) -> impl IntoView {
    let href = link.href;
    let glyph = (link.icon)(IconProps::builder().build());
    let text = link.title;
    let text_2 = link.description;
    view! {
        <NavigationMenuLink
            attr:href=href
            active=link.is_current
            close_on_click=true
            class="flex-row items-start gap-3"
        >
            <span
                class="keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg"
            >
                {glyph}
            </span>
            <span class="flex flex-col gap-0.5">
                <span class="text-foreground font-medium">{text}</span>
                <span class="text-muted-foreground text-xs">{text_2}</span>
            </span>
        </NavigationMenuLink>
    }
}

#[component]
fn ProductPanel() -> impl IntoView {
    let product_links = PRODUCT_LINKS.iter().map(link_of);
    let product_links = product_links.collect_view();
    view! { <ul class="grid gap-1 sm:w-[34rem] sm:grid-cols-2">{product_links}</ul> }
}

#[component]
fn SolutionsPanel() -> impl IntoView {
    let solution_groups = SOLUTION_GROUPS.iter().map(group_of);
    let solution_groups = solution_groups.collect_view();
    view! { <div class="grid gap-4 p-1 sm:w-[24rem] sm:grid-cols-2">{solution_groups}</div> }
}

#[component]
fn ResourcesPanel() -> impl IntoView {
    let resource_links = RESOURCE_LINKS.iter().map(resource_link_of);
    let resource_links = resource_links.collect_view();
    let href = FEATURED_GUIDE.href;
    view! {
        <div class="grid gap-2 sm:w-[38rem] sm:grid-cols-[minmax(0,1fr)_15rem]">
            <ul class="flex flex-col gap-1">{resource_links}</ul>
            <NavigationMenuLink
                attr:href=href
                class="group/guide p-0 transition-[scale] duration-150 ease-(--ease-out-strong) hover:bg-transparent active:scale-[0.97]"
            >
                <span
                    class="bg-foreground/[0.03] group-hover/guide:bg-foreground/[0.05] flex h-full flex-col justify-between gap-6 rounded-lg p-4 transition-colors"
                >
                    <span class="flex flex-col gap-1.5">
                        <span class="text-primary-ink text-xs font-medium">
                            {FEATURED_GUIDE.label}
                        </span>
                        <span class="text-foreground text-sm font-medium text-balance">
                            {FEATURED_GUIDE.title}
                        </span>
                        <span class="text-muted-foreground text-xs">
                            {FEATURED_GUIDE.description}
                        </span>
                    </span>
                    <span
                        class="text-primary-ink inline-flex items-center gap-1 text-xs font-medium"
                    >
                        "Read the guide"
                        <ArrowRightIcon class="size-3.5" />
                    </span>
                </span>
            </NavigationMenuLink>
        </div>
    }
}

#[component]
pub fn DesktopNav() -> impl IntoView {
    let class = cn(&[NAVIGATION_MENU_TRIGGER_STYLE, "flex-row py-0"]);
    view! {
        <NavigationMenu class="hidden md:block">
            <NavigationMenuList>
                <NavigationMenuItem value="product">
                    <NavigationMenuTrigger>"Product"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ProductPanel />
                    </NavigationMenuContent>
                </NavigationMenuItem>
                <NavigationMenuItem value="solutions">
                    <NavigationMenuTrigger>"Solutions"</NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <SolutionsPanel />
                    </NavigationMenuContent>
                </NavigationMenuItem>
                <NavigationMenuItem value="resources">
                    <NavigationMenuTrigger class=resources_trigger_class()>
                        "Resources"
                    </NavigationMenuTrigger>
                    <NavigationMenuContent>
                        <ResourcesPanel />
                    </NavigationMenuContent>
                </NavigationMenuItem>
                <NavigationMenuItem>
                    <NavigationMenuLink attr:href="#" class=class>"Pricing"</NavigationMenuLink>
                </NavigationMenuItem>
            </NavigationMenuList>
        </NavigationMenu>
    }
}
