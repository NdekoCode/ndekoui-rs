use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ArchiveIcon, ChartLineIcon, ChevronDownIcon, ChevronsUpDownIcon, CircleCheckIcon, ClockIcon,
    FoldersIcon, Icon, IconProps, InboxIcon, LogOutIcon, PlusIcon, SettingsIcon, UserIcon,
    UsersIcon,
};
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::position::Side;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use self::parts::aside_frame::{AsideCloseButton, AsidePreview, AsideTitle};
use self::parts::motion::travel_of;
use self::parts::people::{PEOPLE, Person};
use self::parts::person_avatar::PersonAvatar;
use self::parts::swap::Swap;
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuTrigger,
};
use crate::components::kbd::Kbd;
use crate::components::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::sheet::SheetSide;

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

fn row_glyph_of(icon: Icon) -> Element {
    let props = IconProps {
        class: Some(ROW_GLYPH.to_string()),
        ..Default::default()
    };
    icon(props)
}

#[component]
fn WorkspaceTile(workspace: Workspace) -> Element {
    rsx! {
        CompanyMark { seed: workspace.name, size: CompanyMarkSize::Lg }
    }
}

/// The mark behind the active row, travelling from row to row as a
/// `layoutId` does.
#[component]
fn ActiveIndicator(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
            "aria-hidden": "true",
            class: INDICATOR,
        }
    }
}

#[component]
fn SidebarRow(
    row_id: &'static str,
    active_id: Signal<&'static str>,
    indicator: TravelGroup,
    transition: Transition,
    children: Element,
) -> Element {
    let mut active_id = active_id;
    let is_active = active_id() == row_id;
    rsx! {
        button {
            r#type: "button",
            "aria-current": current_of(is_active),
            onclick: move |_| active_id.set(row_id),
            class: row_class_of(is_active),
            if is_active {
                ActiveIndicator { travel: indicator, transition }
            }
            {children}
        }
    }
}

#[component]
fn CountCap(count: u32, #[props(into)] label: String) -> Element {
    rsx! {
        span { class: "ml-auto flex",
            Kbd { "aria-hidden": "true", "{count}" }
            span { class: "sr-only", "{label}" }
        }
    }
}

#[component]
fn WorkspaceSwitcher() -> Element {
    let mut workspace_id = use_signal(|| "lattice".to_string());
    let workspace = workspace_of(&workspace_id.read());
    let change_workspace = move |next: String| {
        if is_workspace_id(&next) {
            workspace_id.set(next);
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: WORKSPACE_TRIGGER,
                Swap { swap_key: workspace.id,
                    WorkspaceTile { workspace }
                }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-[13px] leading-tight font-semibold",
                        "{workspace.name}"
                    }
                    span { class: "text-muted-foreground truncate text-xs", "{workspace.plan}" }
                }
                ChevronsUpDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            }
            DropdownMenuContent { class: "w-56",
                DropdownMenuLabel { "Workspaces" }
                DropdownMenuRadioGroup { value: workspace_id(), on_value_change: change_workspace,
                    for item in WORKSPACES.iter() {
                        DropdownMenuRadioItem {
                            key: "{item.id}",
                            value: item.id,
                            close_on_click: true,
                            WorkspaceTile { workspace: *item }
                            "{item.name}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn AccountMenu() -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: ACCOUNT_TRIGGER,
                PersonAvatar { person: ACCOUNT, presence: ACCOUNT.presence }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-[13px] font-medium", "{ACCOUNT.name}" }
                    span { class: "text-muted-foreground truncate text-xs", "{ACCOUNT.email}" }
                }
                ChevronsUpDownIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            }
            DropdownMenuContent { side: Side::Top, class: "w-56",
                DropdownMenuItem {
                    UserIcon {}
                    "Profile"
                }
                DropdownMenuItem {
                    SettingsIcon {}
                    "Settings"
                }
                DropdownMenuSeparator {}
                DropdownMenuItem { variant: DropdownMenuItemVariant::Destructive,
                    LogOutIcon {}
                    "Log out"
                }
            }
        }
    }
}

#[component]
fn WorkspaceSidebar() -> Element {
    let active_id = use_signal(|| "tasks");
    let mut are_projects_open = use_signal(|| true);
    let indicator = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = travel_of(should_reduce_motion());
    let projects_list_id = use_id();
    let is_open = are_projects_open();
    let toggle_projects = move |_| {
        let next = !are_projects_open();
        are_projects_open.set(next);
    };
    rsx! {
        nav {
            "aria-label": "Workspace",
            class: "flex min-h-full flex-col gap-4 p-3",
            AsideTitle { class: "sr-only", "Navigation" }
            div { class: "flex items-center gap-1",
                WorkspaceSwitcher {}
                AsideCloseButton { label: "Close navigation" }
            }
            ul { class: "isolate flex flex-col gap-px",
                for item in NAV_ITEMS.iter() {
                    li { key: "{item.id}",
                        SidebarRow {
                            row_id: item.id,
                            active_id,
                            indicator,
                            transition,
                            {row_glyph_of(item.icon)}
                            "{item.label}"
                            if let Some(count) = item.count {
                                CountCap {
                                    count,
                                    label: format!("{count} unread"),
                                }
                            }
                        }
                    }
                }
            }
            section { "aria-label": "Projects", class: "flex flex-col gap-px",
                div { class: "flex items-center gap-0.5",
                    button {
                        r#type: "button",
                        "aria-expanded": "{is_open}",
                        "aria-controls": "{projects_list_id}",
                        onclick: toggle_projects,
                        class: PROJECTS_TOGGLE,
                        "Projects"
                        ChevronDownIcon { class: fold_chevron_class_of(is_open) }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        class: "text-muted-foreground",
                        aria_label: "Create project",
                        PlusIcon {}
                    }
                }
                AnimatedSize {
                    if is_open {
                        ul {
                            id: "{projects_list_id}",
                            class: "isolate flex flex-col gap-px",
                            for project in PROJECTS.iter() {
                                li { key: "{project.id}",
                                    SidebarRow {
                                        row_id: project.id,
                                        active_id,
                                        indicator,
                                        transition,
                                        MeshTile {
                                            seed: project.name,
                                            color: project.color,
                                            size: MeshTileSize::Sm,
                                        }
                                        span { class: "min-w-0 flex-1 truncate", "{project.name}" }
                                        if project.is_tracked {
                                            span { class: "text-primary-ink flex items-center",
                                                ClockIcon {
                                                    class: "size-3.5",
                                                    stroke_width: 2.25,
                                                }
                                                span { class: "sr-only", "Timer running" }
                                            }
                                        }
                                        CountCap {
                                            count: project.open_tasks,
                                            label: format!("{} open tasks", project.open_tasks),
                                        }
                                    }
                                }
                            }
                            li {
                                SidebarRow {
                                    row_id: "all-projects",
                                    active_id,
                                    indicator,
                                    transition,
                                    FoldersIcon { class: ROW_GLYPH }
                                    "All projects"
                                    CountCap {
                                        count: ALL_PROJECTS_COUNT,
                                        label: format!("{ALL_PROJECTS_COUNT} projects"),
                                    }
                                }
                            }
                            li {
                                SidebarRow {
                                    row_id: "archived",
                                    active_id,
                                    indicator,
                                    transition,
                                    ArchiveIcon { class: ROW_GLYPH }
                                    "Archived"
                                    CountCap {
                                        count: ARCHIVED_COUNT,
                                        label: format!("{ARCHIVED_COUNT} archived projects"),
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "mt-auto pt-6", AccountMenu {} }
        }
    }
}

fn workspace_sidebar(_: ()) -> Element {
    rsx! {
        WorkspaceSidebar {}
    }
}

/// A workspace navigation: a workspace switcher, pages, projects that fold
/// and the account menu.
#[component]
pub fn Aside06() -> Element {
    rsx! {
        AsidePreview {
            trigger_label: "Open navigation",
            side: SheetSide::Left,
            class: "max-w-72",
            content: workspace_sidebar,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
