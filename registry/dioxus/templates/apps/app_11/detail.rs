use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowLeftIcon, BookmarkIcon, ChevronLeftIcon, ChevronRightIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Picture, Studio};
use super::picture::PALETTES;
use super::picture_view::Drawing;

fn save_label_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "Saved, remove";
    }
    "Save to collection"
}

fn step_of(key: &str) -> i64 {
    match key {
        "ArrowRight" => 1,
        "ArrowLeft" => -1,
        _ => 0,
    }
}

fn focus_on_mount(event: MountedEvent) {
    let node = event.data();
    spawn(async move {
        let _ = node.set_focus(true).await;
    });
}

#[component]
fn Fact(label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "flex justify-between gap-3 text-[13px]",
            dt { class: "text-muted-foreground", "{label}" }
            dd { class: "font-medium tabular-nums", "{value}" }
        }
    }
}

#[component]
fn Detail(picture: Picture, studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let id = picture.id;
    let recipe = picture.recipe;
    let seed = picture.seed;
    let is_saved = picture.is_saved;
    let prompt = picture.prompt.clone();
    let can_vary = studio.read().can_vary();
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "flex items-center gap-1",
                Button {
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| studio.write().close(),
                    class: "-ms-2 me-auto",
                    ArrowLeftIcon {}
                    "Back"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: "Previous picture",
                    onclick: move |_| studio.write().step(-1),
                    ChevronLeftIcon {}
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: "Next picture",
                    onclick: move |_| studio.write().step(1),
                    ChevronRightIcon {}
                }
            }
            div { class: "grid items-start gap-6 @3xl:grid-cols-[minmax(0,1fr)_17rem]",
                Drawing { picture, class: "block max-h-[65dvh] max-w-full rounded-xl" }
                div { class: "flex flex-col gap-5",
                    h2 { class: "text-base font-semibold text-pretty", "{prompt}" }
                    dl { class: "bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3",
                        Fact { label: "Style", value: recipe.style.label().to_string() }
                        Fact { label: "Palette", value: PALETTES[recipe.palette].0.to_string() }
                        Fact { label: "Shape", value: recipe.ratio.id().to_string() }
                        Fact { label: "Detail", value: recipe.detail.to_string() }
                        Fact { label: "Seed", value: seed.to_string() }
                    }
                    div { class: "flex flex-col gap-2",
                        Button {
                            disabled: !can_vary,
                            onclick: move |_| studio.write().make_variations(),
                            "Make 4 variations"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            aria_pressed: "{is_saved}",
                            onclick: move |_| studio.write().toggle_saved(id),
                            BookmarkIcon {}
                            {save_label_of(is_saved)}
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            onclick: move |_| studio.write().reuse(),
                            "Reuse prompt and settings"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| studio.write().remove(),
                            class: "text-destructive-ink",
                            "Delete picture"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Viewer(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let picture = studio.read().open_picture();
    let walk = move |event: KeyboardEvent| {
        let step = step_of(&event.key().to_string());
        if step != 0 {
            studio.write().step(step);
        }
    };
    rsx! {
        section {
            "aria-label": "Picture",
            tabindex: "-1",
            onmounted: focus_on_mount,
            onkeydown: walk,
            class: "outline-none",
            if let Some(picture) = picture {
                Detail { picture, studio }
            }
        }
    }
}
