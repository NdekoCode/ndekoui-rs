pub mod grid;
pub mod model;

use dioxus::prelude::*;
use ndekoui_dioxus::toast::{self, ToastOptions};
use ndekoui_dioxus::use_id;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;

use self::grid::MatrixGrid;
use self::model::{Matrix, PRESETS, Preset};

fn preset_segments() -> Vec<Segment> {
    let presets = PRESETS.into_iter();
    let segments = presets.map(|preset| Segment::new(preset.label(), preset.label()));
    segments.collect()
}

fn body_look_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "opacity-50 transition-opacity duration-200";
    }
    "transition-opacity duration-200"
}

#[component]
fn SaveBar(matrix: Signal<Matrix>) -> Element {
    let mut matrix = matrix;
    rsx! {
        div { class: "bg-popover hairline-ring ring-border sticky bottom-4 flex items-center gap-2 rounded-xl py-2 pr-2 pl-4 shadow-lg transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-2 starting:opacity-0 motion-reduce:transition-none",
            p { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "Changes not saved" }
            Button {
                variant: ButtonVariant::Ghost,
                onclick: move |_| matrix.write().discard(),
                "Discard"
            }
            Button {
                onclick: move |_| {
                    matrix.write().save();
                    toast::success("Notifications saved", ToastOptions::new());
                },
                "Save"
            }
        }
    }
}

#[component]
pub fn Settings11() -> Element {
    let mut matrix = use_signal(Matrix::new);
    let pause_id = use_id();
    let is_paused = matrix.read().is_paused;
    let is_changed = matrix.read().is_changed();
    let preset = matrix.read().preset();
    let reach = matrix.read().reach_text();
    let message = matrix.read().spoken.clone();
    let apply = move |label: String| {
        if let Some(preset) = Preset::named(&label) {
            matrix.write().apply(preset);
        }
    };
    rsx! {
        div { class: "bg-background text-foreground @container min-h-dvh w-full px-4 py-8",
            div { class: "mx-auto flex max-w-3xl flex-col gap-5",
                header { class: "flex flex-wrap items-end justify-between gap-3",
                    div {
                        h1 { class: "text-xl font-semibold", "Notifications" }
                        p { class: "text-muted-foreground text-[13px]", "{reach}" }
                    }
                    div { class: "flex items-center gap-2",
                        label { r#for: "{pause_id}", class: "text-[13px] font-medium", "Pause everything" }
                        Switch {
                            id: "{pause_id}",
                            checked: is_paused,
                            on_checked_change: move |next: bool| matrix.write().is_paused = next,
                        }
                    }
                }
                section { class: "bg-card hairline-ring ring-border flex flex-col gap-6 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    Segments {
                        label: "Ready made choices",
                        value: preset,
                        segments: preset_segments(),
                        on_value_change: apply,
                        class: "max-w-full self-start overflow-x-auto",
                    }
                    div { class: body_look_of(is_paused),
                        MatrixGrid { matrix }
                    }
                }
                if is_changed {
                    SaveBar { matrix }
                }
            }
            LiveRegion { message }
        }
    }
}
