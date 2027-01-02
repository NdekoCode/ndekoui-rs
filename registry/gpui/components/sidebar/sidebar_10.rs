use ndekoui_gpui::html;
use ndekoui_gpui::icons::StarIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::reorder_list::ReorderList;
use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageView, glyph};
use crate::components::sidebar::parts::pages::{PAGES, Page, page_of};
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarInset, SidebarMenu, SidebarMenuAction, SidebarMenuButton, SidebarMenuItem,
    SidebarProvider,
};

const FIRST_FAVOURITES: [&str; 3] = ["orders", "customers", "reports"];

fn favourite_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .w_full()
        .min_w_0()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_1()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| {
            look.text_color(theme().muted_foreground)
                .size_4()
                .flex_shrink_0()
        })
}

fn no_favourite_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .bg(theme().foreground.opacity(0.03))
        .rounded(theme().radius_lg)
        .px_3()
        .py_4()
        .text_center()
        .text_xs()
        .line_height(rems(1.0))
        .balance()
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

struct PageRow {
    key: Key,
    page: &'static Page,
    active: Signal<String>,
    favourites: Signal<Vec<String>>,
}

component!(PageRow);

impl PageRow {
    #[track_caller]
    pub fn new(
        page: &'static Page,
        active: Signal<String>,
        favourites: Signal<Vec<String>>,
    ) -> Self {
        Self {
            key: Key::here(),
            page,
            active,
            favourites,
        }
    }
}

impl RenderOnce for PageRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            page,
            active,
            favourites,
            ..
        } = self;

        let active = active;
        let favourites = favourites;
        let is_starred = favourites.read().iter().any(|id| id == page.id);
        SidebarMenuItem::new()
            .child(
                SidebarMenuButton::new()
                    .is_active(active() == page.id)
                    .on_click({
                        let page = page;
                        move |_| active.set(page.id.to_string())
                    })
                    .child(glyph(page.icon))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(page.label),
                    ),
            )
            .child(
                SidebarMenuAction::new()
                    .label(format!("{}: {}", star_label_of(is_starred), page.label))
                    .shows_on_hover(!is_starred)
                    .pressed(is_starred)
                    .on_click(move |_| {
                        let next = toggled(&favourites.peek(), page.id);
                        favourites.set(next);
                    })
                    .child(StarIcon::new().look(star_look_of(is_starred))),
            )
    }
}

pub struct Sidebar10 {
    key: Key,
}

component!(Sidebar10);
ndekoui_gpui::default_new!(Sidebar10);

#[allow(dead_code)]
impl Sidebar10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || "customers".to_string());
        let favourites = use_signal(window, cx, || FIRST_FAVOURITES.map(String::from).to_vec());
        let has_favourites = !favourites.read().is_empty();
        let get_key = use_callback(window, cx, |id: String| id);
        let get_label = use_callback(window, cx, |id: String| page_of(&id).label.to_string());
        let render_item = use_callback(window, cx, {
            let active = active.clone();
            move |id: String| {
                let page = page_of(&id);
                html::button()
                    .look(favourite_look())
                    .on_click({
                        let active = active.clone();
                        move |_| active.set(id.clone())
                    })
                    .child(glyph(page.icon))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(page.label),
                    )
                    .into_any_element()
            }
        });
        DemoFrame::new().child(
            SidebarProvider::new()
                .look(Look::new().h_full())
                .contained(true)
                .breakpoint(SidebarBreakpoint::Compact)
                .child(
                    Sidebar::new()
                        .label("Halden navigation")
                        .width("17rem")
                        .child(SidebarHeader::new().child(BrandRow::new().name("Halden")))
                        .child(
                            SidebarContent::new()
                                .child(
                                    SidebarGroup::new()
                                        .child(SidebarGroupLabel::new().child("Favourites"))
                                        .map(|parent| {
                                            if has_favourites {
                                                return parent.child(
                                                    ReorderList::new()
                                                        .look(Look::new().gap_1())
                                                        .items(favourites())
                                                        .on_reorder(move |next: Vec<String>| {
                                                            favourites.set(next)
                                                        })
                                                        .get_key(move |event| get_key.call(event))
                                                        .get_label(move |event| {
                                                            get_label.call(event)
                                                        })
                                                        .render_item(move |event| {
                                                            render_item.call(event)
                                                        })
                                                        .aria_label("Favourites"),
                                                );
                                            }
                                            parent.child(
                                                div()
                                                    .look(no_favourite_look())
                                                    .child("Star a page below to keep it at hand"),
                                            )
                                        }),
                                )
                                .child(
                                    SidebarGroup::new()
                                        .child(SidebarGroupLabel::new().child("All pages"))
                                        .child(SidebarMenu::new().children(PAGES.iter().map(
                                            |page| {
                                                PageRow::new(page, active, favourites).key(page.id)
                                            },
                                        ))),
                                ),
                        ),
                )
                .child(
                    SidebarInset::new()
                        .children(PageView::new(page_of(&active())).roots(window, cx)),
                ),
        )
    }
}
