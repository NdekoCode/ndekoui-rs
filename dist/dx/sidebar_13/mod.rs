use dioxus::html::ScrollBehavior;
use dioxus::html::geometry::PixelsVector2D;
use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;
use std::rc::Rc;

use crate::components::sidebar_13::parts::demo::{BrandRow, DemoFrame, PageBar};
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem,
    SidebarProvider,
};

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

const CHAPTER: &str = "flex h-60 flex-col gap-2 overflow-hidden pt-4";

const PAGE: &str = "relative min-h-0 flex-1 overflow-y-auto overscroll-contain px-5 pb-64";

const PROGRESS: &str =
    "bg-primary h-full origin-left transition-transform duration-150 motion-reduce:transition-none";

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

fn progress_style_of(index: usize) -> String {
    let done = index + 1;
    let share = done as f64 / CHAPTERS.len() as f64;
    format!("transform:scaleX({share})")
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

async fn scroll_to(page: Option<Rc<MountedData>>, index: usize, behavior: ScrollBehavior) {
    let Some(page) = page else {
        return;
    };
    let target = PixelsVector2D::new(0.0, top_of(index));
    let _ = page.scroll(target, behavior).await;
}

#[component]
pub fn Sidebar13() -> Element {
    let mut current = use_signal(|| 0_usize);
    let mut page = use_signal(|| None::<Rc<MountedData>>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let open_chapter = move |index: usize| {
        let behavior = behavior_of(should_reduce_motion());
        spawn(scroll_to(page(), index, behavior));
    };
    let follow_scroll = move |event: ScrollEvent| {
        let index = index_at(event.scroll_top());
        let is_new = index != *current.peek();
        if is_new {
            current.set(index);
        }
    };
    let chapter = &CHAPTERS[current()];
    rsx! {
        DemoFrame {
            SidebarProvider { contained: true, breakpoint: SidebarBreakpoint::Compact, class: "h-full",
                Sidebar { label: "Guide chapters",
                    SidebarHeader {
                        BrandRow { name: "Harbor guide" }
                    }
                    SidebarContent {
                        for part in PARTS {
                            SidebarGroup { key: "{part}", class: "py-1",
                                SidebarGroupLabel { "{part}" }
                                SidebarMenu {
                                    for (index, chapter) in chapters_in(part) {
                                        SidebarMenuItem { key: "{chapter.id}",
                                            SidebarMenuButton {
                                                size: SidebarMenuButtonSize::Sm,
                                                is_active: current() == index,
                                                class: "font-normal",
                                                onclick: move |_| open_chapter(index),
                                                span { class: "min-w-0 flex-1 truncate", "{chapter.title}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                SidebarInset {
                    PageBar { title: chapter.title,
                        span { class: "text-muted-foreground text-xs tabular-nums", "{place_text_of(current())}" }
                    }
                    div { class: "bg-foreground/[0.05] h-0.5 shrink-0 overflow-hidden", aria_hidden: "true",
                        div { class: PROGRESS, style: progress_style_of(current()) }
                    }
                    div {
                        class: PAGE,
                        tabindex: "0",
                        role: "region",
                        aria_label: "Guide",
                        onscroll: follow_scroll,
                        onmounted: move |event: MountedEvent| page.set(Some(event.data())),
                        for chapter in CHAPTERS.iter() {
                            section { key: "{chapter.id}", class: CHAPTER,
                                p { class: "text-muted-foreground text-xs", "{chapter.part}" }
                                h3 { class: "text-lg leading-tight font-semibold", "{chapter.title}" }
                                p { class: "max-w-prose text-[13px] leading-relaxed", "{chapter.text}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
