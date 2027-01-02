use gpui::{FocusHandle, Role};
use ndekoui_gpui::html::ScrollEvent;
use ndekoui_gpui::page::{PixelsVector2D, ScrollBehavior};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageBar};
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem,
    SidebarProvider,
};

#[derive(Clone)]
struct Chapter {
    id: &'static str,
    title: &'static str,
    part: &'static str,
    text: &'static str,
}

impl PartialEq for Chapter {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

static CHAPTERS: [Chapter; 8] = [
    Chapter {
        id: "welcome",
        title: "Welcome",
        part: "Start",
        text: "Harbor keeps your orders, stock and parcels in one place. This guide takes about ten minutes.",
    },
    Chapter {
        id: "install",
        title: "Install the app",
        part: "Start",
        text: "Download the app for your computer, open it and sign in with your work email.",
    },
    Chapter {
        id: "first-order",
        title: "Your first order",
        part: "Start",
        text: "Press New order, pick a customer and add at least one product. The total updates as you type.",
    },
    Chapter {
        id: "customers",
        title: "Customers",
        part: "Everyday work",
        text: "A customer holds addresses, notes and past orders. Two customers can be merged when they are the same.",
    },
    Chapter {
        id: "stock",
        title: "Stock counts",
        part: "Everyday work",
        text: "Count one shelf at a time. The app compares your count with the expected number and shows the gap.",
    },
    Chapter {
        id: "returns",
        title: "Returns",
        part: "Everyday work",
        text: "Open the order, choose the lines that come back and print the label for the parcel.",
    },
    Chapter {
        id: "api",
        title: "Connect your code",
        part: "Go further",
        text: "Create a key in the settings, then send it with every call. A key can be limited to reading.",
    },
    Chapter {
        id: "export",
        title: "Export data",
        part: "Go further",
        text: "Every list has an export button. Large exports arrive by email when they are ready.",
    },
];

const PARTS: [&str; 3] = ["Start", "Everyday work", "Go further"];

const CHAPTER_HEIGHT: f64 = 240.0;

const LOOK_AHEAD: f64 = 80.0;

fn chapter_look() -> Look {
    Look::new()
        .flex()
        .h(rems(15.0))
        .flex_col()
        .gap_2()
        .overflow_hidden()
        .pt_4()
}

fn page_look() -> Look {
    Look::new()
        .relative()
        .min_h_0()
        .flex_1()
        .overflow_y_scroll()
        .px_5()
        .pb_64()
}

fn progress_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .h_full()
        .origin(0.0, 0.5)
        .transition(Moves::MOVE, 150, Curve::Default)
        .motion_reduce(|look| look.no_transition())
}

fn chapters_in(part: &str) -> Vec<(usize, &'static Chapter)> {
    let chapters = CHAPTERS.iter().enumerate();
    chapters
        .filter(|(_, chapter)| chapter.part == part)
        .collect()
}

fn index_at(scroll_top: f64) -> usize {
    let position = (scroll_top + LOOK_AHEAD) / CHAPTER_HEIGHT;
    let index = position.floor().max(0.0) as usize;
    index.min(CHAPTERS.len() - 1)
}

fn top_of(index: usize) -> f64 {
    index as f64 * CHAPTER_HEIGHT
}

fn progress_style_of(index: usize) -> Look {
    let done = index + 1;
    let share = done as f64 / CHAPTERS.len() as f64;
    Look::new().scale_x(share as f32)
}

fn place_text_of(index: usize) -> String {
    format!("{} of {}", index + 1, CHAPTERS.len())
}

fn behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Instant;
    }
    ScrollBehavior::Smooth
}

async fn scroll_to(page: Option<FocusHandle>, index: usize, behavior: ScrollBehavior) {
    let Some(page) = page else {
        return;
    };
    let target = PixelsVector2D::new(0.0, top_of(index));
    let _ = page::scroll_node(&page, target, behavior);
}

pub struct Sidebar13 {
    key: Key,
}

component!(Sidebar13);
ndekoui_gpui::default_new!(Sidebar13);

#[allow(dead_code)]
impl Sidebar13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current = use_signal(window, cx, || 0_usize);
        let page = use_signal(window, cx, || None::<FocusHandle>);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let open_chapter = {
            let page = page.clone();
            move |index: usize| {
                let behavior = behavior_of(should_reduce_motion());
                spawn(scroll_to(page(), index, behavior));
            }
        };
        let follow_scroll = {
            let current = current.clone();
            move |event: ScrollEvent| {
                let index = index_at(event.scroll_top());
                let is_new = index != *current.peek();
                if is_new {
                    current.set(index);
                }
            }
        };
        let chapter = &CHAPTERS[current()];
        DemoFrame::new().child(
            SidebarProvider::new()
                .look(Look::new().h_full())
                .contained(true)
                .breakpoint(SidebarBreakpoint::Compact)
                .child(
                    Sidebar::new()
                        .label("Guide chapters")
                        .child(SidebarHeader::new().child(BrandRow::new().name("Harbor guide")))
                        .child(
                            SidebarContent::new().children(PARTS.into_iter().map(|part| {
                                SidebarGroup::new()
                                    .key(part)
                                    .look(Look::new().py_1())
                                    .child(SidebarGroupLabel::new().child(part))
                                    .child(SidebarMenu::new().children(
                                        chapters_in(part).into_iter().map(|(index, chapter)| {
                                            SidebarMenuItem::new().key(chapter.id).child(
                                                SidebarMenuButton::new()
                                                    .look(
                                                        Look::new().font_weight(FontWeight::NORMAL),
                                                    )
                                                    .size(SidebarMenuButtonSize::Sm)
                                                    .is_active(current() == index)
                                                    .on_click({
                                                        let open_chapter = open_chapter.clone();
                                                        move |_| open_chapter(index)
                                                    })
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .min_w_0()
                                                                    .flex_1()
                                                                    .truncate(),
                                                            )
                                                            .child(chapter.title),
                                                    ),
                                            )
                                        }),
                                    ))
                            })),
                        ),
                )
                .child(
                    SidebarInset::new()
                        .child(
                            PageBar::new().title(chapter.title).child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(place_text_of(current())),
                            ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.05))
                                        .h_0p5()
                                        .flex_shrink_0()
                                        .overflow_hidden(),
                                )
                                .data("aria-hidden", true)
                                .child(
                                    div().look(cn([progress_look(), progress_style_of(current())])),
                                ),
                        )
                        .child(
                            html::tag()
                                .look(page_look())
                                .tabindex(0)
                                .role(Role::Region)
                                .aria_label("Guide")
                                .on_scroll(follow_scroll)
                                .on_mounted(move |event: FocusHandle| page.set(Some(event)))
                                .children(CHAPTERS.iter().map(|chapter| {
                                    div()
                                        .id(chapter.id)
                                        .look(chapter_look())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(chapter.part),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_lg()
                                                        .line_height(relative(1.25))
                                                        .font_weight(FontWeight::SEMIBOLD),
                                                )
                                                .child(chapter.title),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .max_w(rems(35.0))
                                                        .text_size(px(13.0))
                                                        .line_height(relative(1.625)),
                                                )
                                                .child(chapter.text),
                                        )
                                })),
                        ),
                ),
        )
    }
}
