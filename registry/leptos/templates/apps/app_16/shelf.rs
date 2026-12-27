use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;

use crate::components::ui::avatar_art::AvatarArt;

use super::model::{Keepsake, Studio};

const PICTURE: &str = "focus-visible:ring-ring/25 block cursor-pointer rounded-full outline-none transition-[scale] duration-150 focus-visible:ring-[3px] active:scale-[0.97] motion-reduce:transition-none";

const REMOVE: &str = "bg-card hairline-ring ring-border text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 absolute -top-1 -right-1 inline-flex size-5 cursor-pointer items-center justify-center rounded-full outline-none transition-[opacity,color] duration-150 group-focus-within:opacity-100 group-hover:opacity-100 focus-visible:ring-[3px] pointer-fine:opacity-0 [&_svg]:size-3";

#[component]
fn Kept(kept: Keepsake, studio: RwSignal<Studio>) -> impl IntoView {
    let id = kept.id;
    let take_label = format!("Go back to {}", kept.art.seed);
    let remove_label = format!("Remove {} from the shelf", kept.art.seed);
    view! {
        <li class="group relative shrink-0 transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-90 starting:opacity-0 motion-reduce:transition-none">
            <button
                type="button"
                aria-label=take_label
                class=PICTURE
                on:click=move |_| studio.update(|studio| studio.take(id))
            >
                <AvatarArt options=kept.art class="size-12" />
            </button>
            <button
                type="button"
                aria-label=remove_label
                class=REMOVE
                on:click=move |_| studio.update(|studio| studio.drop_kept(id))
            >
                <XIcon />
            </button>
        </li>
    }
}

#[component]
pub fn Shelf(studio: RwSignal<Studio>) -> impl IntoView {
    let shelf = Memo::new(move |_| studio.with(|studio| studio.shelf.clone()));
    let is_empty = Memo::new(move |_| shelf.with(Vec::is_empty));
    let hint = || {
        view! {
            <p class="text-muted-foreground flex h-14 items-center text-[13px]">
                "Keep a drawing to find it here."
            </p>
        }
    };
    view! {
        <section aria-label="Shelf" class="flex shrink-0 items-center gap-4 px-4 py-3">
            <h2 class="text-muted-foreground shrink-0 text-xs font-medium">"Shelf"</h2>
            <Show when=move || !is_empty.get() fallback=hint>
                <ul class="flex min-w-0 flex-1 gap-3 overflow-x-auto p-1.5">
                    <For each=move || shelf.get() key=|kept| kept.id let:kept>
                        <Kept kept=kept studio=studio />
                    </For>
                </ul>
            </Show>
        </section>
    }
}
