use dioxus::prelude::*;

use crate::components::ui::auth_card::StepSwap;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::wash::{Wash, WashShape};

use super::data::{Scene, Step, scene_of};

const ROW: &str = "bg-foreground/[0.035] flex items-center gap-3 rounded-lg p-3";

#[component]
fn SceneCard(scene: Scene) -> Element {
    rsx! {
        div { class: "bg-card hairline-ring ring-border flex w-full max-w-sm flex-col gap-3 rounded-xl p-4 shadow-md shadow-black/5",
            p { class: "text-[13px] font-semibold", "{scene.card_title}" }
            for (label , state) in scene.rows {
                div { key: "{label}", class: ROW,
                    Avatar { seed: label, class: "size-7" }
                    span { class: "min-w-0 flex-1 truncate text-[13px]", "{label}" }
                    span { class: "text-muted-foreground shrink-0 text-xs", "{state}" }
                }
            }
        }
    }
}

#[component]
pub fn FlowAside(step: Step) -> Element {
    let scene = scene_of(step);
    rsx! {
        aside { class: "bg-sidebar relative isolate hidden overflow-hidden rounded-2xl p-10 lg:flex lg:flex-col lg:justify-center",
            Wash { shape: WashShape::Cover }
            StepSwap { step_key: scene.key,
                div { class: "mx-auto flex w-full max-w-md flex-col gap-8",
                    div { class: "flex flex-col gap-2",
                        p { class: "text-2xl font-semibold text-balance", "{scene.title}" }
                        p { class: "text-muted-foreground text-sm text-pretty", "{scene.line}" }
                    }
                    SceneCard { scene }
                }
            }
        }
    }
}
