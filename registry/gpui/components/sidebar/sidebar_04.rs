use ndekoui_gpui::icons::{ChevronsUpDownIcon, CreditCardIcon, LogOutIcon, PlusIcon, UserIcon};
use ndekoui_gpui::position::{Align, Side};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::sidebar::parts::demo::{DemoFrame, PageButton, PageView, PersonFace};
use crate::components::sidebar::parts::pages::{page_of, pages_of};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup,
    SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButtonSize, SidebarProvider,
    sidebar_menu_button_variants, use_sidebar,
};

#[derive(Clone)]
struct Workspace {
    name: &'static str,
    plan: &'static str,
    page_ids: [&'static str; 4],
}

static WORKSPACES: [Workspace; 3] = [
    Workspace {
        name: "Halden",
        plan: "Business plan",
        page_ids: ["inbox", "tasks", "customers", "reports"],
    },
    Workspace {
        name: "Harbor Freight Co",
        plan: "Team plan",
        page_ids: ["orders", "invoices", "customers", "files"],
    },
    Workspace {
        name: "Side projects",
        plan: "Free plan",
        page_ids: ["tasks", "calendar", "files", "inbox"],
    },
];

fn two_lines_look() -> Look {
    Look::new().flex().min_w_0().flex_1().flex_col()
}

fn line_look() -> Look {
    Look::new()
        .truncate()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
}

fn hint_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .truncate()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::NORMAL)
}

fn tile_look() -> Look {
    Look::new().size_6().rounded(theme().radius_md)
}

fn workspace_of(name: &str) -> &'static Workspace {
    let found = WORKSPACES.iter().find(|workspace| workspace.name == name);
    found.unwrap_or(&WORKSPACES[0])
}

fn menu_side_of(is_narrow: bool) -> Side {
    if is_narrow {
        return Side::Top;
    }
    Side::Right
}

struct WorkspaceMenu {
    key: Key,
    chosen: Signal<String>,
    on_choose: EventHandler<String>,
}

component!(WorkspaceMenu);

impl WorkspaceMenu {
    #[track_caller]
    pub fn new(chosen: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            chosen,
            on_choose: Callback::new(|_| {}),
        }
    }

    pub fn on_choose(mut self, on_choose: impl Fn(String) + 'static) -> Self {
        self.on_choose = Callback::new(on_choose);
        self
    }
}

impl RenderOnce for WorkspaceMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            chosen, on_choose, ..
        } = self;

        let workspace = workspace_of(&chosen());
        let trigger_look = sidebar_menu_button_variants(SidebarMenuButtonSize::Lg);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .child(CompanyMark::new().look(tile_look()).seed(workspace.name))
                    .child(
                        div()
                            .look(two_lines_look())
                            .child(div().look(line_look()).child(workspace.name))
                            .child(div().look(hint_look()).child(workspace.plan)),
                    )
                    .child(ChevronsUpDownIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(15.0)))
                    .child(DropdownMenuLabel::new().child("Workspaces"))
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(chosen())
                            .on_value_change(move |name: String| on_choose.call(name))
                            .children(WORKSPACES.iter().map(|option| {
                                DropdownMenuRadioItem::new()
                                    .key(option.name)
                                    .value(option.name)
                                    .close_on_click(true)
                                    .child(
                                        CompanyMark::new()
                                            .look(Look::new().size_5().rounded(theme().radius_sm))
                                            .seed(option.name),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1().truncate())
                                            .child(option.name),
                                    )
                            })),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .on_click(move |_| {
                                toast::message(
                                    "The new workspace form would open here",
                                    ToastOptions::new(),
                                );
                            })
                            .child(PlusIcon::new())
                            .child("New workspace"),
                    ),
            )
    }
}

struct UserMenuButton {
    key: Key,
}

component!(UserMenuButton);

impl UserMenuButton {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UserMenuButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sidebar = use_sidebar(window, cx);
        let trigger_look = sidebar_menu_button_variants(SidebarMenuButtonSize::Lg);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .children(
                        PersonFace::new()
                            .name("Naomi Adler")
                            .hint("naomi@halden.example")
                            .roots(window, cx),
                    )
                    .child(ChevronsUpDownIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(13.0)))
                    .side(menu_side_of(sidebar.is_narrow()))
                    .align(Align::End)
                    .child(
                        DropdownMenuItem::new()
                            .on_click(move |_| {
                                toast::message("Your profile would open here", ToastOptions::new());
                            })
                            .child(UserIcon::new())
                            .child("Profile"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .on_click(move |_| {
                                toast::message("Billing would open here", ToastOptions::new());
                            })
                            .child(CreditCardIcon::new())
                            .child("Billing"),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .on_click(move |_| {
                                toast::message("You would be signed out here", ToastOptions::new());
                            })
                            .child(LogOutIcon::new())
                            .child("Sign out"),
                    ),
            )
    }
}

pub struct Sidebar04 {
    key: Key,
}

component!(Sidebar04);
ndekoui_gpui::default_new!(Sidebar04);

#[allow(dead_code)]
impl Sidebar04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let chosen = use_signal(window, cx, || WORKSPACES[0].name.to_string());
        let active = use_signal(window, cx, || "tasks".to_string());
        let workspace = workspace_of(&chosen());
        let choose = {
            let active = active.clone();
            let chosen = chosen.clone();
            move |name: String| {
                let first_page = workspace_of(&name).page_ids[0];
                active.set(first_page.to_string());
                chosen.set(name);
            }
        };
        DemoFrame::new()
            .child(
                SidebarProvider::new()
                    .look(Look::new().h_full())
                    .contained(true)
                    .breakpoint(SidebarBreakpoint::Compact)
                    .child(
                        Sidebar::new()
                            .collapsible(SidebarCollapsible::Icon)
                            .label("Workspace navigation")
                            .child(
                                SidebarHeader::new()
                                    .child(WorkspaceMenu::new(chosen).on_choose(choose)),
                            )
                            .child(SidebarContent::new().child(SidebarGroup::new().child(
                                SidebarMenu::new().children(
                                    pages_of(&workspace.page_ids).into_iter().map(|page| {
                                        PageButton::new(page, active)
                                            .key(format!("{}-{}", workspace.name, page.id))
                                    }),
                                ),
                            )))
                            .child(SidebarFooter::new().child(UserMenuButton::new())),
                    )
                    .child(
                        SidebarInset::new().children(
                            PageView::new(page_of(&active()))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .truncate()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(workspace.name),
                                )
                                .roots(window, cx),
                        ),
                    ),
            )
            .child(LiveRegion::new().message(workspace.name))
    }
}
