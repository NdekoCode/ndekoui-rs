#![allow(dead_code, reason = "a project uses only some of the parts")]

//! A sheet from the bottom or the start, or a centred dialog, drawn inside
//! its container instead of over the page, as ndekoui's `inline-sheet` draws
//! it: a backdrop and Escape close it, and a bottom sheet can be pulled down
//! by its grip.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// How far the sheet has to be dragged down before letting go closes it.
const CLOSE_AFTER_PX: f64 = 80.0;

/// A grip moved less than this was pressed, not dragged.
const DRAG_SLACK_PX: f64 = 4.0;

/// Keeps the pointer on the grip marked `__ID__` while it drags, as
/// `setPointerCapture` does in React.
const CAPTURE_POINTER: &str = r#"
const grip = document.getElementById("__ID__");
if (grip) {
  try {
    grip.setPointerCapture(__POINTER__);
  } catch (error) {}
}
"#;

const LAYER: &str = "absolute inset-0 z-20";
const LAYER_SHUT: &str = "pointer-events-none";
const BACKDROP: &str =
    "absolute inset-0 cursor-default bg-black/40 transition-opacity duration-200";
const BACKDROP_BLUR_CENTER: &str = "backdrop-blur-xs";
const BACKDROP_OPEN: &str = "opacity-100";
const BACKDROP_SHUT: &str = "opacity-0";
const PANEL: &str =
    "bg-card hairline-ring ring-border absolute rounded-2xl shadow-xl shadow-black/8";
const PLACE_BOTTOM: &str =
    "inset-x-2 bottom-2 flex flex-col transition-[translate] duration-300 ease-(--ease-drawer)";
const PLACE_START: &str = "inset-y-2 start-2 flex w-[19rem] max-w-[calc(100%-3.5rem)] flex-col transition-[translate] duration-300 ease-(--ease-drawer)";
const PLACE_CENTER: &str = "top-1/2 left-1/2 max-h-[calc(100%-2rem)] w-[calc(100%-2rem)] max-w-md -translate-x-1/2 -translate-y-1/2 overflow-x-hidden overflow-y-auto transition-[opacity,scale] duration-200 ease-(--ease-out-strong)";
const OPEN_BOTTOM: &str = "translate-y-0";
const OPEN_START: &str = "translate-x-0";
const OPEN_CENTER: &str = "scale-100 opacity-100";
const SHUT_BOTTOM: &str = "translate-y-[calc(100%+1rem)]";
const SHUT_START: &str = "-translate-x-[calc(100%+1rem)]";
const SHUT_CENTER: &str = "scale-95 opacity-0 duration-150";
const GRIP: &str = "group/grip flex h-7 w-full shrink-0 cursor-grab touch-none items-center justify-center outline-none active:cursor-grabbing";
const GRIP_BAR: &str = "bg-foreground/20 group-focus-visible/grip:bg-primary h-1 w-9 rounded-full transition-colors duration-150";
const CLOSE_ROW: &str = "flex shrink-0 justify-end";
const CLOSE_BUTTON: &str = "text-muted-foreground";

/// Where the sheet stands in its container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InlineSheetSide {
    /// Along the bottom edge, the default.
    #[default]
    Bottom,
    /// Along the start edge.
    Start,
    /// In the middle, as a dialog.
    Center,
}

impl InlineSheetSide {
    /// The backdrop's blur, only behind a centred dialog.
    fn backdrop_blur(self) -> &'static str {
        match self {
            InlineSheetSide::Center => BACKDROP_BLUR_CENTER,
            _ => "",
        }
    }

    /// The panel's place and transition.
    fn place(self) -> &'static str {
        match self {
            InlineSheetSide::Bottom => PLACE_BOTTOM,
            InlineSheetSide::Start => PLACE_START,
            InlineSheetSide::Center => PLACE_CENTER,
        }
    }

    /// The panel's look while open or shut.
    fn state(self, is_open: bool) -> &'static str {
        if is_open {
            return self.open_look();
        }
        self.shut_look()
    }

    /// The panel's look while open.
    fn open_look(self) -> &'static str {
        match self {
            InlineSheetSide::Bottom => OPEN_BOTTOM,
            InlineSheetSide::Start => OPEN_START,
            InlineSheetSide::Center => OPEN_CENTER,
        }
    }

    /// The panel's look while shut.
    fn shut_look(self) -> &'static str {
        match self {
            InlineSheetSide::Bottom => SHUT_BOTTOM,
            InlineSheetSide::Start => SHUT_START,
            InlineSheetSide::Center => SHUT_CENTER,
        }
    }
}

/// The control drawn above the content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InlineSheetCloser {
    /// A close button, the default.
    #[default]
    Button,
    /// A grip that follows the finger and closes the sheet when pulled far
    /// enough, on a bottom sheet only.
    Grip,
    /// None, when the content brings its own.
    None,
}

/// The layer's own classes while open or shut.
fn layer_of(is_open: bool) -> &'static str {
    if is_open {
        return "";
    }
    LAYER_SHUT
}

/// The backdrop's opacity while open or shut.
fn backdrop_of(is_open: bool) -> &'static str {
    if is_open {
        return BACKDROP_OPEN;
    }
    BACKDROP_SHUT
}

/// The value of `aria-modal`.
fn aria_modal_of(is_modal: bool) -> &'static str {
    if is_modal {
        return "true";
    }
    "false"
}

/// The panel's inline style while its grip pulls it down.
fn pull_style(distance: Option<f64>) -> Option<String> {
    let distance = distance?;
    Some(format!("transition: none; translate: 0 {distance}px;"))
}

/// A sheet or a dialog drawn inside its container, so a demonstration never
/// opens a layer over the page; it needs a positioned ancestor. Escape
/// pressed inside it, its backdrop and its close control call `on_close`.
/// A demonstration may open it too, so the caller makes the page behind
/// inert while it is open and moves the focus in, and back to the opener,
/// from a person's own action.
///
/// Keys reach the layer only from the elements inside it in the page, so a
/// list drawn elsewhere keeps its Escape, as React's check does.
#[component]
pub fn InlineSheet(
    /// Where the sheet stands.
    side: InlineSheetSide,
    /// Whether the sheet is open.
    is_open: bool,
    /// Runs when Escape, the backdrop or the close control asks to close.
    on_close: EventHandler<()>,
    /// Names the dialog.
    #[props(into)]
    label: Option<String>,
    /// The id of a heading inside that names the dialog, in place of `label`.
    #[props(into)]
    labelled_by: Option<String>,
    /// The id of a line inside that describes the dialog.
    #[props(into)]
    described_by: Option<String>,
    /// Names the backdrop and the close control the sheet draws.
    #[props(into)]
    close_label: String,
    /// The control drawn above the content.
    #[props(default)]
    closer: InlineSheetCloser,
    /// Set as `data-sheet-close` on that control, so the opener can move
    /// the focus to it.
    #[props(into)]
    name: Option<String>,
    /// False when the caller leaves the rest of its container reachable
    /// while the sheet is open: the dialog then does not tell assistive
    /// technology that everything else is out of reach.
    #[props(default = true)]
    is_modal: bool,
    /// Classes of the layer: the container variant from which the sheet is
    /// gone, a z-index.
    #[props(into)]
    class: Option<String>,
    /// Classes of the panel: its surface, padding, height and gap.
    #[props(into)]
    panel_class: Option<String>,
    children: Element,
) -> Element {
    let grip_id = use_id();
    // The grip carries its id once it is on the page, so the server render
    // matches React's, which has none.
    let mut is_grip_mounted = use_signal(|| false);
    let is_grip_on_page = is_grip_mounted();
    let grip_mark = is_grip_on_page.then(|| grip_id.clone());
    let mut start_y = use_signal(|| None::<f64>);
    let mut pulled = use_signal(|| 0.0_f64);
    let mut pull_distance = use_signal(|| None::<f64>);
    let is_bottom = side == InlineSheetSide::Bottom;
    let has_grip_closer = closer == InlineSheetCloser::Grip;
    let shows_grip = has_grip_closer && is_bottom;
    let shows_button = closer == InlineSheetCloser::Button;

    let capture_id = grip_id;
    let start_pull = move |event: PointerEvent| {
        let pointer = event.pointer_id();
        let pointer_text = pointer.to_string();
        let script = CAPTURE_POINTER.replace("__ID__", &capture_id);
        let script = script.replace("__POINTER__", &pointer_text);
        document::eval(&script);
        let origin = event.client_coordinates().y;
        start_y.set(Some(origin));
        pulled.set(0.0);
    };
    let pull = move |event: PointerEvent| {
        let Some(origin) = *start_y.peek() else {
            return;
        };
        let travelled = event.client_coordinates().y - origin;
        let distance = travelled.max(0.0);
        pulled.set(distance);
        pull_distance.set(Some(distance));
    };
    let mut end_pull = move || {
        let was_pulling = start_y.peek().is_some();
        start_y.set(None);
        if !was_pulling {
            return;
        }
        pull_distance.set(None);
        let is_far_enough = *pulled.peek() > CLOSE_AFTER_PX;
        if is_far_enough {
            pulled.set(0.0);
            on_close.call(());
        }
    };
    let close_from_grip = move |_: MouseEvent| {
        let was_dragged = *pulled.peek() > DRAG_SLACK_PX;
        pulled.set(0.0);
        if !was_dragged {
            on_close.call(());
        }
    };
    let close_on_escape = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        if is_escape {
            on_close.call(());
        }
    };

    let caller_classes = class.unwrap_or_default();
    let layer_class = cn(&[LAYER, &caller_classes, layer_of(is_open)]);
    let backdrop_class = cn(&[BACKDROP, side.backdrop_blur(), backdrop_of(is_open)]);
    let caller_panel_classes = panel_class.unwrap_or_default();
    let panel_classes = cn(&[
        PANEL,
        side.place(),
        &caller_panel_classes,
        side.state(is_open),
    ]);
    let is_shut = !is_open;
    // The server drops an empty `inert`, so it is written as `true`.
    let inert = is_shut.then_some(true);
    let distance = *pull_distance.read();
    let panel_style = pull_style(distance);
    let aria_modal = aria_modal_of(is_modal);

    rsx! {
        div { "inert": inert, onkeydown: close_on_escape, class: layer_class,
            button {
                r#type: "button",
                tabindex: "-1",
                aria_label: close_label.clone(),
                onclick: move |_| on_close.call(()),
                class: backdrop_class,
            }
            div {
                role: "dialog",
                aria_modal,
                aria_label: label,
                aria_labelledby: labelled_by,
                aria_describedby: described_by,
                class: panel_classes,
                style: panel_style,
                if shows_grip {
                    button {
                        id: grip_mark,
                        r#type: "button",
                        "data-sheet-close": name.clone(),
                        aria_label: close_label.clone(),
                        onmounted: move |_| is_grip_mounted.set(true),
                        onclick: close_from_grip,
                        onpointerdown: start_pull,
                        onpointermove: pull,
                        onpointerup: move |_| end_pull(),
                        onpointercancel: move |_| end_pull(),
                        class: GRIP,
                        span { class: GRIP_BAR }
                    }
                }
                if shows_button {
                    div { class: CLOSE_ROW,
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            onclick: move |_| on_close.call(()),
                            class: CLOSE_BUTTON,
                            "data-sheet-close": name.clone(),
                            aria_label: close_label.clone(),
                            XIcon {}
                        }
                    }
                }
                {children}
            }
        }
    }
}
