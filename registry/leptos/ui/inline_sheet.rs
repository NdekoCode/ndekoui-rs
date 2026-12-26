#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Node};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::XIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const CLOSE_AFTER_PX: f64 = 80.0;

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

fn pull_style(distance: Option<f64>) -> Option<String> {
    let distance = distance?;
    Some(format!("transition: none; translate: 0 {distance}px;"))
}

#[component]
pub fn InlineSheet(
    side: InlineSheetSide,
    #[prop(into)] is_open: Signal<bool>,
    on_close: Callback<()>,
    #[prop(into, optional)] label: MaybeProp<String>,
    #[prop(into, optional)] labelled_by: MaybeProp<String>,
    #[prop(into, optional)] described_by: MaybeProp<String>,
    #[prop(into)] close_label: String,
    #[prop(optional)] closer: InlineSheetCloser,
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(optional, default = true)] is_modal: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] panel_class: MaybeProp<String>,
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
