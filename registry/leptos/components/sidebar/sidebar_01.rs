use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageBar, PageButton, PageView};
use crate::components::sidebar::parts::pages::{page_of, pages_of};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupAction,
    SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButton,
    SidebarMenuItem, SidebarProvider,
};

const WORK: [&str; 3] = ["inbox", "tasks", "calendar"];

const RECORDS: [&str; 3] = ["customers", "invoices", "reports"];

const FIRST_PROJECTS: [&str; 2] = ["Autumn catalogue", "Store opening"];

const MAX_PROJECTS: usize = 6;

const UNREAD: u32 = 4;

const PROJECT_PREFIX: &str = "project:";

const EMPTY: &str = "flex flex-1 flex-col items-center justify-center gap-3 px-6 pb-12 text-center";

fn project_id_of(name: &str) -> String {
    format!("{PROJECT_PREFIX}{name}")
}

fn project_of(active: &str) -> Option<String> {
    let name = active.strip_prefix(PROJECT_PREFIX)?;
    Some(name.to_string())
}

fn next_project_name(projects: &[String]) -> String {
    let mut number = 1;
    loop {
        let name = format!("New project {number}");
        if !projects.contains(&name) {
            return name;
        }
        number += 1;
    }
}

fn count_for(id: &str, unread: u32) -> u32 {
    if id == "inbox" {
        return unread;
    }
    0
}

#[component]
fn PageGroup(
    label: &'static str,
    ids: Vec<&'static str>,
    active: RwSignal<String>,
    #[prop(into, optional)] unread: Signal<u32>,
) -> impl IntoView {
    let buttons = pages_of(&ids).into_iter().map(move |page| {
        let count = Signal::derive(move || count_for(page.id, unread.get()));
        view! { <PageButton page=page active=active count=count /> }
    });
    view! {
        <SidebarGroup>
            <SidebarGroupLabel>{label}</SidebarGroupLabel>
            <SidebarMenu>{buttons.collect_view()}</SidebarMenu>
        </SidebarGroup>
    }
}

#[component]
fn ProjectButton(name: String, active: RwSignal<String>) -> impl IntoView {
    let id = StoredValue::new(project_id_of(&name));
    let is_active = Signal::derive(move || active.get() == id.get_value());
    let open = move |_: ev::MouseEvent| active.set(id.get_value());
    view! {
        <SidebarMenuItem>
            <SidebarMenuButton is_active=is_active tooltip=name.clone() on_click=open>
                <CompanyMark
                    seed=name.clone()
                    size=CompanyMarkSize::Sm
                    class="size-4 rounded-[4px]"
                />
                <span class="min-w-0 flex-1 truncate">{name}</span>
            </SidebarMenuButton>
        </SidebarMenuItem>
    }
}

#[component]
fn ProjectPane(name: String, on_remove: Callback<String>) -> impl IntoView {
    let removed = name.clone();
    let remove = move |_: ev::MouseEvent| on_remove.run(removed.clone());
    let heading = format!("Nothing in {name} yet");
    view! {
        <PageBar title=name.clone() />
        <div class=EMPTY>
            <CompanyMark seed=name size=CompanyMarkSize::Lg />
            <div class="flex flex-col gap-1">
                <p class="text-sm font-medium">{heading}</p>
                <p class="text-muted-foreground text-[13px]">
                    "Tasks and files you add will show up here."
                </p>
            </div>
            <Button variant=ButtonVariant::Outline on_click=remove>
                "Remove project"
            </Button>
        </div>
    }
}

#[component]
pub fn Sidebar01() -> impl IntoView {
    let active = RwSignal::new("tasks".to_string());
    let projects = RwSignal::new(FIRST_PROJECTS.map(String::from).to_vec());
    let message = RwSignal::new(String::new());
    let unread = RwSignal::new(UNREAD);
    Effect::new(move |_| {
        let is_inbox = active.with(|id| id == "inbox");
        if is_inbox {
            unread.set(0);
        }
    });
    let open_project = Memo::new(move |_| active.with(|id| project_of(id)));
    let add_project = move |_: ev::MouseEvent| {
        let is_full = projects.with_untracked(|list| list.len() >= MAX_PROJECTS);
        if is_full {
            message.set("Six projects is the limit of this list".to_string());
            return;
        }
        let name = projects.with_untracked(|list| next_project_name(list));
        projects.update(|list| list.push(name.clone()));
        active.set(project_id_of(&name));
        message.set(format!("{name} added"));
    };
    let remove_project = Callback::new(move |name: String| {
        projects.update(|list| list.retain(|project| *project != name));
        active.set("tasks".to_string());
        message.set(format!("{name} removed"));
    });
    let page = Signal::derive(move || page_of(&active.get()));
    let pane = move || match open_project.get() {
        Some(name) => view! { <ProjectPane name=name on_remove=remove_project /> }.into_any(),
        None => view! { <PageView page=page /> }.into_any(),
    };
    view! {
        <DemoFrame>
            <SidebarProvider contained=true breakpoint=SidebarBreakpoint::Compact class="h-full">
                <Sidebar label="Halden navigation">
                    <SidebarHeader>
                        <BrandRow name="Halden" />
                    </SidebarHeader>
                    <SidebarContent>
                        <PageGroup label="Work" ids=WORK.to_vec() active=active unread=unread />
                        <PageGroup label="Records" ids=RECORDS.to_vec() active=active />
                        <SidebarGroup>
                            <SidebarGroupLabel>"Projects"</SidebarGroupLabel>
                            <SidebarGroupAction label="Add a project" on_click=add_project>
                                <PlusIcon />
                            </SidebarGroupAction>
                            <SidebarMenu>
                                <For each=move || projects.get() key=|name| name.clone() let:name>
                                    <ProjectButton name=name active=active />
                                </For>
                            </SidebarMenu>
                        </SidebarGroup>
                    </SidebarContent>
                </Sidebar>
                <SidebarInset>{pane}</SidebarInset>
            </SidebarProvider>
            <LiveRegion message=message />
        </DemoFrame>
    }
}
