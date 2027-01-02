use ndekoui_gpui::icons::{LifeBuoyIcon, LinkIcon, PlusIcon, StarIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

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

fn header_look() -> Look {
    Look::new()
        .flex()
        .h_12()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .px_3()
}

fn heading_look() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .items_end()
        .justify_between()
        .gap_3()
        .px_5()
        .pt_2()
        .pb_4()
}

fn star_look_of(is_starred: bool) -> Look {
    if is_starred {
        return Look::new()
            .text_color(theme().warning_foreground)
            .using(|look, vars| look.fill(vars.current()));
    }
    Look::new().text_color(theme().muted_foreground)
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

struct PageHeader {
    key: Key,
    page: &'static Page,
    starred: Signal<Vec<String>>,
}

component!(PageHeader);

impl PageHeader {
    #[track_caller]
    pub fn new(page: &'static Page, starred: Signal<Vec<String>>) -> Self {
        Self {
            key: Key::here(),
            page,
            starred,
        }
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { page, starred, .. } = self;

        let starred = starred;
        let is_starred = starred.read().iter().any(|id| id == page.id);
        div()
            .look(header_look())
            .child(SidebarTrigger::new())
            .child(
                Breadcrumb::new().child(
                    BreadcrumbList::new()
                        .look(Look::new().flex_nowrap())
                        .child(
                            BreadcrumbItem::new()
                                .look(Look::new().hidden().sm(|look| look.flex()))
                                .child("Halden"),
                        )
                        .child(
                            BreadcrumbSeparator::new()
                                .look(Look::new().hidden().sm(|look| look.flex())),
                        )
                        .child(
                            BreadcrumbItem::new().child(BreadcrumbPage::new().child(page.label)),
                        ),
                ),
            )
            .child(
                div()
                    .look(Look::new().ml_auto().flex().items_center().gap_1())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(star_label_of(is_starred))
                            .aria_pressed(is_starred)
                            .on_click(move |_| {
                                let next = toggled(&starred.peek(), page.id);
                                starred.set(next);
                            })
                            .child(StarIcon::new().look(star_look_of(is_starred))),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Copy a link to this page")
                            .on_click(move |_| {
                                toast::success("Link copied", ToastOptions::new());
                            })
                            .child(LinkIcon::new()),
                    ),
            )
    }
}

pub struct Sidebar08 {
    key: Key,
}

component!(Sidebar08);
ndekoui_gpui::default_new!(Sidebar08);

#[allow(dead_code)]
impl Sidebar08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || "invoices".to_string());
        let starred = use_signal(window, cx, || vec!["invoices".to_string()]);
        let page = page_of(&active());
        DemoFrame::new().child(
            SidebarProvider::new()
                .look(Look::new().h_full())
                .contained(true)
                .breakpoint(SidebarBreakpoint::Compact)
                .child(
                    Sidebar::new()
                        .variant(SidebarVariant::Inset)
                        .collapsible(SidebarCollapsible::Icon)
                        .label("Halden navigation")
                        .child(SidebarHeader::new().child(BrandRow::new().name("Halden")))
                        .child(SidebarContent::new().child(
                            SidebarGroup::new().child(
                                SidebarMenu::new().children(
                                    pages_of(&MAIN).into_iter().map(|option| {
                                        PageButton::new(option, active).key(option.id)
                                    }),
                                ),
                            ),
                        ))
                        .child(
                            SidebarFooter::new().child(
                                SidebarMenu::new().child(
                                    SidebarMenuItem::new().child(
                                        SidebarMenuButton::new()
                                            .href("#")
                                            .tooltip("Help center")
                                            .child(LifeBuoyIcon::new())
                                            .child(
                                                div()
                                                    .look(Look::new().min_w_0().flex_1().truncate())
                                                    .child("Help center"),
                                            ),
                                    ),
                                ),
                            ),
                        ),
                )
                .child(
                    SidebarInset::new()
                        .child(PageHeader::new(page, starred))
                        .child(
                            div()
                                .look(heading_look())
                                .child(
                                    div()
                                        .look(Look::new().flex().min_w_0().flex_col().gap_1())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_lg()
                                                        .line_height(relative(1.25))
                                                        .font_weight(FontWeight::SEMIBOLD),
                                                )
                                                .child(page.label),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_size(px(13.0)),
                                                )
                                                .child(page.summary),
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .on_click(move |_| {
                                            toast::message(
                                                "The new entry form would open here",
                                                ToastOptions::new(),
                                            );
                                        })
                                        .child(PlusIcon::new())
                                        .child("New"),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .min_h_0()
                                        .flex_1()
                                        .overflow_y_scroll()
                                        .px_5()
                                        .pb_5(),
                                )
                                .child(RecordList::new(page.records)),
                        ),
                ),
        )
    }
}
