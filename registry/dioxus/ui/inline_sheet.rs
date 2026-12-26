#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const CLOSE_AFTER_PX: f64 = 80.0;

const DRAG_SLACK_PX: f64 = 4.0;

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InlineSheetSide {
    #[default]
    Bottom,
    Start,
    Center,
}

impl InlineSheetSide {
    fn backdrop_blur(self) -> &'static str {
        match self {
            InlineSheetSide::Center => BACKDROP_BLUR_CENTER,
            _ => "",
        }
    }

    fn place(self) -> &'static str {
        match self {
            InlineSheetSide::Bottom => PLACE_BOTTOM,
            InlineSheetSide::Start => PLACE_START,
            InlineSheetSide::Center => PLACE_CENTER,
        }
    }

    fn state(self, is_open: bool) -> &'static str {
        if is_open {
            return self.open_look();
        }
        self.shut_look()
    }

    fn open_look(self) -> &'static str {
        match self {
            InlineSheetSide::Bottom => OPEN_BOTTOM,
            InlineSheetSide::Start => OPEN_START,
            InlineSheetSide::Center => OPEN_CENTER,
        }
    }

    fn shut_look(self) -> &'static str {
        match self {
            InlineSheetSide::Bottom => SHUT_BOTTOM,
            InlineSheetSide::Start => SHUT_START,
            InlineSheetSide::Center => SHUT_CENTER,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InlineSheetCloser {
    #[default]
    Button,
    Grip,
    None,
}

fn layer_of(is_open: bool) -> &'static str {
    if is_open {
        return "";
    }
    LAYER_SHUT
}

fn backdrop_of(is_open: bool) -> &'static str {
    if is_open {
        return BACKDROP_OPEN;
    }
    BACKDROP_SHUT
}

fn aria_modal_of(is_modal: bool) -> &'static str {
    if is_modal {
        return "true";
    }
    "false"
}

fn pull_style(distance: Option<f64>) -> Option<String> {
    let distance = distance?;
    Some(format!("transition: none; translate: 0 {distance}px;"))
}

#[component]
pub fn InlineSheet(
    side: InlineSheetSide,
    is_open: bool,
    on_close: EventHandler<()>,
    #[props(into)] label: Option<String>,
    #[props(into)] labelled_by: Option<String>,
    #[props(into)] described_by: Option<String>,
    #[props(into)] close_label: String,
    #[props(default)] closer: InlineSheetCloser,
    #[props(into)] name: Option<String>,
    #[props(default = true)] is_modal: bool,
    #[props(into)] class: Option<String>,
    #[props(into)] panel_class: Option<String>,
    children: Element,
) -> Element {
    let grip_id = use_id();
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
