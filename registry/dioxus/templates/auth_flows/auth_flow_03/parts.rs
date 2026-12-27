#![allow(dead_code, reason = "a page uses only some of the parts")]

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{Icon, IconProps};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;

const FOCUS_PROBLEM: &str = "requestAnimationFrame(() => document.querySelector('[data-auth-page] [aria-invalid=\"true\"]')?.focus())";

const FOCUS_TITLE: &str = "requestAnimationFrame(() => document.querySelector('[data-auth-page] :is(h1, h2)')?.focus({ preventScroll: true }))";

const NOTE: &str =
    "bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs text-pretty";

const TITLE_BLOCK: &str = "flex flex-col gap-1.5";

const MARK: &str =
    "keycap-3d text-foreground flex size-8 shrink-0 items-center justify-center rounded-lg";

pub fn glyph(icon: Icon, class: &'static str) -> Element {
    icon(IconProps {
        class: Some(class.to_string()),
        ..Default::default()
    })
}

pub fn focus_problem() {
    document::eval(FOCUS_PROBLEM);
}

pub fn focus_title() {
    document::eval(FOCUS_TITLE);
}

pub fn focus_node(node: Rc<MountedData>) {
    spawn(async move {
        let _ = node.set_focus(true).await;
    });
}

pub fn use_delay(is_waiting: Signal<bool>, delay_ms: u64, on_end: impl FnMut() + Copy + 'static) {
    use_cleanup_effect(move || {
        if !is_waiting() {
            return;
        }
        let timer = start_timeout(on_end, delay_ms);
        on_cleanup(move || timer.clear());
    });
}

#[component]
pub fn BrandLine(name: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "flex items-center gap-2.5",
            span { "aria-hidden": "true", class: MARK, {children} }
            span { class: "text-sm font-semibold", "{name}" }
        }
    }
}

#[component]
pub fn StepTitle(
    #[props(into)] title: String,
    #[props(default)] takes_focus: bool,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let extra = class.unwrap_or_default();
    let classes = cn(&[TITLE_BLOCK, &extra]);
    let mount_title = move |event: MountedEvent| {
        if takes_focus {
            focus_node(event.data());
        }
    };
    rsx! {
        div { class: classes,
            h1 {
                tabindex: "-1",
                onmounted: mount_title,
                class: "text-xl font-semibold text-balance outline-none",
                "{title}"
            }
            div { class: "text-muted-foreground text-[13px] text-pretty", {children} }
        }
    }
}

#[component]
pub fn PreviewNote(#[props(into)] text: String, #[props(into)] secret: Option<String>) -> Element {
    rsx! {
        p { class: NOTE,
            "{text}"
            if let Some(secret) = secret {
                " "
                span { class: "text-foreground font-medium [overflow-wrap:anywhere] tabular-nums", "{secret}" }
            }
        }
    }
}

#[component]
pub fn TextField(
    label: &'static str,
    mut value: Signal<String>,
    mut error: Signal<Option<String>>,
    #[props(default = "text")] kind: &'static str,
    #[props(default = "off")] autocomplete: &'static str,
    #[props(default)] placeholder: &'static str,
    hint: Option<&'static str>,
    #[props(default)] read_only: bool,
    #[props(default)] takes_focus: bool,
) -> Element {
    let has_error = error.read().is_some();
    let change = move |next: String| {
        value.set(next);
        error.set(None);
    };
    let mount_input = move |event: MountedEvent| {
        if takes_focus {
            focus_node(event.data());
        }
    };
    rsx! {
        Field { invalid: has_error, class: "gap-0",
            FieldLabel { class: "mb-1.5", "{label}" }
            Input {
                r#type: kind,
                autocomplete,
                placeholder,
                readonly: read_only,
                value: value(),
                on_value_change: change,
                onmounted: mount_input,
            }
            ErrorPresence { error: error() }
            if let Some(hint) = hint {
                FieldDescription { class: "pt-1.5", "{hint}" }
            }
        }
    }
}
