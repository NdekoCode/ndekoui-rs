use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageBar};
use crate::components::ui::sidebar::{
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

fn smoothness_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "scroll-auto";
    }
    "scroll-smooth"
}

#[component]
pub fn Sidebar13() -> impl IntoView {
    let current = RwSignal::new(0_usize);
    let page = NodeRef::<leptos::html::Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let page_class = move || cn(&[PAGE, smoothness_of(should_reduce_motion.get())]);
    let open_chapter = move |index: usize| {
        let Some(page) = page.get_untracked() else {
            return;
        };
        page.set_scroll_top(top_of(index) as i32);
    };
    let follow_scroll = move |_: ev::Event| {
        let Some(page) = page.get_untracked() else {
            return;
        };
        let index = index_at(f64::from(page.scroll_top()));
        let is_new = index != current.get_untracked();
        if is_new {
            current.set(index);
        }
    };
    let title = Signal::derive(move || CHAPTERS[current.get()].title.to_string());
    let chapter_row = move |(index, chapter): (usize, &'static Chapter)| {
        let is_active = Signal::derive(move || current.get() == index);
        let open = move |_: ev::MouseEvent| open_chapter(index);
        view! {
            <SidebarMenuItem>
                <SidebarMenuButton
                    size=SidebarMenuButtonSize::Sm
                    is_active=is_active
                    class="font-normal"
                    on_click=open
                >
                    <span class="min-w-0 flex-1 truncate">{chapter.title}</span>
                </SidebarMenuButton>
            </SidebarMenuItem>
        }
    };
    let parts = move || {
        let parts = PARTS.into_iter().map(move |part| {
            let rows = chapters_in(part).into_iter().map(chapter_row);
            view! {
                <SidebarGroup class="py-1">
                    <SidebarGroupLabel>{part}</SidebarGroupLabel>
                    <SidebarMenu>{rows.collect_view()}</SidebarMenu>
                </SidebarGroup>
            }
        });
        parts.collect_view()
    };
    let chapters = CHAPTERS.iter().map(|chapter| {
        view! {
            <section class=CHAPTER>
                <p class="text-muted-foreground text-xs">{chapter.part}</p>
                <h3 class="text-lg leading-tight font-semibold">{chapter.title}</h3>
                <p class="max-w-prose text-[13px] leading-relaxed">{chapter.text}</p>
            </section>
        }
    });
    view! {
        <DemoFrame>
            <SidebarProvider contained=true breakpoint=SidebarBreakpoint::Compact class="h-full">
                <Sidebar label="Guide chapters">
                    <SidebarHeader>
                        <BrandRow name="Harbor guide" />
                    </SidebarHeader>
                    <SidebarContent>{parts}</SidebarContent>
                </Sidebar>
                <SidebarInset>
                    <PageBar title=title>
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {move || place_text_of(current.get())}
                        </span>
                    </PageBar>
                    <div
                        class="bg-foreground/[0.05] h-0.5 shrink-0 overflow-hidden"
                        aria-hidden="true"
                    >
                        <div class=PROGRESS style=move || progress_style_of(current.get())></div>
                    </div>
                    <div
                        node_ref=page
                        class=page_class
                        tabindex="0"
                        role="region"
                        aria-label="Guide"
                        on:scroll=follow_scroll
                    >
                        {chapters.collect_view()}
                    </div>
                </SidebarInset>
            </SidebarProvider>
        </DemoFrame>
    }
}
