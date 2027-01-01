use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ArchiveIcon, ChartLineIcon, ChevronDownIcon, ChevronsUpDownIcon, CircleCheckIcon, ClockIcon,
    FoldersIcon, Icon, InboxIcon, LogOutIcon, PlusIcon, SettingsIcon, UserIcon, UsersIcon,
};
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::position::Side;
use ndekoui_gpui::prelude::*;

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

use super::parts::aside_frame::{AsideCloseButton, AsidePreview, AsideTitle};
use super::parts::motion::travel_of;
use super::parts::people::{PEOPLE, Person};
use super::parts::person_avatar::PersonAvatar;
use super::parts::swap::Swap;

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

#[derive(Clone)]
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

fn row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn indicator_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.07))
        .absolute()
        .inset_0()
        .z(-10)
        .rounded(theme().radius_md)
}

fn workspace_trigger_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .p_1p5()
        .text_left()
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn account_trigger_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .p_1p5()
        .text_left()
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

fn fold_chevron_look() -> Look {
    Look::new()
        .size_3()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn projects_toggle_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_7()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn row_glyph_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .flex_shrink_0()
}

fn workspace_of(workspace_id: &str) -> Workspace {
    let mut candidates = WORKSPACES.iter();
    let found = candidates.find(|candidate| candidate.id == workspace_id);
    found.copied().unwrap_or(WORKSPACES[0])
}

fn is_workspace_id(value: &str) -> bool {
    WORKSPACES.iter().any(|workspace| workspace.id == value)
}

fn row_look_of(is_active: bool) -> Look {
    if is_active {
        return cn([row_look(), Look::new().font_weight(FontWeight::MEDIUM)]);
    }
    row_look()
}

fn current_of(is_active: bool) -> Option<&'static str> {
    is_active.then_some("page")
}

fn fold_chevron_look_of(are_projects_open: bool) -> Look {
    if are_projects_open {
        return fold_chevron_look();
    }
    cn([fold_chevron_look(), Look::new().rotate(-90.0)])
}

fn row_glyph_of(icon: Icon) -> AnyElement {
    icon.draw().look(row_glyph_look()).into_any_element()
}

struct WorkspaceTile {
    key: Key,
    workspace: Workspace,
}

component!(WorkspaceTile);

impl WorkspaceTile {
    #[track_caller]
    pub fn new(workspace: Workspace) -> Self {
        Self {
            key: Key::here(),
            workspace,
        }
    }
}

impl RenderOnce for WorkspaceTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { workspace, .. } = self;

        CompanyMark::new()
            .seed(workspace.name)
            .size(CompanyMarkSize::Lg)
    }
}

struct ActiveIndicator {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(ActiveIndicator);

impl ActiveIndicator {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for ActiveIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div()
            .look(indicator_look())
            .data("aria-hidden", true)
            .carried(mark)
    }
}

struct SidebarRow {
    key: Key,
    row_id: &'static str,
    active_id: Signal<&'static str>,
    indicator: TravelGroup,
    transition: Transition,
    children: Vec<AnyElement>,
}

component!(SidebarRow);

impl SidebarRow {
    #[track_caller]
    pub fn new(
        active_id: Signal<&'static str>,
        indicator: TravelGroup,
        transition: Transition,
    ) -> Self {
        Self {
            key: Key::here(),
            row_id: "",
            active_id,
            indicator,
            transition,
            children: Vec::new(),
        }
    }

    pub fn row_id(mut self, row_id: &'static str) -> Self {
        self.row_id = row_id;
        self
    }
}

impl ParentElement for SidebarRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SidebarRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            row_id,
            active_id,
            indicator,
            transition,
            children,
            ..
        } = self;

        let active_id = active_id;
        let is_active = active_id() == row_id;
        html::button()
            .look(row_look_of(is_active))
            .when_some(current_of(is_active), |parent, text| {
                parent.aria_current(text)
            })
            .on_click(move |_| active_id.set(row_id))
            .when(is_active, |parent| {
                parent.child(ActiveIndicator::new(indicator, transition))
            })
            .children(children)
    }
}

struct CountCap {
    key: Key,
    count: u32,
    label: String,
}

component!(CountCap);

impl CountCap {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            count: 0,
            label: String::new(),
        }
    }

    pub fn count(mut self, count: u32) -> Self {
        self.count = count;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for CountCap {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { count, label, .. } = self;

        div()
            .look(Look::new().ml_auto().flex())
            .child(
                Kbd::new()
                    .data("aria-hidden", true)
                    .child(count.to_string()),
            )
            .child(div().look(Look::new().sr_only()).child(label))
    }
}

struct WorkspaceSwitcher {
    key: Key,
}

component!(WorkspaceSwitcher);

impl WorkspaceSwitcher {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WorkspaceSwitcher {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let workspace_id = use_signal(window, cx, || "lattice".to_string());
        let workspace = workspace_of(&workspace_id.read());
        let change_workspace = {
            let workspace_id = workspace_id.clone();
            move |next: String| {
                if is_workspace_id(&next) {
                    workspace_id.set(next);
                }
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(workspace_trigger_look())
                    .child(Swap::new().swap_key(workspace.id).content({
                        let workspace = workspace.clone();
                        move || WorkspaceTile::new(workspace)
                    }))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .line_height(relative(1.25))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(workspace.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(workspace.plan),
                            ),
                    )
                    .child(
                        ChevronsUpDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_56())
                    .child(DropdownMenuLabel::new().child("Workspaces"))
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(workspace_id())
                            .on_value_change(change_workspace)
                            .children(WORKSPACES.iter().map(|item| {
                                DropdownMenuRadioItem::new()
                                    .key(item.id)
                                    .value(item.id)
                                    .close_on_click(true)
                                    .child(WorkspaceTile::new(*item))
                                    .child(item.name)
                            })),
                    ),
            )
    }
}

struct AccountMenu {
    key: Key,
}

component!(AccountMenu);

impl AccountMenu {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AccountMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(account_trigger_look())
                    .child(PersonAvatar::new(ACCOUNT).presence(ACCOUNT.presence))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(ACCOUNT.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(ACCOUNT.email),
                            ),
                    )
                    .child(
                        ChevronsUpDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_56())
                    .side(Side::Top)
                    .child(
                        DropdownMenuItem::new()
                            .child(UserIcon::new())
                            .child("Profile"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .child(SettingsIcon::new())
                            .child("Settings"),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .variant(DropdownMenuItemVariant::Destructive)
                            .child(LogOutIcon::new())
                            .child("Log out"),
                    ),
            )
    }
}

struct WorkspaceSidebar {
    key: Key,
}

component!(WorkspaceSidebar);

impl WorkspaceSidebar {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WorkspaceSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active_id = use_signal(window, cx, || "tasks");
        let are_projects_open = use_signal(window, cx, || true);
        let indicator = use_travel_group(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let transition = travel_of(should_reduce_motion());
        let is_open = are_projects_open();
        let toggle_projects = move |_| {
            let next = !are_projects_open();
            are_projects_open.set(next);
        };
        div()
            .look(Look::new().flex().min_h_full().flex_col().gap_4().p_3())
            .role(Role::Navigation)
            .aria_label("Workspace")
            .child(
                AsideTitle::new()
                    .look(Look::new().sr_only())
                    .child("Navigation"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .child(WorkspaceSwitcher::new())
                    .child(AsideCloseButton::new().label("Close navigation")),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_px())
                    .role(Role::List)
                    .children(NAV_ITEMS.iter().map(|item| {
                        div().id(item.id).child(
                            SidebarRow::new(active_id, indicator, transition)
                                .row_id(item.id)
                                .child(row_glyph_of(item.icon))
                                .child(item.label)
                                .when_some(item.count, |parent, count| {
                                    parent.child(
                                        CountCap::new()
                                            .count(count)
                                            .label(format!("{count} unread")),
                                    )
                                }),
                        )
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_px())
                    .role(Role::Region)
                    .aria_label("Projects")
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_0p5())
                            .child(
                                html::button()
                                    .look(projects_toggle_look())
                                    .aria_expanded(is_open)
                                    .on_click(toggle_projects)
                                    .child("Projects")
                                    .child(
                                        ChevronDownIcon::new().look(fold_chevron_look_of(is_open)),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("Create project")
                                    .child(PlusIcon::new()),
                            ),
                    )
                    .child(AnimatedSize::new().when(is_open, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().flex().flex_col().gap_px())
                                .role(Role::List)
                                .children(PROJECTS.iter().map(|project| {
                                    div().id(project.id).child(
                                        SidebarRow::new(active_id, indicator, transition)
                                            .row_id(project.id)
                                            .child(
                                                MeshTile::new()
                                                    .seed(project.name)
                                                    .color(css_color(project.color))
                                                    .size(MeshTileSize::Sm),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().min_w_0().flex_1().truncate())
                                                    .child(project.name),
                                            )
                                            .when(project.is_tracked, |parent| {
                                                parent.child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().primary_ink)
                                                                .flex()
                                                                .items_center(),
                                                        )
                                                        .child(
                                                            ClockIcon::new()
                                                                .look(Look::new().size_3p5())
                                                                .stroke_width(2.25),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(Look::new().sr_only())
                                                                .child("Timer running"),
                                                        ),
                                                )
                                            })
                                            .child(
                                                CountCap::new().count(project.open_tasks).label(
                                                    format!("{} open tasks", project.open_tasks),
                                                ),
                                            ),
                                    )
                                }))
                                .child(
                                    div().child(
                                        SidebarRow::new(active_id, indicator, transition)
                                            .row_id("all-projects")
                                            .child(FoldersIcon::new().look(row_glyph_look()))
                                            .child("All projects")
                                            .child(
                                                CountCap::new().count(ALL_PROJECTS_COUNT).label(
                                                    format!("{ALL_PROJECTS_COUNT} projects"),
                                                ),
                                            ),
                                    ),
                                )
                                .child(
                                    div().child(
                                        SidebarRow::new(active_id, indicator, transition)
                                            .row_id("archived")
                                            .child(ArchiveIcon::new().look(row_glyph_look()))
                                            .child("Archived")
                                            .child(CountCap::new().count(ARCHIVED_COUNT).label(
                                                format!("{ARCHIVED_COUNT} archived projects"),
                                            )),
                                    ),
                                ),
                        )
                    })),
            )
            .child(
                div()
                    .look(Look::new().mt_auto().pt_6())
                    .child(AccountMenu::new()),
            )
    }
}

fn workspace_sidebar(_: ()) -> AnyElement {
    WorkspaceSidebar::new().into_any_element()
}

pub struct Aside06 {
    key: Key,
}

component!(Aside06);
ndekoui_gpui::default_new!(Aside06);

#[allow(dead_code)]
impl Aside06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Aside06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        AsidePreview::new(workspace_sidebar)
            .look(Look::new().max_w_72())
            .trigger_label("Open navigation")
            .side(SheetSide::Left)
    }
}
