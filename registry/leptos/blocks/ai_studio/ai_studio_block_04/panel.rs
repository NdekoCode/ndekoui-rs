#![allow(dead_code, reason = "a screen uses only some of the parts")]

use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::{start_interval, start_timeout};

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
    #[prop(into)] title: Signal<String>,
    #[prop(into, optional)] hint: MaybeProp<String>,
    #[prop(into, optional)] note: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] action: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    let card = move || {
        let extra = class.get().unwrap_or_default();
        cn(&[CARD, &extra])
    };
    let hint_line = move || {
        let text = hint.get()?;
        Some(view! { <p class=NOTE>{text}</p> })
    };
    let note_line = move || {
        let text = note.get()?;
        Some(view! { <p class=NOTE>{text}</p> })
    };
    let action = action.map(|action| action.run());
    view! {
        <section aria-label=move || title.get() class=card>
            <div class=HEAD>
                <div class="flex min-w-0 flex-col gap-0.5">
                    <h3 class="text-sm font-medium text-balance">{move || title.get()}</h3>
                    {hint_line}
                </div>
                {action}
            </div>
            {children()}
            {note_line}
        </section>
    }
}

#[component]
pub fn Meter(
    #[prop(into)] value: Signal<f64>,
    #[prop(into)] label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <Progress value=value attr:aria-label=label class=class />
    }
}

pub fn use_steps(is_running: RwSignal<bool>, step_ms: u64, on_step: impl Fn() + Copy + 'static) {
    Effect::new(move |_| {
        if !is_running.get() {
            return;
        }
        let timer = start_interval(on_step, step_ms);
        on_cleanup(move || timer.clear());
    });
}

pub fn use_delay(is_waiting: RwSignal<bool>, delay_ms: u64, on_end: impl Fn() + Copy + 'static) {
    Effect::new(move |_| {
        if !is_waiting.get() {
            return;
        }
        let timer = start_timeout(on_end, delay_ms);
        on_cleanup(move || timer.clear());
    });
}

pub fn use_focus_on_mount() -> NodeRef<html::Input> {
    let node = NodeRef::<html::Input>::new();
    Effect::new(move |_| {
        let Some(input) = node.get() else {
            return;
        };
        let _ = input.focus();
    });
    node
}
