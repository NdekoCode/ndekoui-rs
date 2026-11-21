//! Base UI 1.9.0's scroll area: a viewport that scrolls with its own
//! scrollbars hidden, and scrollbars drawn over it whose thumbs follow the
//! scroll, show while the pointer is over the area or it scrolls, and drag
//! or jump the viewport. Pages read left to right, as Base UI without a
//! direction provider.
//!
//! Dioxus desktop and mobile run Rust outside the webview, so a script on
//! the page (`scroll_area.js`) measures the parts, places the thumbs on
//! every scroll and follows the pointer, as `ndekoui_core::scroll_area`
//! lays them out, and sends the state these parts draw: hover, scrolling,
//! sizes, hidden scrollbars and overflowed edges. The root carries its
//! `data-ndekoui-scroll-area` mark once it has mounted, so the script finds
//! it and the server render has none.
//!
//! ```ignore
//! use ndekoui_dioxus::Orientation;
//! use ndekoui_dioxus::scroll_area::{
//!     ScrollAreaCorner, ScrollAreaRoot, ScrollAreaScrollbar, ScrollAreaThumb,
//!     ScrollAreaViewport,
//! };
//!
//! rsx! {
//!     ScrollAreaRoot {
//!         ScrollAreaViewport { {children} }
//!         ScrollAreaScrollbar { orientation: Orientation::Vertical, ScrollAreaThumb {} }
//!         ScrollAreaCorner {}
//!     }
//! }
//! ```

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::Orientation;
use ndekoui_core::scroll_area::{
    DISABLE_SCROLLBAR_CLASS, DISABLE_SCROLLBAR_PRECEDENCE, DISABLE_SCROLLBAR_STYLE, HiddenState,
    ID_PREFIX, MIN_THUMB_SIZE, OVERFLOW_VARS, OverflowEdges, SCROLL_END_MS, SCROLL_TIMEOUT_MS,
    Size, VIEWPORT_STYLE, corner_style, root_style, scrollbar_style, thumb_visibility,
};
use serde::{Deserialize, Serialize};

use crate::use_id;

pub use ndekoui_core::scroll_area::EdgeThresholds;

/// The script that measures the parts and follows the pointer.
const SCRIPT: &str = include_str!("scroll_area.js");
const ROOT_ID_SLOT: &str = "__ROOT_ID__";
const SCROLL_TIMEOUT_SLOT: &str = "__SCROLL_TIMEOUT__";
const SCROLL_END_SLOT: &str = "__SCROLL_END__";
const MIN_THUMB_SIZE_SLOT: &str = "__MIN_THUMB_SIZE__";
const OVERFLOW_VARS_SLOT: &str = "__OVERFLOW_VARS__";
const THRESHOLDS_SLOT: &str = "__THRESHOLDS__";
const VIEWPORT_SUFFIX: &str = "-viewport";
const SCROLLBAR_SUFFIX: &str = "-scrollbar";
const THUMB_HEIGHT: &str = "var(--scroll-area-thumb-height)";
const THUMB_WIDTH: &str = "var(--scroll-area-thumb-width)";

/// The state the script measures and these parts draw.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageState {
    hovering: bool,
    scrolling_x: bool,
    scrolling_y: bool,
    measured: bool,
    corner_width: f64,
    corner_height: f64,
    thumb_width: f64,
    thumb_height: f64,
    hidden_x: bool,
    hidden_y: bool,
    hidden_corner: bool,
    x_start: bool,
    x_end: bool,
    y_start: bool,
    y_end: bool,
}

impl Default for PageState {
    /// Nothing measured: every scrollbar hidden, as on the server.
    fn default() -> Self {
        Self {
            hovering: false,
            scrolling_x: false,
            scrolling_y: false,
            measured: false,
            corner_width: 0.0,
            corner_height: 0.0,
            thumb_width: 0.0,
            thumb_height: 0.0,
            hidden_x: true,
            hidden_y: true,
            hidden_corner: true,
            x_start: false,
            x_end: false,
            y_start: false,
            y_end: false,
        }
    }
}

impl PageState {
    fn hidden(&self) -> HiddenState {
        HiddenState {
            x: self.hidden_x,
            y: self.hidden_y,
            corner: self.hidden_corner,
        }
    }

    fn edges(&self) -> OverflowEdges {
        OverflowEdges {
            x_start: self.x_start,
            x_end: self.x_end,
            y_start: self.y_start,
            y_end: self.y_end,
        }
    }

    fn corner_size(&self) -> Size {
        Size {
            width: self.corner_width,
            height: self.corner_height,
        }
    }

    fn thumb_size(&self) -> Size {
        Size {
            width: self.thumb_width,
            height: self.thumb_height,
        }
    }

    fn is_scrolling(&self) -> bool {
        self.scrolling_x || self.scrolling_y
    }

    fn is_scrolling_along(&self, orientation: Orientation) -> bool {
        match orientation {
            Orientation::Horizontal => self.scrolling_x,
            Orientation::Vertical => self.scrolling_y,
        }
    }
}

/// What Rust tells the script.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum PageMessage {
    /// The parts drawn changed: measure again.
    Measure,
    /// New overflow thresholds, from the inline start to the bottom.
    Thresholds { values: [f64; 4] },
    /// The root is gone: stop.
    Close,
}

/// What the parts of one scroll area share: Base UI's root context.
#[derive(Clone, Copy)]
pub struct ScrollAreaContext {
    root_id: CopyValue<String>,
    state: Signal<PageState>,
    script: CopyValue<Option<Eval>>,
}

impl ScrollAreaContext {
    fn id_with(&self, suffix: &str) -> String {
        let root_id = self.root_id.cloned();
        format!("{root_id}{suffix}")
    }

    /// Starts the script, once the root carries its mark.
    fn open(self, thresholds: EdgeThresholds) {
        let is_open = self.script.peek().is_some();
        if is_open {
            return;
        }
        let root_id = self.root_id.cloned();
        let source = script_source(&root_id, thresholds);
        let script = document::eval(&source);
        let mut stored = self.script;
        stored.set(Some(script));
        spawn(listen(self.state, script));
    }

    fn send(self, message: &PageMessage) {
        let script = self.script.try_peek();
        let Ok(script) = script else {
            return;
        };
        let Some(script) = *script else {
            return;
        };
        let _ = script.send(message);
    }

    fn measure(self) {
        self.send(&PageMessage::Measure);
    }

    fn send_thresholds(self, thresholds: EdgeThresholds) {
        let values = [
            thresholds.x_start,
            thresholds.x_end,
            thresholds.y_start,
            thresholds.y_end,
        ];
        self.send(&PageMessage::Thresholds { values });
    }

    fn close(self) {
        self.send(&PageMessage::Close);
    }
}

/// The script, with the root's id and the rules' numbers in its slots.
fn script_source(root_id: &str, thresholds: EdgeThresholds) -> String {
    let overflow_vars = OVERFLOW_VARS.map(|name| format!("\"{name}\""));
    let overflow_vars = format!("[{}]", overflow_vars.join(","));
    let values = [
        thresholds.x_start,
        thresholds.x_end,
        thresholds.y_start,
        thresholds.y_end,
    ];
    let values = values.map(js_literal);
    let values = format!("[{}]", values.join(","));
    let scroll_timeout = SCROLL_TIMEOUT_MS.to_string();
    let scroll_end = SCROLL_END_MS.to_string();
    let min_thumb_size = js_literal(MIN_THUMB_SIZE);
    SCRIPT
        .replace(ROOT_ID_SLOT, root_id)
        .replace(SCROLL_TIMEOUT_SLOT, &scroll_timeout)
        .replace(SCROLL_END_SLOT, &scroll_end)
        .replace(MIN_THUMB_SIZE_SLOT, &min_thumb_size)
        .replace(OVERFLOW_VARS_SLOT, &overflow_vars)
        .replace(THRESHOLDS_SLOT, &values)
}

/// A number as a JavaScript literal.
fn js_literal(value: f64) -> String {
    let is_infinite = value.is_infinite();
    if is_infinite {
        return "Infinity".to_string();
    }
    format!("{value}")
}

/// Reads the script's state for as long as the root lives.
async fn listen(mut state: Signal<PageState>, mut script: Eval) {
    loop {
        let received = script.recv::<PageState>().await;
        match received {
            Ok(next) => {
                let current = state.try_peek().map(|current| *current);
                let is_same = current.is_ok_and(|current| current == next);
                if !is_same {
                    let _ = state.try_write().map(|mut written| *written = next);
                }
            }
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// A boolean data attribute: present and empty when on.
fn flag(is_on: bool) -> Option<&'static str> {
    is_on.then_some("")
}

/// The part's own style, then the caller's.
fn with_caller_style(own: String, caller: Option<String>) -> String {
    let Some(caller) = caller else {
        return own;
    };
    format!("{own};{caller}")
}

/// The caller's classes, then the one that hides the native scrollbars.
fn viewport_class(caller: Option<String>) -> String {
    let caller = caller.unwrap_or_default();
    if caller.is_empty() {
        return DISABLE_SCROLLBAR_CLASS.to_string();
    }
    format!("{caller} {DISABLE_SCROLLBAR_CLASS}")
}

/// What a scrollbar hands its thumb.
#[derive(Clone, Copy)]
struct ScrollbarContext {
    orientation: Orientation,
}

/// The scroll area's root: a `presentation` box that places the
/// scrollbars, after the stylesheet that hides the viewport's own
/// scrollbars, as Base UI renders it. The pointer over it shows the
/// scrollbars.
#[component]
pub fn ScrollAreaRoot(
    /// How far content must hide past each edge to count as overflowing
    /// it.
    overflow_edge_threshold: Option<EdgeThresholds>,
    /// The classes of the root.
    #[props(into)]
    class: Option<String>,
    /// The inline style of the root, after its own.
    #[props(into)]
    style: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let generated = use_id();
    let root_id = use_hook(|| CopyValue::new(format!("{ID_PREFIX}{generated}")));
    let state = use_signal(PageState::default);
    let script = use_hook(|| CopyValue::new(None));
    let context = use_context_provider(|| ScrollAreaContext {
        root_id,
        state,
        script,
    });
    let mut is_mounted = use_signal(|| false);
    let given = overflow_edge_threshold.unwrap_or_default();
    let thresholds = given.normalized();
    let mut latest = use_hook(|| CopyValue::new(thresholds));
    latest.set(thresholds);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if has_mounted {
            let thresholds = *latest.peek();
            context.open(thresholds);
        }
    });
    let follow = use_reactive((&thresholds,), move |(thresholds,)| {
        context.send_thresholds(thresholds);
    });
    use_effect(follow);
    use_drop(move || context.close());
    let current = *state.read();
    let mark = is_mounted().then(|| root_id.cloned());
    let own_style = root_style(current.corner_size());
    let root_style = with_caller_style(own_style, style);
    let hidden = current.hidden();
    let edges = current.edges();

    rsx! {
        style {
            "data-precedence": DISABLE_SCROLLBAR_PRECEDENCE,
            "data-href": DISABLE_SCROLLBAR_CLASS,
            {DISABLE_SCROLLBAR_STYLE}
        }
        div {
            role: "presentation",
            "data-ndekoui-scroll-area": mark,
            class,
            style: root_style,
            "data-scrolling": flag(current.is_scrolling()),
            "data-has-overflow-x": flag(!hidden.x),
            "data-has-overflow-y": flag(!hidden.y),
            "data-overflow-x-start": flag(edges.x_start),
            "data-overflow-x-end": flag(edges.x_end),
            "data-overflow-y-start": flag(edges.y_start),
            "data-overflow-y-end": flag(edges.y_end),
            onmounted: move |_| is_mounted.set(true),
            ..attributes,
            {children}
        }
    }
}

/// The scrolling container, with its native scrollbars hidden. It is in
/// the tab order while its content overflows, so a keyboard can scroll it.
#[component]
pub fn ScrollAreaViewport(
    /// The classes of the viewport.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_context::<ScrollAreaContext>();
    let hidden = use_memo(move || context.state.read().hidden());
    // A layout pass whenever the scrollbars show or hide.
    use_effect(move || {
        let _ = hidden();
        context.measure();
    });
    let current = *context.state.read();
    let data_id = context.id_with(VIEWPORT_SUFFIX);
    let classes = viewport_class(class);
    let hidden = current.hidden();
    let edges = current.edges();

    rsx! {
        div {
            "data-id": data_id,
            tabindex: hidden.viewport_tab_index(),
            class: classes,
            style: VIEWPORT_STYLE,
            "data-scrolling": flag(current.is_scrolling()),
            "data-has-overflow-x": flag(!hidden.x),
            "data-has-overflow-y": flag(!hidden.y),
            "data-overflow-x-start": flag(edges.x_start),
            "data-overflow-x-end": flag(edges.x_end),
            "data-overflow-y-start": flag(edges.y_start),
            "data-overflow-y-end": flag(edges.y_end),
            ..attributes,
            {children}
        }
    }
}

/// A scrollbar along one side of the viewport, drawn only while the
/// content overflows that way unless `keep_mounted`. It shows its thumb's
/// size through a custom property; the script scrolls the viewport under a
/// wheel over it and jumps it on a press.
#[component]
pub fn ScrollAreaScrollbar(
    /// The side it runs along: vertical by default.
    #[props(default = Orientation::Vertical)]
    orientation: Orientation,
    /// Whether it stays drawn while the content fits.
    #[props(default)]
    keep_mounted: bool,
    /// The classes of the scrollbar.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_context::<ScrollAreaContext>();
    use_context_provider(|| ScrollbarContext { orientation });
    let current = *context.state.read();
    let hidden = current.hidden();
    let is_hidden = hidden.hides(orientation);
    let should_render = keep_mounted || !is_hidden;
    if !should_render {
        return rsx! {};
    }
    let shows_track = current.measured || keep_mounted;
    let bar_style = scrollbar_style(orientation, current.thumb_size(), shows_track);
    let data_id = context.id_with(SCROLLBAR_SUFFIX);
    let edges = current.edges();

    rsx! {
        div {
            "data-id": data_id,
            "aria-hidden": "true",
            class,
            style: bar_style,
            "data-orientation": orientation.as_str(),
            "data-hovering": flag(current.hovering),
            "data-scrolling": flag(current.is_scrolling_along(orientation)),
            "data-has-overflow-x": flag(!hidden.x),
            "data-has-overflow-y": flag(!hidden.y),
            "data-overflow-x-start": flag(edges.x_start),
            "data-overflow-x-end": flag(edges.x_end),
            "data-overflow-y-start": flag(edges.y_start),
            "data-overflow-y-end": flag(edges.y_end),
            ..attributes,
            {children}
        }
    }
}

/// The thumb of the scrollbar around it, which the script moves with the
/// scroll and drags.
#[component]
pub fn ScrollAreaThumb(
    /// The classes of the thumb.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let context = use_context::<ScrollAreaContext>();
    let ScrollbarContext { orientation } = use_context::<ScrollbarContext>();
    let current = *context.state.read();
    let visibility = thumb_visibility(current.measured);
    let scrolling = flag(current.is_scrolling_along(orientation));

    match orientation {
        Orientation::Vertical => rsx! {
            div {
                class,
                "data-orientation": orientation.as_str(),
                "data-scrolling": scrolling,
                visibility,
                height: THUMB_HEIGHT,
                ..attributes,
            }
        },
        Orientation::Horizontal => rsx! {
            div {
                class,
                "data-orientation": orientation.as_str(),
                "data-scrolling": scrolling,
                visibility,
                width: THUMB_WIDTH,
                ..attributes,
            }
        },
    }
}

/// The corner between the two scrollbars, drawn only while both are.
#[component]
pub fn ScrollAreaCorner(
    /// The classes of the corner.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let context = use_context::<ScrollAreaContext>();
    let current = *context.state.read();
    if current.hidden_corner {
        return rsx! {};
    }
    let style = corner_style(current.corner_size());

    rsx! {
        div { "aria-hidden": "true", class, style, ..attributes }
    }
}
