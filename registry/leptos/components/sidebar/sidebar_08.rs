use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{LifeBuoyIcon, LinkIcon, PlusIcon, StarIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageButton, RecordList};
use crate::components::sidebar::parts::pages::{Page, page_of, pages_of};
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup,
    SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuItem, SidebarProvider,
    SidebarTrigger, SidebarVariant,
};

const MAIN: [&str; 5] = ["orders", "invoices", "customers", "reports", "files"];

const HEADER: &str = "flex h-12 shrink-0 items-center gap-2 px-3";

const HEADING: &str = "flex flex-wrap items-end justify-between gap-3 px-5 pt-2 pb-4";

fn star_class_of(is_starred: bool) -> &'static str {
    if is_starred {
        return "text-warning-foreground fill-current";
    }
    "text-muted-foreground"
}

fn star_label_of(is_starred: bool) -> &'static str {
    if is_starred {
        return "Remove this page from favourites";
    }
    "Add this page to favourites"
}

fn toggled(starred: &[String], id: &str) -> Vec<String> {
    let is_starred = starred.iter().any(|starred_id| starred_id == id);
    let mut next = starred.to_vec();
    if is_starred {
        next.retain(|starred_id| starred_id != id);
        return next;
    }
    next.push(id.to_string());
    next
}

#[component]
fn PageHeader(page: Signal<&'static Page>, starred: RwSignal<Vec<String>>) -> impl IntoView {
    let is_starred = Signal::derive(move || {
        let page = page.get();
        starred.with(|starred| starred.iter().any(|id| id == page.id))
    });
    let toggle_star = move |_: ev::MouseEvent| {
        let page = page.get_untracked();
        starred.update(|starred| *starred = toggled(starred, page.id));
    };
    let copy_link = move |_: ev::MouseEvent| {
        toast::success("Link copied", ToastOptions::new());
    };
    let star_class = Signal::derive(move || star_class_of(is_starred.get()).to_string());
    view! {
        <header class=HEADER>
            <SidebarTrigger />
            <Breadcrumb>
                <BreadcrumbList class="flex-nowrap">
                    <BreadcrumbItem class="hidden sm:flex">"Halden"</BreadcrumbItem>
                    <BreadcrumbSeparator class="hidden sm:flex" />
                    <BreadcrumbItem>
                        <BreadcrumbPage>{move || page.get().label}</BreadcrumbPage>
                    </BreadcrumbItem>
                </BreadcrumbList>
            </Breadcrumb>
            <div class="ml-auto flex items-center gap-1">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=move || star_label_of(is_starred.get())
                    attr:aria-pressed=move || is_starred.get().to_string()
                    on_click=toggle_star
                >
                    <StarIcon class=star_class />
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    class="text-muted-foreground"
                    attr:aria-label="Copy a link to this page"
                    on_click=copy_link
                >
                    <LinkIcon />
                </Button>
            </div>
        </header>
    }
}

#[component]
pub fn Sidebar08() -> impl IntoView {
    let active = RwSignal::new("invoices".to_string());
    let starred = RwSignal::new(vec!["invoices".to_string()]);
    let page = Signal::derive(move || page_of(&active.get()));
    let buttons = move || {
        let buttons = pages_of(&MAIN)
            .into_iter()
            .map(move |option| view! { <PageButton page=option active=active /> });
        buttons.collect_view()
    };
    let create = move |_: ev::MouseEvent| {
        toast::message("The new entry form would open here", ToastOptions::new());
    };
    view! {
        <DemoFrame>
            <SidebarProvider contained=true breakpoint=SidebarBreakpoint::Compact class="h-full">
                <Sidebar
                    variant=SidebarVariant::Inset
                    collapsible=SidebarCollapsible::Icon
                    label="Halden navigation"
                >
                    <SidebarHeader>
                        <BrandRow name="Halden" />
                    </SidebarHeader>
                    <SidebarContent>
                        <SidebarGroup>
                            <SidebarMenu>{buttons}</SidebarMenu>
                        </SidebarGroup>
                    </SidebarContent>
                    <SidebarFooter>
                        <SidebarMenu>
                            <SidebarMenuItem>
                                <SidebarMenuButton href="#" tooltip="Help center">
                                    <LifeBuoyIcon />
                                    <span class="min-w-0 flex-1 truncate">"Help center"</span>
                                </SidebarMenuButton>
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarFooter>
                </Sidebar>
                <SidebarInset>
                    <PageHeader page=page starred=starred />
                    <div class=HEADING>
                        <div class="flex min-w-0 flex-col gap-1">
                            <h2 class="text-lg leading-tight font-semibold">
                                {move || page.get().label}
                            </h2>
                            <p class="text-muted-foreground text-[13px]">
                                {move || page.get().summary}
                            </p>
                        </div>
                        <Button on_click=create>
                            <PlusIcon />
                            "New"
                        </Button>
                    </div>
                    <div class="min-h-0 flex-1 overflow-y-auto px-5 pb-5">
                        {move || view! { <RecordList records=page.get().records /> }}
                    </div>
                </SidebarInset>
            </SidebarProvider>
        </DemoFrame>
    }
}
