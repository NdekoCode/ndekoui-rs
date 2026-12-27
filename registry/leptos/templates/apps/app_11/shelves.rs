use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::model::{BatchRow, Picture, Shelf, Studio};
use super::picture_view::PictureTile;

const PICTURES: &str = "grid grid-cols-2 items-start gap-2 @2xl:grid-cols-4";

fn tiles_of(pictures: Vec<Picture>, on_open: Callback<u32>) -> impl IntoView {
    pictures
        .into_iter()
        .map(|picture| view! { <PictureTile picture=picture on_open=on_open /> })
        .collect_view()
}

#[component]
fn BatchSection(row: BatchRow, on_open: Callback<u32>) -> impl IntoView {
    let label = row.prompt.clone();
    view! {
        <section aria-label=label class="flex flex-col gap-2.5">
            <div class="flex flex-col gap-0.5">
                <h2 class="text-sm font-medium text-pretty">{row.prompt}</h2>
                <p class="text-muted-foreground text-xs tabular-nums">{row.line}</p>
            </div>
            <div class=PICTURES aria-busy=row.is_running.to_string()>
                {tiles_of(row.pictures, on_open)}
            </div>
        </section>
    }
}

#[component]
pub fn Generations(studio: RwSignal<Studio>) -> impl IntoView {
    let rows = Memo::new(move |_| studio.with(Studio::batch_rows));
    let is_empty = Memo::new(move |_| rows.with(Vec::is_empty));
    let open = Callback::new(move |id: u32| studio.update(|studio| studio.show(id)));
    let sections = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| view! { <BatchSection row=row on_open=open /> })
            .collect_view()
    };
    view! {
        <div class="flex flex-col gap-8">
            <Show when=move || is_empty.get()>
                <p class="text-muted-foreground py-24 text-center text-[13px]">
                    "Nothing drawn yet. Describe a picture below."
                </p>
            </Show>
            {sections}
        </div>
    }
}

#[component]
pub fn Collection(studio: RwSignal<Studio>) -> impl IntoView {
    let pictures = Memo::new(move |_| studio.with(Studio::saved_pictures));
    let open = Callback::new(move |id: u32| studio.update(|studio| studio.show(id)));
    move || {
        let shown = pictures.get();
        if shown.is_empty() {
            return view! {
                <div class="flex flex-col items-center gap-1 py-24 text-center">
                    <p class="text-sm font-medium">"The collection is empty"</p>
                    <p class="text-muted-foreground max-w-72 text-xs text-pretty">
                        "Open a picture and save it to find it here."
                    </p>
                    <Button
                        variant=ButtonVariant::Outline
                        class="mt-3"
                        on_click=move |_| {
                            studio.update(|studio| studio.show_shelf(Shelf::Generations.label()));
                        }
                    >
                        "See generations"
                    </Button>
                </div>
            }
            .into_any();
        }
        view! { <div class=PICTURES>{tiles_of(shown, open)}</div> }.into_any()
    }
}
