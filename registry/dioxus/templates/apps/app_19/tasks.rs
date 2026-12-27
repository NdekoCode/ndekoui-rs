use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::PlusIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::marks::RunMark;
use super::model::{Desk, Run, RunState, waiting_text_of};

const ROW: &str = "focus-visible:ring-ring/25 flex w-full cursor-pointer items-start gap-3 rounded-lg p-2.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset";

const BAR: &str = "bg-primary block h-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

fn row_look_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.03]"
}

#[component]
fn TaskRow(run: Run, desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let id = run.id;
    let is_selected = desk.read().selected == id;
    let is_moving = run.state == RunState::Running;
    rsx! {
        li { class: "transition-[opacity,translate] duration-200 starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-none",
            button {
                r#type: "button",
                aria_pressed: "{is_selected}",
                onclick: move |_| desk.write().select(id),
                class: cn(&[ROW, row_look_of(is_selected)]),
                RunMark { state: run.state }
                span { class: "min-w-0 flex-1",
                    span { class: "line-clamp-2 text-[13px] font-medium", "{run.title}" }
                    span { class: "text-muted-foreground mt-0.5 block truncate text-xs tabular-nums", "{run.state.label()}, {run.progress_text()}" }
                    if is_moving {
                        span { "aria-hidden": "true", class: "bg-foreground/10 mt-2 block h-1 overflow-hidden rounded-full",
                            span { class: BAR, style: run.share_style() }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Tasks(desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let runs = desk.read().runs.clone();
    let waiting = desk.read().waiting_count();
    let request = desk.read().request.clone();
    let is_blank = request.trim().is_empty();
    let ask = move |event: FormEvent| {
        event.prevent_default();
        desk.write().ask();
    };
    rsx! {
        div { class: "flex h-full min-h-0 flex-col gap-3 p-3",
            div { class: "px-1",
                h1 { class: "text-sm font-semibold", "Tasks" }
                p { class: "text-muted-foreground text-xs", "{waiting_text_of(waiting)}" }
            }
            form {
                onsubmit: ask,
                onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
                class: "flex gap-1.5",
                Input {
                    aria_label: "Ask for something",
                    placeholder: "Ask for something",
                    autocomplete: "off",
                    value: request,
                    on_value_change: move |text: String| desk.write().request = text,
                }
                Button {
                    r#type: "submit",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    disabled: is_blank,
                    aria_label: "Start this task",
                    PlusIcon {}
                }
            }
            ul { "aria-label": "Tasks", class: "flex min-h-0 flex-1 flex-col gap-px overflow-y-auto",
                for run in runs {
                    TaskRow { key: "{run.id}", run, desk }
                }
            }
        }
    }
}
