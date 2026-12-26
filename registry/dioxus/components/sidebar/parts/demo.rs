use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BoxIcon, Icon, IconProps};

use crate::components::sidebar::parts::pages::{Page, Record};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::sidebar::{
    SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarTrigger,
};

const FRAME: &str = "bg-card hairline-ring ring-border relative h-[36rem] w-full min-w-0 max-w-4xl overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BAR: &str = "flex h-12 shrink-0 items-center gap-2 px-3";

const BODY: &str = "flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto px-4 pb-4 transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none";

const RECORD: &str = "bg-foreground/[0.03] flex items-center gap-3 rounded-lg px-3 py-2.5";

const BRAND: &str = "flex h-8 min-w-0 items-center gap-2 overflow-hidden px-1 whitespace-nowrap";

const BRAND_TILE: &str = "bg-primary text-primary-foreground flex size-6 shrink-0 items-center justify-center rounded-md";

pub fn glyph(icon: Icon) -> Element {
    icon(IconProps::default())
}

#[component]
pub fn DemoFrame(children: Element) -> Element {
    rsx! {
        div { class: FRAME, {children} }
    }
}

#[component]
pub fn PageBar(#[props(into)] title: String, children: Element) -> Element {
    rsx! {
        div { class: BAR,
            SidebarTrigger {}
            h2 { class: "min-w-0 flex-1 truncate text-sm font-medium", "{title}" }
            {children}
        }
    }
}

#[component]
pub fn RecordList(records: &'static [Record]) -> Element {
    rsx! {
        ul { class: "flex flex-col gap-1.5",
            for record in records.iter() {
                li { key: "{record.title}", class: RECORD,
                    div { class: "min-w-0 flex-1",
                        p { class: "truncate text-[13px] font-medium", "{record.title}" }
                        p { class: "text-muted-foreground truncate text-xs", "{record.hint}" }
                    }
                    span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{record.meta}" }
                }
            }
        }
    }
}

#[component]
fn PageBody(page: &'static Page) -> Element {
    rsx! {
        div { class: BODY,
            p { class: "text-muted-foreground text-[13px]", "{page.summary}" }
            RecordList { records: page.records }
        }
    }
}

#[component]
pub fn PageView(page: &'static Page, children: Element) -> Element {
    rsx! {
        PageBar { title: page.label, {children} }
        for shown in std::iter::once(page) {
            PageBody { key: "{shown.id}", page: shown }
        }
    }
}

#[component]
pub fn PageButton(
    page: &'static Page,
    active: Signal<String>,
    #[props(default)] count: u32,
) -> Element {
    let mut active = active;
    let is_active = active() == page.id;
    let has_count = count > 0;
    rsx! {
        SidebarMenuItem {
            SidebarMenuButton {
                is_active,
                tooltip: page.label,
                onclick: move |_| active.set(page.id.to_string()),
                {glyph(page.icon)}
                span { class: "min-w-0 flex-1 truncate", "{page.label}" }
            }
            if has_count {
                SidebarMenuBadge { "{count}" }
            }
        }
    }
}

#[component]
pub fn BrandRow(#[props(into)] name: String) -> Element {
    rsx! {
        div { class: BRAND,
            span { class: BRAND_TILE,
                BoxIcon { class: "size-3.5" }
            }
            span { class: "min-w-0 flex-1 truncate text-sm font-semibold transition-opacity duration-150 group-data-[collapsed=icon]/sidebar:opacity-0", "{name}" }
        }
    }
}

#[component]
pub fn PersonFace(#[props(into)] name: String, #[props(into)] hint: String) -> Element {
    rsx! {
        Avatar { class: "size-6", seed: name.clone() }
        span { class: "flex min-w-0 flex-1 flex-col",
            span { class: "truncate text-[13px] font-medium", "{name}" }
            span { class: "text-muted-foreground truncate text-xs font-normal", "{hint}" }
        }
    }
}
