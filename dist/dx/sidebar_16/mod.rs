use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, use_drag,
};

use crate::components::sidebar_16::parts::demo::{BrandRow, DemoFrame, PageButton, PageView};
use crate::components::sidebar_16::parts::pages::{page_of, pages_of};
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarCollapsible, SidebarContent, SidebarGroup, SidebarHeader,
    SidebarInset, SidebarMenu, SidebarProvider, use_sidebar,
};

const MAIN: [&str; 6] = ["inbox", "tasks", "orders", "customers", "reports", "files"];

const DEFAULT_WIDTH: f64 = 240.0;

const MIN_WIDTH: f64 = 180.0;

const MAX_WIDTH: f64 = 340.0;

const FOLD_BELOW: f64 = 130.0;

const KEY_STEP: f64 = 10.0;

const STILL: DragLimits = DragLimits::Sides(BoxSides {
    left: Some(0.0),
    right: Some(0.0),
    top: None,
    bottom: None,
});

const EDGE: &str = "group/edge absolute inset-y-0 right-0 z-20 hidden w-2.5 cursor-col-resize touch-none justify-end outline-none in-data-[slot=sidebar]:flex";

const EDGE_LINE: &str = "group-hover/edge:bg-foreground/20 group-focus-visible/edge:bg-primary group-data-dragging/edge:bg-primary h-full w-0.5 bg-transparent transition-colors duration-150";

fn bounded(width: f64) -> f64 {
    let at_least = width.max(MIN_WIDTH);
    at_least.min(MAX_WIDTH)
}

fn css_width_of(width: f64) -> String {
    format!("{width}px")
}

fn dragging_mark_of(is_dragging: bool) -> Option<&'static str> {
    is_dragging.then_some("")
}

fn width_text_of(is_open: bool, width: f64) -> String {
    if !is_open {
        return "Folded to icons".to_string();
    }
    format!("{} pixels wide", width.round())
}

fn width_from_key(key: &Key, width: f64) -> Option<f64> {
    match key {
        Key::ArrowLeft => Some(bounded(width - KEY_STEP)),
        Key::ArrowRight => Some(bounded(width + KEY_STEP)),
        Key::Home => Some(MIN_WIDTH),
        Key::End => Some(MAX_WIDTH),
        _ => None,
    }
}

#[component]
fn ResizeEdge(width: Signal<f64>, is_open: Signal<bool>, is_resizing: Signal<bool>) -> Element {
    let mut width = width;
    let mut is_open = is_open;
    let mut is_resizing = is_resizing;
    let mut start_width = use_signal(|| DEFAULT_WIDTH);
    let on_start = use_callback(move |_: PanInfo| {
        start_width.set(width());
        is_resizing.set(true);
    });
    let on_drag = use_callback(move |info: PanInfo| {
        let wanted = start_width() + info.offset.x;
        let stays_open = wanted > FOLD_BELOW;
        is_open.set(stays_open);
        width.set(bounded(wanted));
    });
    let on_end = use_callback(move |_: PanInfo| is_resizing.set(false));
    let drag = use_drag(DragOptions {
        limits: STILL,
        elastic: DragElastic::Off,
        has_momentum: false,
        on_start: Some(on_start),
        on_drag: Some(on_drag),
        on_end: Some(on_end),
        ..DragOptions::new(Some(DragDirection::X))
    });
    let reset = move |_: MouseEvent| {
        width.set(DEFAULT_WIDTH);
        is_open.set(true);
    };
    let follow_keys = move |event: KeyboardEvent| {
        let Some(next) = width_from_key(&event.key(), width()) else {
            return;
        };
        event.prevent_default();
        is_open.set(true);
        width.set(next);
    };
    rsx! {
        div {
            role: "separator",
            tabindex: "0",
            aria_orientation: "vertical",
            aria_label: "Resize the sidebar",
            aria_valuemin: "{MIN_WIDTH}",
            aria_valuemax: "{MAX_WIDTH}",
            aria_valuenow: "{width().round()}",
            aria_valuetext: width_text_of(is_open(), width()),
            "data-dragging": dragging_mark_of(drag.is_dragging()),
            "data-ndekoui-drag": drag.mark(),
            onmounted: move |event| drag.on_mounted(event),
            ondoubleclick: reset,
            onkeydown: follow_keys,
            class: EDGE,
            span { class: EDGE_LINE }
        }
    }
}

#[component]
fn WideOnly(children: Element) -> Element {
    let sidebar = use_sidebar();
    if sidebar.is_narrow() {
        return rsx! {};
    }
    children
}

#[component]
pub fn Sidebar16() -> Element {
    let active = use_signal(|| "files".to_string());
    let width = use_signal(|| DEFAULT_WIDTH);
    let mut is_open = use_signal(|| true);
    let is_resizing = use_signal(|| false);
    rsx! {
        DemoFrame {
            SidebarProvider {
                contained: true,
                breakpoint: SidebarBreakpoint::Compact,
                open: is_open(),
                on_open_change: move |next: bool| is_open.set(next),
                class: "h-full",
                Sidebar {
                    collapsible: SidebarCollapsible::Icon,
                    label: "Halden navigation",
                    width: css_width_of(width()),
                    is_resizing: is_resizing(),
                    SidebarHeader {
                        BrandRow { name: "Halden" }
                    }
                    SidebarContent {
                        SidebarGroup {
                            SidebarMenu {
                                for page in pages_of(&MAIN) {
                                    PageButton { key: "{page.id}", page, active }
                                }
                            }
                        }
                    }
                    ResizeEdge { width, is_open, is_resizing }
                }
                SidebarInset {
                    PageView { page: page_of(&active()),
                        WideOnly {
                            span { class: "text-muted-foreground text-xs tabular-nums", "{width_text_of(is_open(), width())}" }
                        }
                    }
                    WideOnly {
                        p { class: "text-muted-foreground px-4 pb-4 text-xs",
                            "Drag the edge of the sidebar. Press it twice to go back to the usual width."
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
