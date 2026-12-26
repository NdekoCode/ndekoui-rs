#![allow(dead_code, reason = "each screen uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CircleCheckIcon, InfoIcon, TriangleAlertIcon};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::morph_button::MorphState;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

pub const SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

pub const LINK_ROW: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex w-full min-w-0 cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50";

const PICKED_ROW: &str = "bg-foreground/[0.05]";

pub const INSET: &str = "bg-foreground/[0.03] rounded-lg p-3";

const PANEL: &str = "w-full min-w-0 max-w-md";

const PANEL_BODY: &str = "flex flex-col gap-4 p-6";

const RESULT: &str = "flex flex-col items-center gap-3 py-4 text-center transition-[opacity,translate] duration-200 ease-(--ease-out-strong) outline-none starting:translate-y-1 starting:opacity-0";

const CALLOUT: &str =
    "flex gap-2.5 rounded-lg p-3 text-[13px] [&>svg]:mt-0.5 [&>svg]:size-4 [&>svg]:shrink-0";

const EMPTY: &str = "flex flex-col items-center gap-2 px-4 py-8 text-center transition-opacity duration-200 starting:opacity-0";

const EMPTY_TILE: &str = "keycap-3d text-muted-foreground flex size-10 items-center justify-center rounded-lg [&>svg]:size-5";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalloutTone {
    #[default]
    Info,
    Warning,
    Danger,
    Success,
}

impl CalloutTone {
    fn class(self) -> &'static str {
        match self {
            Self::Info => "bg-foreground/[0.04] text-muted-foreground",
            Self::Warning => "bg-warning/10 text-warning-foreground",
            Self::Danger => "bg-destructive/10 text-destructive-ink",
            Self::Success => "bg-success/10 text-success-foreground",
        }
    }
}

pub fn picked_row_of(is_picked: bool) -> String {
    if is_picked {
        return cn(&[LINK_ROW, PICKED_ROW]);
    }
    LINK_ROW.to_string()
}

pub fn morph_state_of(is_busy: bool) -> MorphState {
    if is_busy {
        return MorphState::Busy;
    }
    MorphState::Idle
}

pub fn orb_tone_of(is_good: bool) -> StatusOrbTone {
    if is_good {
        return StatusOrbTone::Success;
    }
    StatusOrbTone::Error
}

pub fn use_work(
    mut is_working: Signal<bool>,
    delay_ms: u64,
    on_done: impl FnOnce() + Clone + 'static,
) {
    use_cleanup_effect(move || {
        if !is_working() {
            return;
        }
        let done = on_done.clone();
        let finish = move || {
            is_working.set(false);
            done();
        };
        let timer = start_timeout(finish, delay_ms);
        on_cleanup(move || timer.clear());
    });
}

#[component]
pub fn Panel(
    #[props(into)] title: String,
    #[props(into)] hint: Option<String>,
    action: Option<Element>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[SURFACE, PANEL, &caller_classes]);
    rsx! {
        section { aria_label: "{title}", class: classes,
            AnimatedSize { content_class: PANEL_BODY,
                div { class: "flex items-start justify-between gap-3",
                    div { class: "flex min-w-0 flex-col gap-0.5",
                        h3 { class: "text-sm font-medium text-balance", "{title}" }
                        if let Some(hint) = hint {
                            p { class: "text-muted-foreground text-xs text-pretty", "{hint}" }
                        }
                    }
                    {action}
                }
                {children}
            }
        }
    }
}

#[component]
pub fn DetailRow(#[props(into)] label: String, children: Element) -> Element {
    rsx! {
        div { class: "flex items-baseline justify-between gap-4 text-[13px]",
            span { class: "text-muted-foreground shrink-0", "{label}" }
            span { class: "min-w-0 text-end tabular-nums", {children} }
        }
    }
}

fn callout_icon(tone: CalloutTone) -> Element {
    match tone {
        CalloutTone::Info => rsx! {
            InfoIcon {}
        },
        CalloutTone::Success => rsx! {
            CircleCheckIcon {}
        },
        CalloutTone::Warning | CalloutTone::Danger => rsx! {
            TriangleAlertIcon {}
        },
    }
}

#[component]
pub fn Callout(#[props(default)] tone: CalloutTone, children: Element) -> Element {
    let classes = cn(&[CALLOUT, tone.class()]);
    rsx! {
        div { role: "note", class: classes,
            {callout_icon(tone)}
            div { class: "min-w-0 text-pretty", {children} }
        }
    }
}

#[component]
pub fn EmptyNote(
    icon: Element,
    #[props(into)] title: String,
    #[props(into)] hint: String,
    children: Element,
) -> Element {
    rsx! {
        div { class: EMPTY,
            span { "aria-hidden": "true", class: EMPTY_TILE, {icon} }
            p { class: "text-[13px] font-medium", "{title}" }
            p { class: "text-muted-foreground text-xs text-pretty", "{hint}" }
            {children}
        }
    }
}

#[component]
pub fn Outcome(
    tone: StatusOrbTone,
    #[props(into)] title: String,
    #[props(into)] text: String,
    children: Element,
) -> Element {
    rsx! {
        div { role: "status", class: RESULT,
            StatusOrb { tone }
            div { class: "flex flex-col gap-1",
                p { class: "text-sm font-medium text-balance", "{title}" }
                p { class: "text-muted-foreground text-[13px] text-pretty", "{text}" }
            }
            {children}
        }
    }
}

#[component]
pub fn Illustrative(
    #[props(into, default = "Illustrative prices".to_string())] text: String,
) -> Element {
    rsx! {
        p { class: "text-muted-foreground text-xs", "{text}" }
    }
}
