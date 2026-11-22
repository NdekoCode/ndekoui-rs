#![allow(dead_code, reason = "a project uses only some of the parts")]

//! A sheet from the bottom or the start, or a centred dialog, drawn inside
//! its container instead of over the page, as ndekoui's `inline-sheet` draws
//! it: a backdrop and Escape close it, and a bottom sheet can be pulled down
//! by its grip.

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Node};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::XIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// How far the sheet has to be dragged down before letting go closes it.
const CLOSE_AFTER_PX: f64 = 80.0;

/// A grip moved less than this was pressed, not dragged.
const DRAG_SLACK_PX: f64 = 4.0;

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

/// A list opened from a field inside is drawn outside the sheet, yet its
/// keys still reach the sheet: Escape there closes the list and nothing
/// else.
fn is_escape_inside(event: &ev::KeyboardEvent) -> bool {
    let is_escape = event.key() == "Escape";
    if !is_escape {
        return false;
    }
    let target = event.target();
    let target_node = target.and_then(|target| target.dyn_into::<Node>().ok());
    let current = event.current_target();
    let current_node = current.and_then(|current| current.dyn_into::<Node>().ok());
    let Some(current_node) = current_node else {
        return false;
    };
    current_node.contains(target_node.as_ref())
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
#[component]
pub fn InlineSheet(
    /// Where the sheet stands.
    side: InlineSheetSide,
    /// Whether the sheet is open.
    #[prop(into)]
    is_open: Signal<bool>,
    /// Runs when Escape, the backdrop or the close control asks to close.
    on_close: Callback<()>,
    /// Names the dialog.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// The id of a heading inside that names the dialog, in place of `label`.
    #[prop(into, optional)]
    labelled_by: MaybeProp<String>,
    /// The id of a line inside that describes the dialog.
    #[prop(into, optional)]
    described_by: MaybeProp<String>,
    /// Names the backdrop and the close control the sheet draws.
    #[prop(into)]
    close_label: String,
    /// The control drawn above the content.
    #[prop(optional)]
    closer: InlineSheetCloser,
    /// Set as `data-sheet-close` on that control, so the opener can move
    /// the focus to it.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// False when the caller leaves the rest of its container reachable
    /// while the sheet is open: the dialog then does not tell assistive
    /// technology that everything else is out of reach.
    #[prop(optional, default = true)]
    is_modal: bool,
    /// Classes of the layer: the container variant from which the sheet is
    /// gone, a z-index.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Classes of the panel: its surface, padding, height and gap.
    #[prop(into, optional)]
    panel_class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let start_y = StoredValue::new(None::<f64>);
    let pulled = StoredValue::new(0.0_f64);
    let pull_distance = RwSignal::new(None::<f64>);
    let is_bottom = side == InlineSheetSide::Bottom;
    let has_grip_closer = closer == InlineSheetCloser::Grip;
    let shows_grip = has_grip_closer && is_bottom;
    let shows_button = closer == InlineSheetCloser::Button;

    let start_pull = move |event: ev::PointerEvent| {
        let current = event.current_target();
        let grip = current.and_then(|current| current.dyn_into::<Element>().ok());
        if let Some(grip) = grip {
            let pointer = event.pointer_id();
            let _ = grip.set_pointer_capture(pointer);
        }
        let origin = f64::from(event.client_y());
        start_y.set_value(Some(origin));
        pulled.set_value(0.0);
    };
    let pull = move |event: ev::PointerEvent| {
        let Some(origin) = start_y.get_value() else {
            return;
        };
        let travelled = f64::from(event.client_y()) - origin;
        let distance = travelled.max(0.0);
        pulled.set_value(distance);
        pull_distance.set(Some(distance));
    };
    let end_pull = move |_: ev::PointerEvent| {
        let was_pulling = start_y.get_value().is_some();
        start_y.set_value(None);
        if !was_pulling {
            return;
        }
        pull_distance.set(None);
        let is_far_enough = pulled.get_value() > CLOSE_AFTER_PX;
        if is_far_enough {
            pulled.set_value(0.0);
            on_close.run(());
        }
    };
    let close_from_grip = move |_: ev::MouseEvent| {
        let was_dragged = pulled.get_value() > DRAG_SLACK_PX;
        pulled.set_value(0.0);
        if !was_dragged {
            on_close.run(());
        }
    };
    let close_on_escape = move |event: ev::KeyboardEvent| {
        let is_inside = is_escape_inside(&event);
        if is_inside {
            on_close.run(());
        }
    };
    let close = move |_: ev::MouseEvent| on_close.run(());

    let layer_class = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        let open = is_open.get();
        cn(&[LAYER, &caller_classes, layer_of(open)])
    };
    let backdrop_class = move || {
        let open = is_open.get();
        cn(&[BACKDROP, side.backdrop_blur(), backdrop_of(open)])
    };
    let panel_classes = move || {
        let caller_class = panel_class.get();
        let caller_classes = caller_class.unwrap_or_default();
        let open = is_open.get();
        cn(&[PANEL, side.place(), &caller_classes, side.state(open)])
    };
    let is_shut = move || !is_open.get();
    let panel_style = move || {
        let distance = pull_distance.get();
        pull_style(distance)
    };
    let grip_label = close_label.clone();
    let button_label = close_label.clone();
    let grip = shows_grip.then(move || {
        view! {
            <button
                type="button"
                data-sheet-close=move || name.get()
                aria-label=grip_label
                on:click=close_from_grip
                on:pointerdown=start_pull
                on:pointermove=pull
                on:pointerup=end_pull
                on:pointercancel=end_pull
                class=GRIP
            >
                <span class=GRIP_BAR></span>
            </button>
        }
    });
    let close_button = shows_button.then(move || {
        let on_click = Callback::new(close);
        view! {
            <div class=CLOSE_ROW>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    on_click=on_click
                    class=CLOSE_BUTTON
                    attr:data-sheet-close=move || name.get()
                    attr:aria-label=button_label
                >
                    <XIcon />
                </Button>
            </div>
        }
    });

    view! {
        <div inert=is_shut on:keydown=close_on_escape class=layer_class>
            <button
                type="button"
                tabindex="-1"
                aria-label=close_label
                on:click=close
                class=backdrop_class
            ></button>
            <div
                role="dialog"
                aria-modal=aria_modal_of(is_modal)
                aria-label=move || label.get()
                aria-labelledby=move || labelled_by.get()
                aria-describedby=move || described_by.get()
                class=panel_classes
                style=panel_style
            >
                {grip}
                {close_button}
                {children()}
            </div>
        </div>
    }
}
