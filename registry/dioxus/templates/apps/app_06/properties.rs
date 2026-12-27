use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CopyPlusIcon, MoveIcon, TrashIcon, UnlockIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;

use super::dom::hold_typing;
use super::fields::{NumberInput, PaintField, RangeField};
use super::model::{Edge, Field, Kind, Shape};
use super::store::{Store, act};

const FIELDS: [Field; 4] = [Field::X, Field::Y, Field::Width, Field::Height];

const EDGES: [(Edge, &str); 6] = [
    (Edge::Left, "Left of the page"),
    (Edge::Middle, "Middle, side to side"),
    (Edge::Right, "Right of the page"),
    (Edge::Top, "Top of the page"),
    (Edge::Centre, "Middle, top to bottom"),
    (Edge::Bottom, "Bottom of the page"),
];

#[component]
fn ArrangeMenu(store: Store, can_restack: bool) -> Element {
    let trigger = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: cn(&[&trigger, "flex-1"]),
                MoveIcon {}
                "Arrange"
            }
            DropdownMenuContent { class: "w-56",
                for (edge, name) in EDGES {
                    DropdownMenuItem { key: "{name}", onclick: move |_| act(store, |studio| studio.align(edge)), "{name}" }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem { disabled: !can_restack, onclick: move |_| act(store, |studio| studio.restack(true)), "Bring forward" }
                DropdownMenuItem { disabled: !can_restack, onclick: move |_| act(store, |studio| studio.restack(false)), "Send backward" }
            }
        }
    }
}

#[component]
fn Actions(store: Store, can_restack: bool) -> Element {
    rsx! {
        div { class: "flex items-center gap-1.5",
            ArrangeMenu { store, can_restack }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Duplicate",
                onclick: move |_| act(store, |studio| studio.duplicate()),
                CopyPlusIcon {}
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Delete",
                onclick: move |_| act(store, |studio| studio.delete()),
                TrashIcon {}
            }
        }
    }
}

#[component]
fn OneShape(store: Store, shape: Shape) -> Element {
    let id = shape.id;
    let roundest = shape.width.min(shape.height) / 2.0;
    rsx! {
        Input {
            aria_label: "Layer name",
            class: "h-8 shrink-0 font-medium",
            value: shape.name.clone(),
            on_value_change: move |name: String| act(store, |studio| studio.set_name(&name)),
            onkeydown: move |event: KeyboardEvent| hold_typing(&event),
        }
        if shape.is_locked {
            p { class: "text-muted-foreground text-[13px] text-balance", "This layer is locked, so it stays where it is." }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| act(store, |studio| studio.toggle_locked(id)),
                UnlockIcon {}
                "Unlock layer"
            }
        } else {
            Actions { store, can_restack: true }
            div { class: "flex flex-col gap-1.5",
                for field in FIELDS {
                    NumberInput { key: "{field.name()}", store, field, value: shape.field(field) }
                }
            }
            if shape.kind == Kind::Text {
                label { class: "flex flex-col gap-1.5",
                    span { class: "text-muted-foreground text-xs", "Words" }
                    Input {
                        class: "h-8",
                        value: shape.text.clone(),
                        on_value_change: move |text: String| act(store, |studio| studio.set_text(&text)),
                        onkeydown: move |event: KeyboardEvent| hold_typing(&event),
                    }
                }
            }
            PaintField { store, chosen: Some(shape.paint) }
            RangeField {
                label: "Opacity",
                value: shape.opacity,
                max: 100.0,
                unit: "%",
                on_change: move |opacity| act(store, |studio| studio.set_opacity(opacity)),
            }
            if shape.kind == Kind::Rectangle {
                RangeField {
                    label: "Corner radius",
                    value: shape.radius.min(roundest),
                    max: roundest,
                    unit: " px",
                    on_change: move |radius| act(store, |studio| studio.set_radius(radius)),
                }
            }
        }
    }
}

#[component]
pub fn Properties(store: Store) -> Element {
    let studio = store.read();
    let only = studio.only_selected().cloned();
    let count = studio.selected.len();
    let title = count_of(count, "layer selected", Some("layers selected"));
    rsx! {
        div {
            class: "flex min-h-0 w-full flex-1 flex-col gap-4 overflow-y-auto p-1",
            if let Some(shape) = only {
                OneShape { store, shape }
            } else if count > 1 {
                h2 { class: "text-[13px] font-medium", "{title}" }
                Actions { store, can_restack: false }
                PaintField { store, chosen: None }
            } else {
                h2 { class: "text-[13px] font-medium", "Nothing selected" }
                p { class: "text-muted-foreground text-[13px] text-balance", "Choose a layer to change its place, colour and opacity. Hold Shift to choose several." }
            }
        }
    }
}
