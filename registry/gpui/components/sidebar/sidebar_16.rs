use gpui::{ClickEvent, Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::motion::{
    BoxSides, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo, use_drag,
};
use ndekoui_gpui::prelude::*;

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

fn edge_look() -> Look {
    Look::new()
        .group("edge")
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .z(20)
        .hidden()
        .w_2p5()
        .cursor_col_resize()
        .justify_end()
        .in_data("slot=sidebar", |look| look.flex())
}

fn edge_line_look() -> Look {
    Look::new()
        .h_full()
        .w_0p5()
        .bg(transparent_black())
        .transition(Moves::COLORS, 150, Curve::Default)
        .group_hover("edge", |look| look.bg(theme().foreground.opacity(0.2)))
        .group_focus_visible("edge", |look| look.bg(theme().primary))
        .group_data("edge", "dragging", |look| look.bg(theme().primary))
}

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

fn width_from_key(key: &WebKey, width: f64) -> Option<f64> {
    match key {
        WebKey::ArrowLeft => Some(bounded(width - KEY_STEP)),
        WebKey::ArrowRight => Some(bounded(width + KEY_STEP)),
        WebKey::Home => Some(MIN_WIDTH),
        WebKey::End => Some(MAX_WIDTH),
        _ => None,
    }
}

struct ResizeEdge {
    key: Key,
    width: Signal<f64>,
    is_open: Signal<bool>,
    is_resizing: Signal<bool>,
}

component!(ResizeEdge);

impl ResizeEdge {
    #[track_caller]
    pub fn new(width: Signal<f64>, is_open: Signal<bool>, is_resizing: Signal<bool>) -> Self {
        Self {
            key: Key::here(),
            width,
            is_open,
            is_resizing,
        }
    }
}

impl RenderOnce for ResizeEdge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            width,
            is_open,
            is_resizing,
            ..
        } = self;

        let width = width;
        let is_open = is_open;
        let is_resizing = is_resizing;
        let start_width = use_signal(window, cx, || DEFAULT_WIDTH);
        let on_start = use_callback(window, cx, {
            let is_resizing = is_resizing.clone();
            let start_width = start_width.clone();
            let width = width.clone();
            move |_: PanInfo| {
                start_width.set(width());
                is_resizing.set(true);
            }
        });
        let on_drag = use_callback(window, cx, {
            let is_open = is_open.clone();
            let width = width.clone();
            move |info: PanInfo| {
                let wanted = start_width() + info.offset.x;
                let stays_open = wanted > FOLD_BELOW;
                is_open.set(stays_open);
                width.set(bounded(wanted));
            }
        });
        let on_end = use_callback(window, cx, move |_: PanInfo| is_resizing.set(false));
        let drag = use_drag(
            window,
            cx,
            DragOptions {
                limits: STILL,
                elastic: DragElastic::Off,
                has_momentum: false,
                on_start: Some(on_start),
                on_drag: Some(on_drag),
                on_end: Some(on_end),
                ..DragOptions::new(Some(DragDirection::X))
            },
        );
        let reset = {
            let is_open = is_open.clone();
            let width = width.clone();
            move |_: ClickEvent| {
                width.set(DEFAULT_WIDTH);
                is_open.set(true);
            }
        };
        let follow_keys = {
            let is_open = is_open.clone();
            let width = width.clone();
            move |event: KeyDownEvent| {
                let Some(next) = width_from_key(&html::key_of(&event), width()) else {
                    return;
                };
                prevent_default();
                is_open.set(true);
                width.set(next);
            }
        };
        html::tag()
            .look(edge_look())
            .role(Role::Splitter)
            .tabindex(0)
            .aria_orientation(gpui::Orientation::Vertical)
            .aria_label("Resize the sidebar")
            .aria_min_numeric_value(MIN_WIDTH)
            .aria_max_numeric_value(MAX_WIDTH)
            .aria_numeric_value(width().round())
            .aria_value(width_text_of(is_open(), width()))
            .data("dragging", dragging_mark_of(drag.is_dragging()).is_some())
            .data(
                "dragging=true",
                dragging_mark_of(drag.is_dragging()).is_some(),
            )
            .on_double_click(reset)
            .on_key_down(follow_keys)
            .child(div().look(edge_line_look()))
            .carried(drag)
    }
}

struct WideOnly {
    key: Key,
    children: Vec<AnyElement>,
}

component!(WideOnly);

impl WideOnly {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for WideOnly {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for WideOnly {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { children, .. } = self;

        let sidebar = use_sidebar(window, cx);
        if sidebar.is_narrow() {
            return Empty.into_any_element();
        }
        Roots::from(children).into_any_element()
    }
}

pub struct Sidebar16 {
    key: Key,
}

component!(Sidebar16);
ndekoui_gpui::default_new!(Sidebar16);

#[allow(dead_code)]
impl Sidebar16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || "files".to_string());
        let width = use_signal(window, cx, || DEFAULT_WIDTH);
        let is_open = use_signal(window, cx, || true);
        let is_resizing = use_signal(window, cx, || false);
        DemoFrame::new()
            .child(
                SidebarProvider::new()
                    .look(Look::new().h_full())
                    .contained(true)
                    .breakpoint(SidebarBreakpoint::Compact)
                    .open(is_open())
                    .on_open_change({
                        let is_open = is_open.clone();
                        move |next: bool| is_open.set(next)
                    })
                    .child(
                        Sidebar::new()
                            .collapsible(SidebarCollapsible::Icon)
                            .label("Halden navigation")
                            .width(css_width_of(width()))
                            .is_resizing(is_resizing())
                            .child(
                                SidebarHeader::new().child(BrandRow::new().name("Halden")),
                            )
                            .child(
                                SidebarContent::new()
                                    .child(
                                        SidebarGroup::new()
                                            .child(
                                                SidebarMenu::new()
                                                    .children(
                                                        pages_of(&MAIN)
                                                            .into_iter()
                                                            .map(|page| PageButton::new(page, active).key(page.id)),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(ResizeEdge::new(width, is_open, is_resizing)),
                    )
                    .child(
                        SidebarInset::new()
                            .children(
                                PageView::new(page_of(&active()))
                                    .child(
                                        WideOnly::new()
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .tabular(),
                                                    )
                                                    .child(width_text_of(is_open(), width())),
                                            ),
                                    ).roots(window, cx),)
                            .child(
                                WideOnly::new()
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .px_4()
                                                    .pb_4()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(
                                                "Drag the edge of the sidebar. Press it twice to go back to the usual width.",
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
