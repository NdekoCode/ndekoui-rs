use dioxus::prelude::*;
use ndekoui_dioxus::icons::{LockIcon, XIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::switch::Switch;

use super::data::{
    NECESSARY, OPTIONAL_CATEGORIES, OptionalCategory, OptionalCategoryId, SITE_NAME,
};
use super::session::ConsentDraft;

const LAYER: &str = "absolute inset-0 z-30";

const BACKDROP: &str =
    "absolute inset-0 cursor-default bg-black/40 backdrop-blur-xs transition-opacity duration-200";

const PANEL: &str = "bg-card text-card-foreground hairline-ring ring-border absolute top-1/2 left-1/2 flex max-h-[calc(100%-2rem)] w-[calc(100%-2rem)] max-w-md -translate-x-1/2 -translate-y-1/2 flex-col gap-4 overflow-x-hidden overflow-y-auto rounded-2xl p-5 shadow-xl shadow-black/8 transition-[opacity,scale] duration-200 ease-(--ease-out-strong) @md:p-6";

const SWITCH_HOLDER: &str =
    "mt-0.5 inline-flex rounded-full transition-[scale] duration-150 ease-(--ease-out-strong)";

/// Dioxus writes `inert="false"` for `false`, which the browser reads as inert too, so an
/// element that is not inert has no attribute at all.
pub fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

fn layer_of(is_open: bool) -> &'static str {
    if is_open {
        return "";
    }
    "pointer-events-none"
}

fn backdrop_of(is_open: bool) -> &'static str {
    if is_open {
        return "opacity-100";
    }
    "opacity-0"
}

fn panel_of(is_open: bool) -> &'static str {
    if is_open {
        return "scale-100 opacity-100";
    }
    "scale-95 opacity-0 duration-150"
}

/// The control the demonstration presses to switch the category `id`.
const fn switch_press_of(id: OptionalCategoryId) -> &'static str {
    match id {
        OptionalCategoryId::Preferences => "switch-preferences",
        OptionalCategoryId::Analytics => "switch-analytics",
        OptionalCategoryId::Marketing => "switch-marketing",
    }
}

/// A kind of cookie with what it does, and the switch that allows it.
#[component]
fn CategoryRow(
    name: &'static str,
    line: &'static str,
    is_on: bool,
    is_locked: bool,
    is_pressed: bool,
    /// A locked category takes no change.
    on_switch: Option<EventHandler<bool>>,
) -> Element {
    let name_id = use_id();
    let line_id = use_id();
    let holder_class = cn(&[SWITCH_HOLDER, pressed_quiet_of(is_pressed)]);
    rsx! {
        li { class: "flex items-start gap-4 py-3",
            div { class: "flex min-w-0 flex-1 flex-col gap-1",
                p {
                    id: name_id.clone(),
                    class: "flex flex-wrap items-center gap-2 text-[13px] font-medium",
                    "{name}"
                    if is_locked {
                        Badge { variant: BadgeVariant::Secondary,
                            LockIcon {}
                            "Always on"
                        }
                    }
                }
                p {
                    id: line_id.clone(),
                    class: "text-muted-foreground text-xs text-pretty",
                    "{line}"
                }
            }
            span { class: holder_class,
                Switch {
                    checked: is_on,
                    disabled: is_locked,
                    on_checked_change: on_switch,
                    aria_labelledby: name_id.clone(),
                    aria_describedby: line_id.clone(),
                }
            }
        }
    }
}

fn optional_row_of(
    category: &'static OptionalCategory,
    draft: ConsentDraft,
    pressed: Option<&'static str>,
    on_switch: EventHandler<(OptionalCategoryId, bool)>,
) -> Element {
    let id = category.id;
    let control = switch_press_of(id);
    let is_on = draft.is_on(id);
    let is_pressed = pressed == Some(control);
    rsx! {
        CategoryRow {
            key: "{category.name}",
            name: category.name,
            line: category.line,
            is_on,
            is_locked: false,
            is_pressed,
            on_switch: move |is_on: bool| on_switch.call((id, is_on)),
        }
    }
}

/// Drawn inside the block, so it never covers anything but the page it belongs to. While it is
/// open the page under it is inert, so the keyboard stays in the dialog until it closes.
#[component]
pub fn PreferencesDialog(
    is_open: bool,
    draft: ConsentDraft,
    pressed: Option<&'static str>,
    on_switch: EventHandler<(OptionalCategoryId, bool)>,
    on_accept_all: EventHandler<()>,
    on_reject_all: EventHandler<()>,
    on_save: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let title_id = use_id();
    let line_id = use_id();
    let layer_class = cn(&[LAYER, layer_of(is_open)]);
    let backdrop_class = cn(&[BACKDROP, backdrop_of(is_open)]);
    let panel_class = cn(&[PANEL, panel_of(is_open)]);
    let is_reject_pressed = pressed == Some("reject-in-dialog");
    let is_save_pressed = pressed == Some("save");
    let reject_class = pressed_quiet_of(is_reject_pressed);
    let save_class = pressed_solid_of(is_save_pressed);
    let close_on_escape = move |event: KeyboardEvent| {
        if event.key() != Key::Escape {
            return;
        }
        event.prevent_default();
        on_close.call(());
    };
    rsx! {
        div {
            inert: inert_of(!is_open),
            onkeydown: close_on_escape,
            class: layer_class,
            button {
                r#type: "button",
                tabindex: "-1",
                aria_label: "Close cookie preferences",
                onclick: move |_| on_close.call(()),
                class: backdrop_class,
            }
            div {
                role: "dialog",
                "aria-modal": "true",
                aria_labelledby: title_id.clone(),
                aria_describedby: line_id.clone(),
                class: panel_class,
                div { class: "flex flex-col gap-1.5 pe-8",
                    h2 {
                        id: title_id,
                        "data-dialog-title": "true",
                        tabindex: "-1",
                        class: "text-lg leading-tight font-semibold outline-none",
                        "Cookie preferences"
                    }
                    p {
                        id: line_id,
                        class: "text-muted-foreground text-[13px] text-pretty",
                        "Choose what {SITE_NAME} may keep on this device. You can change it any time from Cookie settings at the foot of the page."
                    }
                }
                ul { class: "hairline-divide-y divide-border flex flex-col",
                    CategoryRow {
                        name: NECESSARY.name,
                        line: NECESSARY.line,
                        is_on: true,
                        is_locked: true,
                        is_pressed: false,
                    }
                    for category in OPTIONAL_CATEGORIES.iter() {
                        {optional_row_of(category, draft, pressed, on_switch)}
                    }
                }
                div { class: "flex flex-wrap items-center justify-end gap-2",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        onclick: move |_| on_reject_all.call(()),
                        class: reject_class,
                        "Reject all"
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        onclick: move |_| on_accept_all.call(()),
                        "Accept all"
                    }
                    Button {
                        r#type: "button",
                        onclick: move |_| on_save.call(()),
                        class: save_class,
                        "Save choices"
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Close",
                    onclick: move |_| on_close.call(()),
                    class: "text-muted-foreground absolute top-3 right-3",
                    XIcon {}
                }
            }
        }
    }
}
