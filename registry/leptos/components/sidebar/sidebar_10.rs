use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::StarIcon;

use crate::components::core::reorder_list::ReorderList;
use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageView, glyph};
use crate::components::sidebar::parts::pages::{PAGES, Page, page_of};
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarInset, SidebarMenu, SidebarMenuAction, SidebarMenuButton, SidebarMenuItem,
    SidebarProvider,
};

const FIRST_FAVOURITES: [&str; 3] = ["orders", "customers", "reports"];

const FAVOURITE: &str = "focus-visible:ring-ring/25 flex h-7 w-full min-w-0 items-center gap-2 rounded-md px-1 text-left text-[13px] font-medium outline-none focus-visible:ring-[3px] [&_svg]:text-muted-foreground [&_svg]:size-4 [&_svg]:shrink-0";

const NO_FAVOURITE: &str = "text-muted-foreground bg-foreground/[0.03] rounded-lg px-3 py-4 text-center text-xs text-balance";

fn star_class_of(is_starred: bool) -> &'static str {
    if is_starred {
        return "text-warning-foreground fill-current";
    }
    "text-muted-foreground"
}

fn star_label_of(is_starred: bool) -> &'static str {
    if is_starred {
        return "Remove from favourites";
    }
    "Add to favourites"
}

fn toggled(favourites: &[String], id: &str) -> Vec<String> {
    let is_starred = favourites.iter().any(|favourite| favourite == id);
    let mut next = favourites.to_vec();
    if is_starred {
        next.retain(|favourite| favourite != id);
        return next;
    }
    next.push(id.to_string());
    next
}

#[component]
fn PageRow(
    page: &'static Page,
    active: RwSignal<String>,
    favourites: RwSignal<Vec<String>>,
) -> impl IntoView {
    let is_active = Signal::derive(move || active.get() == page.id);
    let is_starred = Signal::derive(move || {
        favourites.with(|favourites| favourites.iter().any(|id| id == page.id))
    });
    let shows_on_hover = Signal::derive(move || !is_starred.get());
    let label = Signal::derive(move || {
        let action = star_label_of(is_starred.get());
        format!("{action}: {}", page.label)
    });
    let star_class = Signal::derive(move || star_class_of(is_starred.get()).to_string());
    let open = move |_: ev::MouseEvent| active.set(page.id.to_string());
    let toggle_star = move |_: ev::MouseEvent| {
        favourites.update(|favourites| *favourites = toggled(favourites, page.id));
    };
    view! {
        <SidebarMenuItem>
            <SidebarMenuButton is_active=is_active on_click=open>
                {glyph(page.icon)}
                <span class="min-w-0 flex-1 truncate">{page.label}</span>
            </SidebarMenuButton>
            <SidebarMenuAction
                label=label
                shows_on_hover=shows_on_hover
                pressed=is_starred
                on_click=toggle_star
            >
                <StarIcon class=star_class />
            </SidebarMenuAction>
        </SidebarMenuItem>
    }
}

#[component]
pub fn Sidebar10() -> impl IntoView {
    let active = RwSignal::new("customers".to_string());
    let favourites = RwSignal::new(FIRST_FAVOURITES.map(String::from).to_vec());
    let has_favourites = Memo::new(move |_| favourites.with(|list| !list.is_empty()));
    let page = Signal::derive(move || page_of(&active.get()));
    let render_item = move |id: String| {
        let page = page_of(&id);
        let open = move |_: ev::MouseEvent| active.set(id.clone());
        view! {
            <button type="button" class=FAVOURITE on:click=open>
                {glyph(page.icon)}
                <span class="min-w-0 flex-1 truncate">{page.label}</span>
            </button>
        }
        .into_any()
    };
    let page_rows = move || {
        let rows = PAGES
            .iter()
            .map(move |page| view! { <PageRow page=page active=active favourites=favourites /> });
        rows.collect_view()
    };
    let invitation = || {
        view! { <p class=NO_FAVOURITE>"Star a page below to keep it at hand"</p> }
    };
    view! {
        <DemoFrame>
            <SidebarProvider contained=true breakpoint=SidebarBreakpoint::Compact class="h-full">
                <Sidebar label="Halden navigation" width="17rem">
                    <SidebarHeader>
                        <BrandRow name="Halden" />
                    </SidebarHeader>
                    <SidebarContent>
                        <SidebarGroup>
                            <SidebarGroupLabel>"Favourites"</SidebarGroupLabel>
                            <Show when=move || has_favourites.get() fallback=invitation>
                                <ReorderList
                                    items=favourites
                                    on_reorder={move |next: Vec<String>| favourites.set(next)}
                                    get_key=|id: String| id
                                    get_label=|id: String| page_of(&id).label.to_string()
                                    render_item=render_item
                                    class="gap-1"
                                    aria_label="Favourites"
                                />
                            </Show>
                        </SidebarGroup>
                        <SidebarGroup>
                            <SidebarGroupLabel>"All pages"</SidebarGroupLabel>
                            <SidebarMenu>{page_rows}</SidebarMenu>
                        </SidebarGroup>
                    </SidebarContent>
                </Sidebar>
                <SidebarInset>
                    <PageView page=page />
                </SidebarInset>
            </SidebarProvider>
        </DemoFrame>
    }
}
