use leptos::prelude::*;
use leptos::{ev, html};
use ndekoui_leptos::icons::{ArrowLeftIcon, BookmarkIcon, ChevronLeftIcon, ChevronRightIcon};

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

fn use_focus_on_mount() -> NodeRef<html::Section> {
    let node = NodeRef::<html::Section>::new();
    Effect::new(move |_| {
        let Some(section) = node.get() else {
            return;
        };
        let _ = section.focus();
    });
    node
}

#[component]
fn Fact(label: &'static str, value: String) -> impl IntoView {
    view! {
        <div class="flex justify-between gap-3 text-[13px]">
            <dt class="text-muted-foreground">{label}</dt>
            <dd class="font-medium tabular-nums">{value}</dd>
        </div>
    }
}

#[component]
fn Detail(picture: Picture, studio: RwSignal<Studio>) -> impl IntoView {
    let id = picture.id;
    let recipe = picture.recipe;
    let seed = picture.seed;
    let is_saved = picture.is_saved;
    let prompt = picture.prompt.clone();
    let cannot_vary = Signal::derive(move || !studio.with(Studio::can_vary));
    view! {
        <div class="flex flex-col gap-4">
            <div class="flex items-center gap-1">
                <Button
                    variant=ButtonVariant::Ghost
                    on_click=move |_| studio.update(Studio::close)
                    class="-ms-2 me-auto"
                >
                    <ArrowLeftIcon />
                    "Back"
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label="Previous picture"
                    on_click=move |_| studio.update(|studio| studio.step(-1))
                >
                    <ChevronLeftIcon />
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label="Next picture"
                    on_click=move |_| studio.update(|studio| studio.step(1))
                >
                    <ChevronRightIcon />
                </Button>
            </div>
            <div class="grid items-start gap-6 @3xl:grid-cols-[minmax(0,1fr)_17rem]">
                <Drawing picture=picture class="block max-h-[65dvh] max-w-full rounded-xl" />
                <div class="flex flex-col gap-5">
                    <h2 class="text-base font-semibold text-pretty">{prompt}</h2>
                    <dl class="bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3">
                        <Fact label="Style" value=recipe.style.label().to_string() />
                        <Fact label="Palette" value=PALETTES[recipe.palette].0.to_string() />
                        <Fact label="Shape" value=recipe.ratio.id().to_string() />
                        <Fact label="Detail" value=recipe.detail.to_string() />
                        <Fact label="Seed" value=seed.to_string() />
                    </dl>
                    <div class="flex flex-col gap-2">
                        <Button
                            disabled=cannot_vary
                            on_click=move |_| studio.update(Studio::make_variations)
                        >
                            "Make 4 variations"
                        </Button>
                        <Button
                            variant=ButtonVariant::Outline
                            attr:aria-pressed=is_saved.to_string()
                            on_click=move |_| studio.update(|studio| studio.toggle_saved(id))
                        >
                            <BookmarkIcon />
                            {save_label_of(is_saved)}
                        </Button>
                        <Button
                            variant=ButtonVariant::Outline
                            on_click=move |_| studio.update(Studio::reuse)
                        >
                            "Reuse prompt and settings"
                        </Button>
                        <Button
                            variant=ButtonVariant::Ghost
                            on_click=move |_| studio.update(Studio::remove)
                            class="text-destructive-ink"
                        >
                            "Delete picture"
                        </Button>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn Viewer(studio: RwSignal<Studio>) -> impl IntoView {
    let picture = Memo::new(move |_| studio.with(Studio::open_picture));
    let node = use_focus_on_mount();
    let walk = move |event: ev::KeyboardEvent| {
        let step = step_of(&event.key());
        if step != 0 {
            studio.update(|studio| studio.step(step));
        }
    };
    let detail = move || {
        let shown = picture.get();
        shown.map(|picture| view! { <Detail picture=picture studio=studio /> })
    };
    view! {
        <section
            aria-label="Picture"
            tabindex="-1"
            node_ref=node
            on:keydown=walk
            class="outline-none"
        >
            {detail}
        </section>
    }
}
