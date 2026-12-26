#![allow(dead_code, reason = "a screen uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, start_timeout, use_cleanup_effect};

use crate::components::ui::progress::Progress;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:p-5";

const HEAD: &str = "flex flex-wrap items-start justify-between gap-x-4 gap-y-2";

const NOTE: &str = "text-muted-foreground text-xs text-pretty";

pub const WELL: &str = "bg-foreground/[0.03] rounded-lg";

pub const HINT: &str = "text-muted-foreground text-xs";

pub const ENTER: &str = "transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1 starting:opacity-0 motion-reduce:translate-y-0 motion-reduce:transition-opacity";

pub const PICK: &str = "focus-visible:ring-ring/25 rounded-md text-left outline-none transition-[background-color,opacity,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.99] motion-reduce:active:scale-100";

#[component]
pub fn PanelCard(
    #[props(into)] title: String,
    #[props(into)] hint: Option<String>,
    #[props(into)] note: Option<String>,
    #[props(into)] class: Option<String>,
    action: Option<Element>,
    children: Element,
) -> Element {
    let extra = class.unwrap_or_default();
    let card = cn(&[CARD, &extra]);
    rsx! {
        section { "aria-label": "{title}", class: card,
            div { class: HEAD,
                div { class: "flex min-w-0 flex-col gap-0.5",
                    h3 { class: "text-sm font-medium text-balance", "{title}" }
                    if let Some(hint) = hint {
                        p { class: NOTE, "{hint}" }
                    }
                }
                {action}
            }
            {children}
            if let Some(note) = note {
                p { class: NOTE, "{note}" }
            }
        }
    }
}

#[component]
pub fn Meter(
    value: f64,
    #[props(into)] label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    rsx! {
        Progress { value, aria_label: label, class }
    }
}

pub fn use_steps(is_running: Signal<bool>, step_ms: u64, on_step: impl FnMut() + Copy + 'static) {
    use_cleanup_effect(move || {
        if !is_running() {
            return;
        }
        let timer = start_interval(on_step, step_ms);
        on_cleanup(move || timer.clear());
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

pub fn focus_on_mount(event: MountedEvent) {
    let node = event.data();
    spawn(async move {
        let _ = node.set_focus(true).await;
    });
}
