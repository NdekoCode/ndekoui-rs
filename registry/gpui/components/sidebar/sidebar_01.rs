use gpui::ClickEvent;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;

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

fn empty_look() -> Look {
    Look::new()
        .flex()
        .flex_1()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .px_6()
        .pb_12()
        .text_center()
}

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

struct PageGroup {
    key: Key,
    label: &'static str,
    ids: Vec<&'static str>,
    active: Signal<String>,
    unread: u32,
}

component!(PageGroup);

impl PageGroup {
    #[track_caller]
    pub fn new(ids: Vec<&'static str>, active: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            label: "",
            ids,
            active,
            unread: 0,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn unread(mut self, unread: u32) -> Self {
        self.unread = unread;
        self
    }
}

impl RenderOnce for PageGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            ids,
            active,
            unread,
            ..
        } = self;

        SidebarGroup::new()
            .child(SidebarGroupLabel::new().child(label))
            .child(
                SidebarMenu::new().children(pages_of(&ids).into_iter().map(|page| {
                    PageButton::new(page, active)
                        .key(page.id)
                        .count(count_for(page.id, unread))
                })),
            )
    }
}

struct ProjectButton {
    key: Key,
    name: String,
    active: Signal<String>,
}

component!(ProjectButton);

impl ProjectButton {
    #[track_caller]
    pub fn new(active: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            active,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
}

impl RenderOnce for ProjectButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, active, .. } = self;

        let active = active;
        let id = project_id_of(&name);
        let is_active = active() == id;
        SidebarMenuItem::new().child(
            SidebarMenuButton::new()
                .is_active(is_active)
                .tooltip(name.clone())
                .on_click(move |_| active.set(id.clone()))
                .child(
                    CompanyMark::new()
                        .look(Look::new().size_4().rounded(px(4.0)))
                        .seed(name.clone()),
                )
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1().truncate())
                        .child(name),
                ),
        )
    }
}

struct ProjectPane {
    key: Key,
    name: String,
    on_remove: EventHandler<String>,
}

roots!(ProjectPane);

impl ProjectPane {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderRoots for ProjectPane {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            name, on_remove, ..
        } = self;

        let removed = name.clone();
        Roots::new()
            .child(PageBar::new().title(name.clone()))
            .child(
                div()
                    .look(empty_look())
                    .child(
                        CompanyMark::new()
                            .seed(name.clone())
                            .size(CompanyMarkSize::Lg),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(format!("Nothing in {name} yet")),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("Tasks and files you add will show up here."),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_remove.call(removed.clone()))
                            .child("Remove project"),
                    ),
            )
    }
}

pub struct Sidebar01 {
    key: Key,
}

component!(Sidebar01);
ndekoui_gpui::default_new!(Sidebar01);

#[allow(dead_code)]
impl Sidebar01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || "tasks".to_string());
        let projects = use_signal(window, cx, || FIRST_PROJECTS.map(String::from).to_vec());
        let message = use_signal(window, cx, String::new);
        let has_read_inbox = use_memo(window, cx, {
            let active = active.clone();
            move || active() == "inbox"
        });
        let unread = use_signal(window, cx, || UNREAD);
        use_effect(window, cx, {
            let unread = unread.clone();
            move || {
                if has_read_inbox() {
                    unread.set(0);
                }
            }
        });
        let is_full = projects.read().len() >= MAX_PROJECTS;
        let open_project = project_of(&active());
        let add_project = {
            let active = active.clone();
            let message = message.clone();
            let projects = projects.clone();
            move |_: ClickEvent| {
                if is_full {
                    message.set("Six projects is the limit of this list".to_string());
                    return;
                }
                let name = next_project_name(&projects.peek());
                projects.write().push(name.clone());
                active.set(project_id_of(&name));
                message.set(format!("{name} added"));
            }
        };
        let remove_project = {
            let active = active.clone();
            let message = message.clone();
            let projects = projects.clone();
            move |name: String| {
                projects.write().retain(|project| *project != name);
                active.set("tasks".to_string());
                message.set(format!("{name} removed"));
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
                            .label("Halden navigation")
                            .child(SidebarHeader::new().child(BrandRow::new().name("Halden")))
                            .child(
                                SidebarContent::new()
                                    .child(
                                        PageGroup::new(WORK.to_vec(), active)
                                            .label("Work")
                                            .unread(unread()),
                                    )
                                    .child(
                                        PageGroup::new(RECORDS.to_vec(), active)
                                            .label("Records")
                                            .unread(0),
                                    )
                                    .child(
                                        SidebarGroup::new()
                                            .child(SidebarGroupLabel::new().child("Projects"))
                                            .child(
                                                SidebarGroupAction::new()
                                                    .label("Add a project")
                                                    .on_click(add_project)
                                                    .child(PlusIcon::new()),
                                            )
                                            .child(SidebarMenu::new().children(
                                                projects().into_iter().map(|name| {
                                                    ProjectButton::new(active)
                                                        .key(name.clone())
                                                        .name(name.clone())
                                                }),
                                            )),
                                    ),
                            ),
                    )
                    .child(SidebarInset::new().map(|parent| {
                        if let Some(name) = open_project {
                            return parent.children(
                                ProjectPane::new()
                                    .name(name)
                                    .on_remove(remove_project)
                                    .roots(window, cx),
                            );
                        }
                        parent.children(PageView::new(page_of(&active())).roots(window, cx))
                    })),
            )
            .child(LiveRegion::new().message(message()))
    }
}
