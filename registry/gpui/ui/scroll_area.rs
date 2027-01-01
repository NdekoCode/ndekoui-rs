use gpui::{KeyDownEvent, Pixels, Point, ScrollHandle, point};
use gpui_base::{Scrollbar, ScrollbarAxis, ScrollbarMode, ScrollbarStyles};
use ndekoui_gpui::Orientation;
use ndekoui_gpui::control;
use ndekoui_gpui::control::use_focus_handle;
use ndekoui_gpui::prelude::*;
pub use ndekoui_gpui::scroll_area::EdgeThresholds;

/// What a browser scrolls by for an arrow, and the part of the box it scrolls by for a page.
const ARROW_STEP: Pixels = px(40.0);
const PAGE_SHARE: f32 = 0.875;

const BAR_WIDTH: Pixels = px(10.0);
const BAR_PADDING: Pixels = px(2.0);
const THUMB_WIDTH: Pixels = px(6.0);
const SHORTEST_THUMB: Pixels = px(16.0);

fn scroll_area() -> Look {
    Look::new().relative().min_h_0().overflow_hidden()
}

fn viewport() -> Look {
    let theme = theme();
    Look::new()
        .size_full()
        .overflow_scroll()
        .rounded_inherit()
        .focus_visible(move |look| look.ring(px(3.0), theme.ring.opacity(0.25)))
}

fn bar_styles(styles: ScrollbarStyles) -> ScrollbarStyles {
    let ink = theme().foreground;
    styles
        .track(|track| track.bg(transparent_black()).width(BAR_WIDTH))
        .track_hover(|track| track.bg(transparent_black()).width(BAR_WIDTH))
        .track_active(|track| track.bg(transparent_black()).width(BAR_WIDTH))
        .thumb(|thumb| {
            thumb
                .bg(ink.opacity(0.2))
                .width(THUMB_WIDTH)
                .inset(BAR_PADDING)
                .radius(THUMB_WIDTH)
                .min_length(SHORTEST_THUMB)
        })
        .thumb_hover(|thumb| {
            thumb
                .bg(ink.opacity(0.3))
                .width(THUMB_WIDTH)
                .inset(BAR_PADDING)
        })
        .thumb_active(|thumb| {
            thumb
                .bg(ink.opacity(0.3))
                .width(THUMB_WIDTH)
                .inset(BAR_PADDING)
        })
}

#[derive(Clone, Copy)]
struct ScrollScope {
    handle: CopyValue<ScrollHandle>,
    is_over: Signal<bool>,
}

impl ScrollScope {
    fn scrolls(self) -> bool {
        let room = self.handle.get().max_offset();
        room.x > px(0.0) || room.y > px(0.0)
    }

    fn move_to(self, next: Point<Pixels>) {
        let handle = self.handle.get();
        let room = handle.max_offset();
        let x = next.x.min(px(0.0)).max(-room.x);
        let y = next.y.min(px(0.0)).max(-room.y);
        handle.set_offset(point(x, y));
    }

    fn press_key(self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let handle = self.handle.get();
        let from = handle.offset();
        let page = handle.bounds().size.height * PAGE_SHARE;
        let is_back = event.keystroke.modifiers.shift;
        let next = match event.keystroke.key.as_str() {
            "up" => point(from.x, from.y + ARROW_STEP),
            "down" => point(from.x, from.y - ARROW_STEP),
            "left" => point(from.x + ARROW_STEP, from.y),
            "right" => point(from.x - ARROW_STEP, from.y),
            "pageup" => point(from.x, from.y + page),
            "space" if is_back => point(from.x, from.y + page),
            "pagedown" | "space" => point(from.x, from.y - page),
            "home" => point(from.x, px(0.0)),
            "end" => point(from.x, -handle.max_offset().y),
            _ => return,
        };
        self.move_to(next);
        window.prevent_default();
        cx.stop_propagation();
        window.refresh();
    }
}

control! {
    ScrollArea as "scroll-area" {
        options { overflow_edge_threshold: EdgeThresholds }
    }
}

impl RenderOnce for ScrollArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = ScrollScope {
            handle: use_hook(window, cx, || CopyValue::new(ScrollHandle::new())),
            is_over: use_signal(window, cx, || false),
        };
        let focus = use_focus_handle(window, cx);
        let in_order = focus.clone().tab_index(0).tab_stop(scope.scrolls());
        let handle = scope.handle.get();
        let offset = handle.offset();
        let room = handle.max_offset();
        let edges = self
            .overflow_edge_threshold
            .unwrap_or_default()
            .normalized();
        let above = f64::from(-offset.y);
        let below = f64::from(room.y + offset.y);
        let before = f64::from(-offset.x);
        let after = f64::from(room.x + offset.x);
        let viewport = div()
            .id("scroll-area-viewport")
            .look(viewport())
            .track_scroll(&handle)
            .track_focus(&in_order)
            .on_key_down(move |event, window, cx| {
                if focus.is_focused(window) {
                    scope.press_key(event, window, cx);
                }
            })
            .children(self.children);
        let element = self
            .attributes
            .draw(cn([scroll_area(), self.look]))
            .data("has-overflow-x", room.x > px(0.0))
            .data("has-overflow-y", room.y > px(0.0))
            .data("overflow-x-start", before > edges.x_start)
            .data("overflow-x-end", after > edges.x_end)
            .data("overflow-y-start", above > edges.y_start)
            .data("overflow-y-end", below > edges.y_end)
            .on_hover(move |is_over, _, _| scope.is_over.set(*is_over))
            .child(viewport)
            .child(ScrollBar::new().orientation(Orientation::Vertical))
            .child(ScrollBar::new().orientation(Orientation::Horizontal));
        provide(scope, element)
    }
}

control! {
    ScrollBar as "scroll-area-scrollbar" {
        props { orientation: Orientation = Orientation::Vertical }
    }
}

impl RenderOnce for ScrollBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = use_context::<ScrollScope>(window, cx);
        let (axis, id) = match self.orientation {
            Orientation::Vertical => (ScrollbarAxis::Vertical, "vertical-bar"),
            Orientation::Horizontal => (ScrollbarAxis::Horizontal, "horizontal-bar"),
        };
        let mut mode = ScrollbarMode::Scrolling;
        if scope.is_over.get() {
            mode = ScrollbarMode::Always;
        }
        let bar = Scrollbar::new(&scope.handle.get())
            .id(id)
            .axis(axis)
            .mode(mode)
            .styles(bar_styles);
        let layer = Look::new().absolute().inset_0();
        self.attributes
            .silent()
            .draw(cn([layer, self.look]))
            .child(bar)
    }
}
