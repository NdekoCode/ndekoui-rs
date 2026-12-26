use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, use_drag,
};

use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageButton, PageView};
use crate::components::sidebar::parts::pages::{page_of, pages_of};
use crate::components::ui::sidebar::{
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

fn width_from_key(key: &str, width: f64) -> Option<f64> {
    match key {
        "ArrowLeft" => Some(bounded(width - KEY_STEP)),
        "ArrowRight" => Some(bounded(width + KEY_STEP)),
        "Home" => Some(MIN_WIDTH),
        "End" => Some(MAX_WIDTH),
        _ => None,
    }
}

#[component]
fn ResizeEdge(
    width: RwSignal<f64>,
    is_open: RwSignal<bool>,
    is_resizing: RwSignal<bool>,
) -> impl IntoView {
    let start_width = StoredValue::new(DEFAULT_WIDTH);
    let on_start = move |_: PanInfo| {
        start_width.set_value(width.get_untracked());
        is_resizing.set(true);
    };
    let on_drag = move |info: PanInfo| {
        let wanted = start_width.get_value() + info.offset.x;
        let stays_open = wanted > FOLD_BELOW;
        is_open.set(stays_open);
        width.set(bounded(wanted));
    };
    let on_end = move |_: PanInfo| is_resizing.set(false);
    let drag = use_drag(DragOptions {
        limits: STILL,
        elastic: DragElastic::Off,
        has_momentum: false,
        on_start: Some(Callback::new(on_start)),
        on_drag: Some(Callback::new(on_drag)),
        on_end: Some(Callback::new(on_end)),
        ..DragOptions::new(Some(DragDirection::X))
    });
    let reset = move |_: ev::MouseEvent| {
        width.set(DEFAULT_WIDTH);
        is_open.set(true);
    };
    let follow_keys = move |event: ev::KeyboardEvent| {
        let Some(next) = width_from_key(&event.key(), width.get_untracked()) else {
            return;
        };
        event.prevent_default();
        is_open.set(true);
        width.set(next);
    };
    view! {
        <div
            role="separator"
            tabindex="0"
            aria-orientation="vertical"
            aria-label="Resize the sidebar"
            aria-valuemin=MIN_WIDTH.to_string()
            aria-valuemax=MAX_WIDTH.to_string()
            aria-valuenow=move || width.get().round().to_string()
            aria-valuetext=move || width_text_of(is_open.get(), width.get())
            data-dragging=move || dragging_mark_of(drag.is_dragging())
            node_ref=drag.node()
            on:dblclick=reset
            on:keydown=follow_keys
            class=EDGE
        >
            <span class=EDGE_LINE></span>
        </div>
    }
}

#[component]
fn WideOnly(children: ChildrenFn) -> impl IntoView {
    let sidebar = use_sidebar();
    view! { <Show when=move || !sidebar.is_narrow()>{children()}</Show> }
}

#[component]
pub fn Sidebar16() -> impl IntoView {
    let active = RwSignal::new("files".to_string());
    let width = RwSignal::new(DEFAULT_WIDTH);
    let is_open = RwSignal::new(true);
    let is_resizing = RwSignal::new(false);
    let follow = move |next: bool| is_open.set(next);
    let page = Signal::derive(move || page_of(&active.get()));
    let css_width = Signal::derive(move || css_width_of(width.get()));
    let buttons = move || {
        let buttons = pages_of(&MAIN)
            .into_iter()
            .map(move |page| view! { <PageButton page=page active=active /> });
        buttons.collect_view()
    };
    view! {
        <DemoFrame>
            <SidebarProvider
                contained=true
                breakpoint=SidebarBreakpoint::Compact
                open=is_open
                on_open_change=follow
                class="h-full"
            >
                <Sidebar
                    collapsible=SidebarCollapsible::Icon
                    label="Halden navigation"
                    width=css_width
                    is_resizing=is_resizing
                >
                    <SidebarHeader>
                        <BrandRow name="Halden" />
                    </SidebarHeader>
                    <SidebarContent>
                        <SidebarGroup>
                            <SidebarMenu>{buttons}</SidebarMenu>
                        </SidebarGroup>
                    </SidebarContent>
                    <ResizeEdge width=width is_open=is_open is_resizing=is_resizing />
                </Sidebar>
                <SidebarInset>
                    <PageView page=page>
                        <WideOnly>
                            <span class="text-muted-foreground text-xs tabular-nums">
                                {move || width_text_of(is_open.get(), width.get())}
                            </span>
                        </WideOnly>
                    </PageView>
                    <WideOnly>
                        <p class="text-muted-foreground px-4 pb-4 text-xs">
                            "Drag the edge of the sidebar. Press it twice to go back to the usual width."
                        </p>
                    </WideOnly>
                </SidebarInset>
            </SidebarProvider>
        </DemoFrame>
    }
}
