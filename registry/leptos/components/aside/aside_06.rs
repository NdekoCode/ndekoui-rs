use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ArchiveIcon, ChartLineIcon, ChevronDownIcon, ChevronsUpDownIcon, CircleCheckIcon, ClockIcon,
    FoldersIcon, Icon, IconProps, InboxIcon, LogOutIcon, PlusIcon, SettingsIcon, UserIcon,
    UsersIcon,
};
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::position::Side;
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use super::parts::aside_frame::{AsideCloseButton, AsidePreview, AsideTitle};
use super::parts::motion::travel_of;
use super::parts::people::{PEOPLE, Person};
use super::parts::person_avatar::PersonAvatar;
use super::parts::swap::Swap;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::sheet::SheetSide;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Workspace {
    id: &'static str,
    name: &'static str,
    plan: &'static str,
}

struct NavItem {
    id: &'static str,
    label: &'static str,
    icon: Icon,
    count: Option<u32>,
}

struct Project {
    id: &'static str,
    name: &'static str,
    color: &'static str,
    open_tasks: u32,
    is_tracked: bool,
}

const WORKSPACES: [Workspace; 2] = [
    Workspace {
        id: "lattice",
        name: "Lattice",
        plan: "Team plan",
    },
    Workspace {
        id: "northfield",
        name: "Northfield",
        plan: "Free plan",
    },
];

const NAV_ITEMS: [NavItem; 5] = [
    NavItem {
        id: "inbox",
        label: "Inbox",
        icon: InboxIcon,
        count: Some(3),
    },
    NavItem {
        id: "tasks",
        label: "My tasks",
        icon: CircleCheckIcon,
        count: None,
    },
    NavItem {
        id: "timesheets",
        label: "Timesheets",
        icon: ClockIcon,
        count: None,
    },
    NavItem {
        id: "reports",
        label: "Reports",
        icon: ChartLineIcon,
        count: None,
    },
    NavItem {
        id: "team",
        label: "Team",
        icon: UsersIcon,
        count: None,
    },
];

const PROJECTS: [Project; 3] = [
    Project {
        id: "atlas",
        name: "Atlas redesign",
        color: "var(--primary)",
        open_tasks: 21,
        is_tracked: true,
    },
    Project {
        id: "billing",
        name: "Billing API",
        color: "var(--info)",
        open_tasks: 9,
        is_tracked: false,
    },
    Project {
        id: "mobile",
        name: "Mobile timer",
        color: "var(--success)",
        open_tasks: 14,
        is_tracked: false,
    },
];

const ALL_PROJECTS_COUNT: u32 = 12;

const ARCHIVED_COUNT: u32 = 3;

const ACCOUNT: Person = PEOPLE[0];

const ROW: &str = "relative flex h-8 w-full cursor-pointer items-center gap-2.5 rounded-md px-2 text-left text-[13px] outline-none transition-colors duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] focus-visible:ring-ring/25";

const INDICATOR: &str = "bg-foreground/[0.07] absolute inset-0 -z-10 rounded-md";

const WORKSPACE_TRIGGER: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 data-popup-open:bg-foreground/[0.05] flex min-w-0 flex-1 cursor-pointer items-center gap-2.5 rounded-lg p-1.5 text-left outline-none focus-visible:ring-[3px]";

const ACCOUNT_TRIGGER: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 data-popup-open:bg-foreground/[0.05] flex w-full cursor-pointer items-center gap-2.5 rounded-lg p-1.5 text-left outline-none focus-visible:ring-[3px]";

const FOLD_CHEVRON: &str = "size-3 transition-transform duration-200 ease-(--ease-out-strong)";

const PROJECTS_TOGGLE: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 flex h-7 flex-1 cursor-pointer items-center gap-1 rounded-md px-2 text-left text-xs font-medium outline-none focus-visible:ring-[3px]";

const ROW_GLYPH: &str = "text-muted-foreground size-4 shrink-0";

fn workspace_of(workspace_id: &str) -> Workspace {
    let mut candidates = WORKSPACES.iter();
    let found = candidates.find(|candidate| candidate.id == workspace_id);
    found.copied().unwrap_or(WORKSPACES[0])
}

fn is_workspace_id(value: &str) -> bool {
    WORKSPACES.iter().any(|workspace| workspace.id == value)
}

fn row_class_of(is_active: bool) -> String {
    if is_active {
        return cn(&[ROW, "font-medium"]);
    }
    cn(&[ROW])
}

fn current_of(is_active: bool) -> Option<&'static str> {
    is_active.then_some("page")
}

fn fold_chevron_class_of(are_projects_open: bool) -> String {
    if are_projects_open {
        return cn(&[FOLD_CHEVRON]);
    }
    cn(&[FOLD_CHEVRON, "-rotate-90"])
}

fn row_glyph_of(icon: Icon) -> AnyView {
    let props = IconProps::builder().class(ROW_GLYPH).build();
    icon(props)
}

#[component]
fn WorkspaceTile(workspace: Workspace) -> impl IntoView {
    view! { <CompanyMark seed=workspace.name size=CompanyMarkSize::Lg /> }
}

/// The mark behind the active row, travelling from row to row as a
/// `layoutId` does.
#[component]
fn ActiveIndicator(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() aria-hidden="true" class=INDICATOR></span> }
}

#[component]
fn SidebarRow(
    row_id: &'static str,
    active_id: RwSignal<&'static str>,
    indicator: TravelGroup,
    transition: Signal<Transition>,
    children: Children,
) -> impl IntoView {
    let is_active = Signal::derive(move || active_id.get() == row_id);
    let select = move |_: ev::MouseEvent| active_id.set(row_id);
    let indicator_view = move || {
        let shows = is_active.get();
        shows.then(|| view! { <ActiveIndicator travel=indicator transition=transition /> })
    };
    view! {
        <button
            type="button"
            aria-current=move || current_of(is_active.get())
            on:click=select
            class=move || row_class_of(is_active.get())
        >
            {indicator_view}
            {children()}
        </button>
    }
}

#[component]
fn CountCap(count: u32, #[prop(into)] label: String) -> impl IntoView {
    view! {
        <span class="ml-auto flex">
            <Kbd attr:aria-hidden="true">{count}</Kbd>
            <span class="sr-only">{label}</span>
        </span>
    }
}

#[component]
fn WorkspaceSwitcher() -> impl IntoView {
    let workspace_id = RwSignal::new("lattice".to_string());
    let workspace = Signal::derive(move || workspace_of(&workspace_id.get()));
    let workspace_key = Signal::derive(move || workspace.get().id.to_string());
    let value = Signal::derive(move || workspace_id.get());
    let change_workspace = move |next: String| {
        if is_workspace_id(&next) {
            workspace_id.set(next);
        }
    };
    let items = move || {
        let items = WORKSPACES.iter().map(|item| {
            view! {
                <DropdownMenuRadioItem value=item.id close_on_click=true>
                    <WorkspaceTile workspace=*item />
                    {item.name}
                </DropdownMenuRadioItem>
            }
        });
        items.collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=WORKSPACE_TRIGGER>
                <Swap swap_key=workspace_key>
                    {move || view! { <WorkspaceTile workspace=workspace.get() /> }}
                </Swap>
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-[13px] leading-tight font-semibold">
                        {move || workspace.get().name}
                    </span>
                    <span class="text-muted-foreground truncate text-xs">
                        {move || workspace.get().plan}
                    </span>
                </span>
                <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-56">
                <DropdownMenuLabel>"Workspaces"</DropdownMenuLabel>
                <DropdownMenuRadioGroup value=value on_value_change=change_workspace>
                    {items}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
    .into_any()
}

#[component]
fn AccountMenu() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=ACCOUNT_TRIGGER>
                <PersonAvatar person=ACCOUNT presence=ACCOUNT.presence />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-[13px] font-medium">{ACCOUNT.name}</span>
                    <span class="text-muted-foreground truncate text-xs">{ACCOUNT.email}</span>
                </span>
                <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Top class="w-56">
                <DropdownMenuItem>
                    <UserIcon />
                    "Profile"
                </DropdownMenuItem>
                <DropdownMenuItem>
                    <SettingsIcon />
                    "Settings"
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive>
                    <LogOutIcon />
                    "Log out"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
    .into_any()
}

#[component]
fn WorkspaceSidebar() -> impl IntoView {
    let active_id = RwSignal::new("tasks");
    let are_projects_open = RwSignal::new(true);
    let indicator = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || travel_of(should_reduce_motion.get()));
    let projects_list_id = use_id();
    let toggle_projects = move |_: ev::MouseEvent| are_projects_open.update(|open| *open = !*open);
    let chevron_class = Signal::derive(move || fold_chevron_class_of(are_projects_open.get()));
    let nav_rows = NAV_ITEMS
        .iter()
        .map(|item| {
            let count_cap = item.count.map(|count| {
                let label = format!("{count} unread");
                view! { <CountCap count=count label=label /> }
            });
            view! {
                <li>
                    <SidebarRow
                        row_id=item.id
                        active_id=active_id
                        indicator=indicator
                        transition=transition
                    >
                        {row_glyph_of(item.icon)}
                        {item.label}
                        {count_cap}
                    </SidebarRow>
                </li>
            }
        })
        .collect_view();
    let list_id = projects_list_id.clone();
    let project_list = move || {
        let is_open = are_projects_open.get();
        let list_id = list_id.clone();
        is_open.then(move || {
            let rows = PROJECTS
                .iter()
                .map(|project| {
                    let open_tasks_label = format!("{} open tasks", project.open_tasks);
                    let timer = project.is_tracked.then(|| {
                        view! {
                            <span class="text-primary-ink flex items-center">
                                <ClockIcon class="size-3.5" stroke_width=2.25 />
                                <span class="sr-only">"Timer running"</span>
                            </span>
                        }
                    });
                    view! {
                        <li>
                            <SidebarRow
                                row_id=project.id
                                active_id=active_id
                                indicator=indicator
                                transition=transition
                            >
                                <MeshTile seed=project.name color=project.color size=MeshTileSize::Sm />
                                <span class="min-w-0 flex-1 truncate">{project.name}</span>
                                {timer}
                                <CountCap count=project.open_tasks label=open_tasks_label />
                            </SidebarRow>
                        </li>
                    }
                })
                .collect_view();
            let all_projects_label = format!("{ALL_PROJECTS_COUNT} projects");
            let archived_label = format!("{ARCHIVED_COUNT} archived projects");
            view! {
                <ul id=list_id class="isolate flex flex-col gap-px">
                    {rows}
                    <li>
                        <SidebarRow
                            row_id="all-projects"
                            active_id=active_id
                            indicator=indicator
                            transition=transition
                        >
                            <FoldersIcon class=ROW_GLYPH />
                            "All projects"
                            <CountCap count=ALL_PROJECTS_COUNT label=all_projects_label />
                        </SidebarRow>
                    </li>
                    <li>
                        <SidebarRow
                            row_id="archived"
                            active_id=active_id
                            indicator=indicator
                            transition=transition
                        >
                            <ArchiveIcon class=ROW_GLYPH />
                            "Archived"
                            <CountCap count=ARCHIVED_COUNT label=archived_label />
                        </SidebarRow>
                    </li>
                </ul>
            }
            .into_any()
        })
    };
    let projects = view! {
        <section aria-label="Projects" class="flex flex-col gap-px">
            <div class="flex items-center gap-0.5">
                <button
                    type="button"
                    aria-expanded=move || are_projects_open.get().to_string()
                    aria-controls=projects_list_id
                    on:click=toggle_projects
                    class=PROJECTS_TOGGLE
                >
                    "Projects"
                    <ChevronDownIcon class=chevron_class />
                </button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    class="text-muted-foreground"
                    attr:aria-label="Create project"
                >
                    <PlusIcon />
                </Button>
            </div>
            <AnimatedSize>{project_list}</AnimatedSize>
        </section>
    }
    .into_any();
    view! {
        <nav aria-label="Workspace" class="flex min-h-full flex-col gap-4 p-3">
            <AsideTitle class="sr-only">"Navigation"</AsideTitle>
            <div class="flex items-center gap-1">
                <WorkspaceSwitcher />
                <AsideCloseButton label="Close navigation" />
            </div>
            <ul class="isolate flex flex-col gap-px">{nav_rows}</ul>
            {projects}
            <div class="mt-auto pt-6">
                <AccountMenu />
            </div>
        </nav>
    }
}

/// A workspace navigation: a workspace switcher, pages, projects that fold
/// and the account menu.
#[component]
pub fn Aside06() -> impl IntoView {
    view! {
        <AsidePreview trigger_label="Open navigation" side=SheetSide::Left class="max-w-72">
            <WorkspaceSidebar />
        </AsidePreview>
    }
}
